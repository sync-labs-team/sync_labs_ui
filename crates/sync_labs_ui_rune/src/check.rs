//! CheckCircle and CheckBox v2 candidates 04/05: pending completion and explicit boolean selection.
use crate::button::{Act, act, ring};
use crate::layout::spring;
use crate::theme::colour;
use crate::{Node, Theme, Tx, icons};
use rune as r;
use sync_labs_ui_tokens as tok;

/// What both checks share: key, value, accessible name and the press.
struct Check {
    key: String,
    checked: bool,
    label: String,
    pending: bool,
    disabled: bool,
    act: Option<Act>,
}
impl Check {
    fn new(key: String, checked: bool, label: String) -> Check {
        Check {
            key,
            checked,
            label,
            pending: false,
            disabled: false,
            act: None,
        }
    }
    /// `live` fill, `on_status` mark (D18, never fixed white), scale 0 to 1 and turn -30 to 0
    /// degrees on `TOGGLE`.
    fn build(self, t: &Theme, role: &'static str, size: f32, radius: f32) -> Node {
        let q = t.tone();
        let pending = self.pending && !self.checked;
        let on = self.checked || pending;
        let (fill, border, ink) = if self.checked {
            (q.live, q.live, q.on_status)
        } else if pending {
            (q.card, q.green_text, q.green_text)
        } else {
            (q.card, q.text2, q.on_status)
        };
        let value = if role == "button" {
            if pending {
                "pending"
            } else if self.checked {
                "done"
            } else {
                "idle"
            }
        } else if self.checked {
            "checked"
        } else {
            "unchecked"
        };
        let key = self.key;
        let motion = spring(tok::SPRING.toggle);
        let mark = r::icon(
            icons::VISTO.rune_icon(),
            if role == "button" { 18. } else { tok::ICON.md },
        )
        .key(format!("{key}-mark"))
        .color(colour(ink))
        .scale(if on { 1. } else { 0. })
        .rotate(if on { 0. } else { (-30f32).to_radians() })
        .motion(motion)
        .a11y_hidden();
        let mut visual = r::row()
            .size(size, size)
            .center()
            .radius(radius)
            .fill(colour(fill))
            .border(2., colour(border))
            .motion(motion)
            .child(mark);
        if pending {
            visual = visual.border_dash(3., 2.);
        }
        // WCAG 2.5.8: the 20pt checkbox is still drawn at 20pt, inside a 24pt target.
        let mut el = if size < 24. {
            r::row()
                .size(24., 24.)
                .center()
                .radius(radius)
                .child(visual.key(format!("{key}-visual")).a11y_hidden())
        } else {
            visual
        }
        .key(key)
        .role(role)
        .checked(self.checked)
        .label(self.label)
        .a11y_value(value);
        // The accepted HTML sets the check's ring 5 pt out, clear of its border.
        if self.disabled {
            el = el.disabled(true).layer_opacity(0.55);
        } else {
            el = ring(el, t, 5.);
            if let Some(a) = self.act {
                el = a.apply(el);
            }
        }
        Node::from_el(el)
    }
}

/// Completes a task using an app-owned deadline (`behavior::delayed::Delayed` in the facade).
/// `checked` means committed completion; `pending(true)` shows the cancellable wait separately.
/// The host schedules/cancels the deadline and handles undo; the control has no hidden timer.
/// Existing callers which pass `done || pending` still render a checked circle.
///
/// ```
/// use sync_labs_ui_rune::{Accent, CheckCircle, Theme};
/// let _node = CheckCircle::new("task", false, "Complete task")
///     .pending(true).on_press(|cancelled: &mut bool, _| *cancelled = true)
///     .build(&Theme::new(false, Accent::Blue));
/// ```
pub struct CheckCircle(Check);
impl CheckCircle {
    pub fn new(key: impl Into<String>, checked: bool, label: impl Into<String>) -> CheckCircle {
        CheckCircle(Check::new(key.into(), checked, label.into()))
    }
    /// A scheduled but not yet committed completion; pressing is still available to cancel it.
    pub fn pending(mut self, pending: bool) -> Self {
        self.0.pending = pending;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.0.disabled = disabled;
        self
    }
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.0.act = Some(act(f));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        self.0
            .build(t, "button", tok::SIZE.check_circle, tok::RADIUS.pill)
    }
}

/// A binary mark: the app owns the boolean and callback. 20pt visual, 24pt interactive target.
///
/// ```
/// use sync_labs_ui_rune::{Accent, CheckBox, Theme};
/// let _node = CheckBox::new("review", false, "Mark review")
///     .on_toggle(|checked: &mut bool, _| *checked = !*checked)
///     .build(&Theme::new(false, Accent::Blue));
/// ```
pub struct CheckBox(Check);
impl CheckBox {
    pub fn new(key: impl Into<String>, checked: bool, label: impl Into<String>) -> CheckBox {
        CheckBox(Check::new(key.into(), checked, label.into()))
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.0.disabled = disabled;
        self
    }
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.0.act = Some(act(f));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        self.0
            .build(t, "checkbox", tok::SIZE.check_box, tok::RADIUS.check)
    }
}
