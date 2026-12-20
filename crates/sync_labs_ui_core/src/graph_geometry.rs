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
    /// Pan increment in logical points. A nonfinite increment leaves its axis unchanged.
    pub fn pan_by(self, x: f32, y: f32) -> Self {
        let v = self.bounded();
        let x = if x.is_finite() { x } else { 0. };
        let y = if y.is_finite() { y } else { 0. };
        Self {
            pan_x: v.pan_x + x,
            pan_y: v.pan_y + y,
            ..v
        }
        .bounded()
    }
    /// Zoom by a factor. A nonfinite factor leaves the bounded viewport unchanged.
    pub fn zoom_by(self, factor: f32) -> Self {
        let v = self.bounded();
        if !factor.is_finite() {
            return v;
        }
        Self {
            zoom: (v.zoom * factor).clamp(0.5, 3.),
            ..v
        }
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

    #[test]
    fn invalid_pan_components_do_not_reset_valid_viewport_or_other_axis() {
        let v = Viewport {
            pan_x: 32.,
            pan_y: -48.,
            zoom: 2.,
        };
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(v.pan_by(bad, 8.), Viewport { pan_y: -40., ..v });
            assert_eq!(v.pan_by(-12., bad), Viewport { pan_x: 20., ..v });
            assert_eq!(v.pan_by(bad, bad), v);
        }
        assert_eq!(
            v.pan_by(f32::MAX, -f32::MAX),
            Viewport {
                pan_x: 1024.,
                pan_y: -1024.,
                ..v
            }
        );
    }

    #[test]
    fn invalid_zoom_preserves_viewport_and_finite_overflow_clamps() {
        let v = Viewport {
            pan_x: 32.,
            pan_y: -48.,
            zoom: 2.,
        };
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(v.zoom_by(bad), v);
        }
        assert_eq!(v.zoom_by(f32::MAX), Viewport { zoom: 3., ..v });
        assert_eq!(v.zoom_by(-f32::MAX), Viewport { zoom: 0.5, ..v });
        assert_eq!(v.zoom_by(0.), Viewport { zoom: 0.5, ..v });
        assert_eq!(v.zoom_by(0.75), Viewport { zoom: 1.5, ..v });
        let malformed = Viewport {
            pan_x: f32::NAN,
            pan_y: 5000.,
            zoom: f32::NAN,
        };
        assert_eq!(malformed.zoom_by(f32::NAN), malformed.bounded());
    }
}
