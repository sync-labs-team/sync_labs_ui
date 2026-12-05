//! Opt-in CPU-produced pixel surfaces composited by Rune's existing renderer.

use crate::Node;
pub use sync_labs_ui_core::render_policy::{
    MAX_SURFACE_DIMENSION, MAX_SURFACE_PIXELS, OpaqueRect, PreferenceStatus, RenderFallback,
    RenderPlan, RenderPolicy, RenderStartup, RenderTarget, RendererObservation, SurfaceError,
    WebGpuFailureStage,
};
use sync_labs_ui_core::render_policy::{raster_opaque, surface_byte_len};

/// An application-owned CPU surface with a stable Rune image resource.
///
/// The CPU paints opaque rectangles into RGBA bytes; `draw` streams them to the same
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
}
