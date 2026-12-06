//! Bounded integer CPU drawing commands. No UI framework, text, paths or transforms.
use crate::render_policy::{SurfaceError, surface_byte_len};

/// An axis-aligned rectangle in integer pixel coordinates. Zero-area rectangles draw nothing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PixelRect {
    /// Left edge (may be outside the surface).
    pub x: i32,
    /// Top edge (may be outside the surface).
    pub y: i32,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}
impl PixelRect {
    /// Construct a rectangle; endpoints are widened when clipping.
    pub const fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

/// Ordered CPU drawing commands. Each clip intersects its enclosing clip and the surface.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DrawCommand {
    /// Fill a rectangle using straight-alpha RGBA8 source-over.
    FillRect {
        /// Pixel bounds.
        rect: PixelRect,
        /// sRGB-encoded straight RGBA bytes.
        rgba: [u8; 4],
    },
    /// Push an intersected clip, which remains active until the matching pop.
    PushClip(PixelRect),
    /// Restore the enclosing clip.
    PopClip,
}

/// Maximum nested clip depth (not counting the surface itself).
pub const MAX_CLIP_DEPTH: usize = 64;

/// Failure before the previous frame is modified.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DisplayListError {
    /// Surface size or allocation failure.
    Surface(SurfaceError),
    /// A pop has no enclosing explicit clip.
    ClipUnderflow,
    /// At least one clip remains open at the end.
    ClipUnbalanced,
    /// More than MAX_CLIP_DEPTH nested clips were requested.
    ClipDepthExceeded,
}
impl From<SurfaceError> for DisplayListError {
    fn from(value: SurfaceError) -> Self {
        Self::Surface(value)
    }
}
impl std::fmt::Display for DisplayListError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Surface(error) => error.fmt(f),
            Self::ClipUnderflow => f.write_str("display list clip stack underflow"),
            Self::ClipUnbalanced => f.write_str("display list clip stack is unbalanced"),
            Self::ClipDepthExceeded => f.write_str("display list clip depth exceeded"),
        }
    }
}
impl std::error::Error for DisplayListError {}

#[derive(Clone, Copy)]
pub(crate) struct Bounds {
    left: usize,
    top: usize,
    right: usize,
    bottom: usize,
}
impl Bounds {
    pub(crate) fn surface(width: u32, height: u32) -> Self {
        Self {
            left: 0,
            top: 0,
            right: width as usize,
            bottom: height as usize,
        }
    }
    pub(crate) fn intersect(self, rect: PixelRect) -> Self {
        let x = i64::from(rect.x);
        let y = i64::from(rect.y);
        // Signed origin + unsigned extent is widened before clamping, including extreme inputs.
        let clamp_x = |v: i64| v.clamp(self.left as i64, self.right as i64) as usize;
        let clamp_y = |v: i64| v.clamp(self.top as i64, self.bottom as i64) as usize;
        Self {
            left: clamp_x(x),
            top: clamp_y(y),
            right: clamp_x(x + i64::from(rect.width)),
            bottom: clamp_y(y + i64::from(rect.height)),
        }
    }
}

pub(crate) fn clear_frame(
    out: &mut Vec<u8>,
    len: usize,
    background: [u8; 4],
) -> Result<(), SurfaceError> {
    out.try_reserve_exact(len.saturating_sub(out.len()))
        .map_err(|_| SurfaceError::Allocation)?;
    out.resize(len, 0);
    for pixel in out.as_chunks_mut::<4>().0 {
        *pixel = background;
    }
    Ok(())
}

// Straight-alpha source-over in sRGB-encoded channel byte space, with nearest rounding.
// No conversion to linear-light or attempt to emulate a different painter's color pipeline.
fn blend(dst: &mut [u8; 4], src: [u8; 4]) {
    let sa = u32::from(src[3]);
    let da = u32::from(dst[3]);
    let inv = 255 - sa;
    let a = sa * 255 + da * inv; // nonzero for 1..254 source alpha
    for i in 0..3 {
        let n = u32::from(src[i]) * sa * 255 + u32::from(dst[i]) * da * inv;
        dst[i] = ((n + a / 2) / a) as u8;
    }
    dst[3] = ((a + 127) / 255) as u8;
}

pub(crate) fn paint_rect(out: &mut [u8], stride: usize, bounds: Bounds, rgba: [u8; 4]) {
    if bounds.left >= bounds.right || bounds.top >= bounds.bottom || rgba[3] == 0 {
        return;
    }
    for row in bounds.top..bounds.bottom {
        let start = row * stride + bounds.left * 4;
        let end = row * stride + bounds.right * 4;
        let pixels = out[start..end].as_chunks_mut::<4>().0;
        if rgba[3] == 255 {
            for pixel in pixels {
                *pixel = rgba;
            }
        } else {
            for pixel in pixels {
                blend(pixel, rgba);
            }
        }
    }
}

fn validate_clips(commands: &[DrawCommand]) -> Result<(), DisplayListError> {
    let mut depth = 0;
    for command in commands {
        match command {
            DrawCommand::PushClip(_) if depth == MAX_CLIP_DEPTH => {
                return Err(DisplayListError::ClipDepthExceeded);
            }
            DrawCommand::PushClip(_) => depth += 1,
            DrawCommand::PopClip if depth == 0 => return Err(DisplayListError::ClipUnderflow),
            DrawCommand::PopClip => depth -= 1,
            DrawCommand::FillRect { .. } => {}
        }
    }
    if depth != 0 {
        return Err(DisplayListError::ClipUnbalanced);
    }
    Ok(())
}

/// Repaint a bounded, top-down, straight RGBA8 surface from ordered commands.
///
/// Coordinates are integer pixels clipped to the surface and nested clips. Source-over blends
/// encoded sRGB byte channels (not linear-light blending); each result is rounded to nearest.
/// Fully transparent sources are exact no-ops and opaque sources overwrite. Clip errors,
/// invalid dimensions and allocation failures leave the previous output length/bytes untouched.
/// The whole list is validated before mutation; no allocation is needed after resizing the buffer.
///
/// ```
/// use sync_labs_ui_core::display_list::{DrawCommand, PixelRect, raster_commands};
/// let mut rgba = Vec::new();
/// raster_commands(2, 1, [0, 0, 255, 255], &[
///     DrawCommand::FillRect { rect: PixelRect::new(0, 0, 1, 1), rgba: [255, 0, 0, 128] },
/// ], &mut rgba).unwrap();
/// assert_eq!(&rgba[..4], &[128, 0, 127, 255]);
/// ```
pub fn raster_commands(
    width: u32,
    height: u32,
    background: [u8; 4],
    commands: &[DrawCommand],
    out: &mut Vec<u8>,
) -> Result<(), DisplayListError> {
    let len = surface_byte_len(width, height)?;
    validate_clips(commands)?;
    clear_frame(out, len, background)?;
    let surface = Bounds::surface(width, height);
    let mut stack = [surface; MAX_CLIP_DEPTH + 1];
    let mut depth = 0;
    let stride = width as usize * 4;
    for command in commands {
        match *command {
            DrawCommand::PushClip(rect) => {
                stack[depth + 1] = stack[depth].intersect(rect);
                depth += 1;
            }
            DrawCommand::PopClip => depth -= 1,
            DrawCommand::FillRect { rect, rgba } => {
                paint_rect(out, stride, stack[depth].intersect(rect), rgba);
            }
        }
    }
    Ok(())
}
