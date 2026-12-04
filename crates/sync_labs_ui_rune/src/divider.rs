use crate::theme::colour;
use crate::{Node, Theme};
use rune as r;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DividerOrientation {
    Horizontal,
    Vertical,
}
/// A token separator; default decorative, optionally a meaningful boundary.
/// ```
/// use sync_labs_ui_rune::{Divider,DividerOrientation,Theme,Accent};
/// let _=Divider::new("line",DividerOrientation::Horizontal).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Divider {
    key: String,
    orientation: DividerOrientation,
    semantic: bool,
}
impl Divider {
    pub fn new(key: impl Into<String>, orientation: DividerOrientation) -> Self {
        Self {
            key: key.into(),
            orientation,
            semantic: false,
        }
    }
    pub fn semantic(mut self, on: bool) -> Self {
        self.semantic = on;
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let mut el = r::el().key(self.key).fill(colour(t.tone().sep));
        el = match self.orientation {
            DividerOrientation::Horizontal => el.w_full().h(1.),
            DividerOrientation::Vertical => el.h_full().w(1.),
        };
        if self.semantic {
            el = el
                .role("group")
                // Rune pin maps separator only if pressable; keep this boundary passive.
                .role_description("separator")
                .label("Separador")
                .orientation(match self.orientation {
                    DividerOrientation::Horizontal => r::Orientation::Horizontal,
                    DividerOrientation::Vertical => r::Orientation::Vertical,
                });
        } else {
            el = el.a11y_hidden();
        }
        Node::from_el(el)
    }
}
