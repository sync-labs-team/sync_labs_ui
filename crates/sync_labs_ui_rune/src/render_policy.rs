//! Opt-in CPU-produced pixel surfaces composited by Rune's existing renderer.

use crate::Node;
use sync_labs_ui_core::display_list::raster_commands;
pub use sync_labs_ui_core::display_list::{
    DisplayListError, DrawCommand, MAX_CLIP_DEPTH, PixelRect,
};
pub use sync_labs_ui_core::render_policy::{
    GpuPower, MAX_SURFACE_DIMENSION, MAX_SURFACE_PIXELS, OpaqueRect, PreferenceStatus,
    RenderFallback, RenderPlan, RenderPolicy, RenderStartup, RenderTarget, RendererObservation,
    SurfaceError, WebGpuFailureStage,
};
use sync_labs_ui_core::render_policy::{raster_opaque, surface_byte_len};

/// An application-owned CPU surface with a stable Rune image resource.
///
/// The CPU paints opaque rectangles or bounded RGBA drawing commands; the methods stream them to the same
/// Rune `Pixels` handle. Rune composites this resource on whichever path is actually active.
/// With [`RenderPolicy::Hybrid`] and an observed wgpu path, this is an explicit hybrid
/// workload, not a replacement renderer for the rest of the screen. `draw` alone does not
/// prove image upload, physical GPU execution or presentation. No automatic timer or hidden
/// logical state is created; the application owns the draw commands and updates the label.
///
/// ```
/// use sync_labs_ui_rune::{CpuPixelSurface, OpaqueRect};
/// let mut surface = CpuPixelSurface::new(4, 2).unwrap();
/// surface.draw([21, 25, 31], &[OpaqueRect::new(1, 0, 3, 2, [68, 181, 170])]).unwrap();
/// let preview = surface.node("demo", "Illustrative rectangle preview");
/// assert_eq!(surface.size(), (4, 2));
/// # let _ = preview;
/// ```
#[derive(Debug)]
pub struct CpuPixelSurface {
    width: u32,
    height: u32,
    pixels: rune::Pixels,
    spare: Vec<u8>,
}

impl CpuPixelSurface {
    /// Construct a fixed-size surface, initially opaque black. Rejects invalid/oversized dimensions.
    /// Up to two bounded RGBA buffers are retained by this producer and its image (in-flight
    /// renderer copies may temporarily hold old generations until readers finish).
    pub fn new(width: u32, height: u32) -> Result<Self, SurfaceError> {
        surface_byte_len(width, height)?;
        let mut surface = Self {
            width,
            height,
            pixels: rune::Pixels::new(),
            spare: Vec::new(),
        };
        surface.draw([0; 3], &[])?;
        Ok(surface)
    }

    /// Fixed pixel dimensions. The resulting node initially uses the same dimensions in logical units.
    pub const fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// CPU paint and publish one complete opaque RGBA frame.
    ///
    /// The stable image is changed only after successful rasterization. The returned previous
    /// byte buffer is reused on the next frame where Rune can reclaim it. This call is not a
    /// GPU fence: image upload/draw happen when the subscribed scene renders.
    pub fn draw(&mut self, background: [u8; 3], rects: &[OpaqueRect]) -> Result<(), SurfaceError> {
        raster_opaque(self.width, self.height, background, rects, &mut self.spare)?;
        self.spare = self
            .pixels
            .replace(self.width, self.height, std::mem::take(&mut self.spare));
        Ok(())
    }

    /// CPU paint and publish bounded rectangle/clip commands in straight RGBA8.
    ///
    /// Blending is source-over in sRGB-encoded byte-channel space, not linear light.
    /// An invalid list preserves published bytes, identity and generation. This
    /// updates the same Rune image as [Self::draw], not a GPU fence.
    ///
    /// ```
    /// use sync_labs_ui_rune::{CpuPixelSurface, DrawCommand, PixelRect};
    /// let mut surface = CpuPixelSurface::new(2, 1).unwrap();
    /// surface.draw_commands([0, 0, 255, 255], &[
    ///     DrawCommand::FillRect {
    ///         rect: PixelRect::new(0, 0, 1, 1),
    ///         rgba: [255, 0, 0, 128],
    ///     },
    /// ]).unwrap();
    /// assert_eq!(surface.with_rgba(|_, _, bytes| bytes[..4].to_vec()),
    ///     Some(vec![128, 0, 127, 255]));
    /// ```
    pub fn draw_commands(
        &mut self,
        background: [u8; 4],
        commands: &[DrawCommand],
    ) -> Result<(), DisplayListError> {
        raster_commands(
            self.width,
            self.height,
            background,
            commands,
            &mut self.spare,
        )?;
        self.spare = self
            .pixels
            .replace(self.width, self.height, std::mem::take(&mut self.spare));
        Ok(())
    }

    /// Read the actual published RGBA bytes (not the GPU framebuffer or a screenshot).
    pub fn with_rgba<R>(&self, read: impl FnOnce(u32, u32, &[u8]) -> R) -> Option<R> {
        self.pixels.with_rgba(read)
    }

