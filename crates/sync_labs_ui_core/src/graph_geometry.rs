//! Finite bounded host-owned graph viewport.
/// Host-owned view transform, logical points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    /// Horizontal pan.
    pub pan_x: f32,
    /// Vertical pan.
    pub pan_y: f32,
    /// Zoom factor.
    pub zoom: f32,
}
impl Default for Viewport {
    fn default() -> Self {
        Self {
            pan_x: 0.,
            pan_y: 0.,
            zoom: 1.,
        }
    }
}
impl Viewport {
    /// Clamp pan ±1024 and zoom 0.5..3; nonfinite fields reset.
    pub fn bounded(self) -> Self {
        fn bound(v: f32, fallback: f32, min: f32, max: f32) -> f32 {
            if v.is_finite() {
                v.clamp(min, max)
            } else {
                fallback
            }
        }
        Self {
            pan_x: bound(self.pan_x, 0., -1024., 1024.),
            pan_y: bound(self.pan_y, 0., -1024., 1024.),
            zoom: bound(self.zoom, 1., 0.5, 3.),
        }
    }
    /// Pan increment in logical points.
    pub fn pan_by(self, x: f32, y: f32) -> Self {
        let v = self.bounded();
        Self {
            pan_x: v.pan_x + x,
            pan_y: v.pan_y + y,
            ..v
        }
        .bounded()
    }
    /// Zoom by a factor.
    pub fn zoom_by(self, factor: f32) -> Self {
        let v = self.bounded();
        Self {
            zoom: v.zoom * factor,
            ..v
        }
        .bounded()
    }
    /// Transform a supplied finite point; invalid/outlandish input is omitted.
    pub fn point(self, x: f32, y: f32) -> Option<[f32; 2]> {
        if !x.is_finite() || !y.is_finite() || x.abs() > 4096. || y.abs() > 4096. {
            return None;
        }
        let v = self.bounded();
        Some([x * v.zoom + v.pan_x, y * v.zoom + v.pan_y])
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pan_zoom_and_invalid_inputs() {
        let v = Viewport {
            pan_x: f32::INFINITY,
            pan_y: -9999.,
            zoom: f32::NAN,
        }
        .bounded();
        assert_eq!(
            v,
            Viewport {
                pan_x: 0.,
                pan_y: -1024.,
                zoom: 1.
            }
        );
        assert_eq!(Viewport::default().zoom_by(999.).zoom, 3.);
        assert_eq!(Viewport::default().zoom_by(0.).zoom, 0.5);
        assert!(Viewport::default().point(f32::NAN, 0.).is_none());
        assert_eq!(
            Viewport {
                pan_x: 5.,
                pan_y: -2.,
                zoom: 2.
            }
            .point(2., 3.),
            Some([9., 4.])
        );
    }
}
