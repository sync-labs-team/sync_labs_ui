//! Switch v2 candidate 03: 48×28 status track with app-owned value.
use crate::button::{Act, act, ring};
use crate::layout::spring;
use crate::theme::{colour, shadow};
use crate::{Node, Theme, Tx};
use rune as r;
use sync_labs_ui_tokens as tok;

/// A boolean preference. The host owns `on` and handles activation; disabled controls never invoke
/// the callback. Rune respects system reduce-motion for the track and thumb.
///
/// ```
/// use sync_labs_ui_rune::{Accent, Switch, Theme};
/// let _node = Switch::new("notifications", false, "Notifications")
///     .on_toggle(|on: &mut bool, _| *on = !*on)
///     .build(&Theme::new(false, Accent::Blue));
/// ```
pub struct Switch {
    key: String,
    on: bool,
    label: String,
    disabled: bool,
    act: Option<Act>,
}
impl Switch {
    /// `label` is the accessible name.
    pub fn new(key: impl Into<String>, on: bool, label: impl Into<String>) -> Switch {
        Switch {
            key: key.into(),
            on,
            label: label.into(),
            disabled: false,
            act: None,
        }
    }
    /// Keep the current value readable while suppressing focus and activation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Press and Space.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.act = Some(act(f));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let [w, h] = tok::SIZE.switch;
        let knob = tok::SIZE.knob;
        let inset = (h - knob) / 2.;
        let motion = spring(tok::SPRING.toggle);
        let mut el = r::row()
            .key(self.key.clone())
            .role("switch")
            .checked(self.on)
            .a11y_value(if self.on { "on" } else { "off" })
            .label(self.label)
            .size(w, h)
            .radius(tok::RADIUS.pill)
            .fill(colour(if self.on { q.live } else { q.switch_off }))
            .motion(motion)
            .child(
                r::el()
                    .key(format!("{}-knob", self.key))
                    .size(knob, knob)
                    .radius(tok::RADIUS.pill)
                    .fill(colour(q.thumb))
                    .box_shadow(shadow(q, &tok::SHADOW.knob))
                    .absolute(if self.on { w - knob - inset } else { inset }, inset)
                    .motion(motion)
                    .a11y_hidden(),
            );
        if self.disabled {
            el = el.disabled(true).layer_opacity(0.55);
        } else {
            el = ring(el, t, 2.);
            if let Some(a) = self.act {
                el = a.apply(el);
            }
        }
        Node::from_el(el)
    }
}