    /// Read-only semantic image with an app-provided stable key and descriptive label.
    /// The image has no actions; keep any underlying data and interactive controls in accessible
    /// application state/nodes, and update the description when the content changes.
    pub fn node(&self, key: impl Into<String>, label: impl Into<String>) -> Node {
        Node::from_el(
            rune::el()
                .key(key)
                .size(self.width as f32, self.height as f32)
                .pixels(&self.pixels)
                .role("img")
                .label(label),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_updates_keep_image_identity_and_change_generation() {
        let mut surface = CpuPixelSurface::new(2, 1).unwrap();
        let (id, generation) = surface.pixels.signature();
        surface.draw([2, 3, 4], &[]).unwrap();
        let (next_id, next_generation) = surface.pixels.signature();
        assert_eq!(id, next_id);
        assert!(next_generation > generation);
        assert_eq!(surface.spare.len(), 8);
        let old_reference = surface.pixels.clone();
        surface.draw([5, 6, 7], &[]).unwrap();
        assert_eq!(old_reference.signature().0, id);
        assert_eq!(
            old_reference.with_rgba(|_, _, rgba| rgba.to_vec()),
            Some([5, 6, 7, 255].repeat(2))
        );
        assert!(CpuPixelSurface::new(u32::MAX, 1).is_err());
    }

    #[test]
    fn display_list_publication_is_transactional_and_keeps_pixels_identity() {
        use sync_labs_ui_core::display_list::{DisplayListError, DrawCommand, PixelRect};

        let mut surface = CpuPixelSurface::new(3, 2).unwrap();
        let (id, first_generation) = surface.pixels.signature();
        let rect = PixelRect::new(1, 0, 1, 2);
        let commands = [
            DrawCommand::PushClip(rect),
            DrawCommand::FillRect {
                rect: PixelRect::new(0, 0, 3, 2),
                rgba: [255, 0, 0, 128],
            },
            DrawCommand::PopClip,
        ];
        surface.draw_commands([0, 0, 0, 0], &commands).unwrap();
        let published = [
            [0; 4],
            [255, 0, 0, 128],
            [0; 4],
            [0; 4],
            [255, 0, 0, 128],
            [0; 4],
        ]
        .concat();
        assert_eq!(
            surface.with_rgba(|w, h, rgba| (w, h, rgba.to_vec())),
            Some((3, 2, published.clone()))
        );
        let signature = surface.pixels.signature();
        assert_eq!(signature.0, id);
        assert!(signature.1 > first_generation);
        let scratch = surface.spare.clone();
        let invalid = [
            DrawCommand::FillRect {
                rect,
                rgba: [1, 2, 3, 255],
            },
            DrawCommand::PopClip,
        ];
        assert_eq!(
            surface.draw_commands([9; 4], &invalid),
            Err(DisplayListError::ClipUnderflow)
        );
        assert_eq!(surface.pixels.signature(), signature);
        assert_eq!(surface.spare, scratch);
        assert_eq!(surface.size(), (3, 2));
        assert_eq!(
            surface.with_rgba(|_, _, rgba| rgba.to_vec()),
            Some(published)
        );

        let old = surface.pixels.clone();
        surface
            .draw([2, 3, 4], &[OpaqueRect::new(1, 0, 1, 2, [8, 9, 10])])
            .unwrap();
        let opaque = surface.with_rgba(|_, _, rgba| rgba.to_vec()).unwrap();
        surface
            .draw_commands(
                [2, 3, 4, 255],
                &[DrawCommand::FillRect {
                    rect,
                    rgba: [8, 9, 10, 255],
                }],
            )
            .unwrap();
        assert_eq!(old.signature().0, id);
        assert!(old.signature().1 > signature.1);
        assert_eq!(old.with_rgba(|_, _, rgba| rgba.to_vec()), Some(opaque));
    }

    #[test]
    fn display_list_image_keeps_read_only_semantics_after_update() {
        use crate::testing::Harness;
        use sync_labs_ui_core::display_list::{DrawCommand, PixelRect};

        let surface = CpuPixelSurface::new(8, 6).unwrap();
        let mut h = Harness::new(
            (surface, "Initial preview"),
            |s, _| crate::col().child(s.0.node("surface", s.1)),
            (12., 8.),
            false,
        );
        let first = h.find("surface").unwrap();
        assert_eq!(
            (first.role.as_str(), first.label.as_str()),
            ("img", "Initial preview")
        );
        assert_eq!((first.rect.w, first.rect.h), (8., 6.));
        assert!(!h.inspect("surface").unwrap().focusable);
        let ax = h.a11y("surface").unwrap();
        assert!(
            ax.get("actions")
                .is_none_or(|actions| actions.as_array().is_some_and(Vec::is_empty))
        );
        h.update(|s, _| {
            s.0.draw_commands(
                [0; 4],
                &[DrawCommand::FillRect {
                    rect: PixelRect::new(1, 1, 2, 2),
                    rgba: [255, 0, 0, 128],
                }],
            )
            .unwrap();
            s.1 = "Updated preview";
        });
        h.frame(0.);
        let updated = h.find("surface").unwrap();
        assert_eq!(updated.path, first.path);
        assert_eq!(updated.rect, first.rect);
        assert_eq!(
            (updated.role.as_str(), updated.label.as_str()),
            ("img", "Updated preview")
        );
        assert!(!h.inspect("surface").unwrap().focusable);
        let ax = h.a11y("surface").unwrap();
        assert!(
            ax.get("actions")
                .is_none_or(|actions| actions.as_array().is_some_and(Vec::is_empty))
        );
    }
}
