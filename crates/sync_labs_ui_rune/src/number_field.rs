use crate::theme::{colour, text_style};
use crate::{Button, Node, TextEdit, TextField, Theme, Tx};
use rune as r;
use std::any::Any;
use std::rc::Rc;
use sync_labs_ui_core::fields::{display_scaled, parse_scaled, step_integer};
use sync_labs_ui_tokens as tok;

type DraftAccess = Rc<dyn for<'b> Fn(&'b mut dyn Any) -> Option<&'b mut TextEdit>>;
type Bind<E> = Box<dyn FnOnce(Button, Button, E, Option<DraftAccess>, u8) -> (Button, Button, E)>;

/// Exact integer stepper. Invalid draft input does not change the committed value.
/// ```
/// use sync_labs_ui_rune::{NumberField,Theme,Accent};
/// let _=NumberField::new("num","Quantity",2,0,10,1).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct NumberField<'a> {
    key: String,
    label: String,
    value: i64,
    min: i64,
    max: i64,
    step: u64,
    scale: u8,
    disabled: bool,
    edit: Option<&'a TextEdit>,
    draft_access: Option<DraftAccess>,
    bind: Option<Bind<r::El>>,
    draft: Option<Box<dyn FnOnce(TextField) -> TextField>>,
}
impl<'a> NumberField<'a> {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        value: i64,
        min: i64,
        max: i64,
        step: u64,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            value,
            min,
            max,
            step,
            scale: 0,
            disabled: false,
            edit: None,
            draft_access: None,
            bind: None,
            draft: None,
        }
    }
    /// Decimal scale of the integer units; 2 means one unit is 0.01.
    pub fn scale(mut self, scale: u8) -> Self {
        self.scale = scale;
        self
    }
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// Steps also update the draft before `on_change`. Focused unmodified Up/Down step from
    /// a valid draft value; incomplete or invalid input remains available for editing.
    pub fn edit<S: 'static>(
        mut self,
        edit: &'a TextEdit,
        f: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static,
    ) -> Self {
        self.edit = Some(edit);
        let get = Rc::new(f);
        let access = get.clone();
        self.draft_access = Some(Rc::new(move |s| {
            s.downcast_mut::<S>().map(|state| access(state))
        }));
        self.draft = Some(Box::new(move |field| field.on_edit(move |s| get(s))));
        self
    }
    /// Request a stepped value from the host. With an editable draft, the proposed
    /// value is written before the callback. If the host rejects or replaces the
    /// proposal, it must reset its TextEdit to the chosen committed value here;
    /// otherwise the next draft submission (including blur) can request the proposal again.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, i64, &mut Tx<'_>) + 'static) -> Self {
        let (value, min, max, step) = (self.value, self.min, self.max, self.step);
        let input_key = format!("{}-draft-input", self.key);
        self.bind = Some(Box::new(move |lo, hi, el, access, scale| {
            let keyboard_access = access.clone();
            let commit = Rc::new(move |s: &mut S, v, tx: &mut Tx<'_>| {
                // The next blur would otherwise confirm the old draft.
                if let Some(access) = &access
                    && let Some(text) = display_scaled(v, scale)
                    && let Some(edit) = access(s)
                {
                    edit.set_text(&text);
                }
                f(s, v, tx);
            });
            let down = commit.clone();
            let up = commit.clone();
            let lo = lo.on_press(move |s: &mut S, tx| {
                if let Some(v) = step_integer(value, min, max, step, false) {
                    down(s, v, tx)
                }
            });
            let hi = hi.on_press(move |s: &mut S, tx| {
                if let Some(v) = step_integer(value, min, max, step, true) {
                    up(s, v, tx)
                }
            });
            let el = if let Some(access) = keyboard_access {
                // Rune handles focused text editing before ordinary ancestor key handlers.
                // Intercept only the spinbutton's unmodified arrows outside active IME composition.
                el.on_key_preview(move |s: &mut S, ev, tx| {
                    if tx.focused() != Some(input_key.as_str())
                        || ev.mods.ctrl
                        || ev.mods.cmd
                        || ev.mods.alt
                        || ev.mods.shift
                    {
                        return false;
                    }
                    let up = match ev.key {
                        r::Key::Up => true,
                        r::Key::Down => false,
                        _ => return false,
                    };
                    let Some(edit) = access(s) else {
                        return false;
                    };
                    if edit.inner().is_composing() {
                        return false;
                    }
                    if let Some(current) = parse_scaled(edit.text(), scale, min, max)
                        && let Some(v) =
                            step_integer(current, min, max, step, up).filter(|&v| v != current)
                    {
                        commit(s, v, &mut Tx::new(tx));
                    }
                    true
                })
            } else {
                el.on_key(move |s: &mut S, ev, tx| {
                    let up = match ev.key {
                        r::Key::Up => true,
                        r::Key::Down => false,
                        _ => return false,
                    };
                    if let Some(v) = step_integer(value, min, max, step, up) {
                        commit(s, v, &mut Tx::new(tx))
                    }
                    true
                })
            };
            (lo, hi, el)
        }));
        self
    }
    /// Submit an editable draft with strict bounds; invalid text remains visible.
    pub fn on_draft_submit<S: 'static>(
        mut self,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static,
        f: impl Fn(&mut S, i64, &mut Tx<'_>) + 'static,
    ) -> Self {
        let (min, max, scale, current) = (self.min, self.max, self.scale, self.value);
        self.draft = Some(Box::new(move |field| {
            let a = Rc::new(access);
            let b = a.clone();
            let c = a.clone();
            let f = Rc::new(f);
            let g = f.clone();
            field
                .on_edit(move |s| a(s))
                .on_submit(move |s, tx| {
                    if let Some(v) =
                        parse_scaled(b(s).text(), scale, min, max).filter(|&v| v != current)
                    {
                        f(s, v, tx)
                    }
                })
                .map_input(move |el| {
                    el.on_focus_change(move |s: &mut S, focused, tx| {
                        if !focused
                            && let Some(v) =
                                parse_scaled(c(s).text(), scale, min, max).filter(|&v| v != current)
                        {
                            g(s, v, &mut Tx::new(tx))
                        }
                    })
                })
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let invalid = self.min >= self.max || self.step == 0 || self.scale > 18;
        let disabled = self.disabled || invalid || self.bind.is_none();
        let q = t.tone();
        let key = self.key;
        let lo =
            Button::row(format!("{key}-down"), "−").disabled(disabled || self.value <= self.min);
        let hi = Button::row(format!("{key}-up"), "+").disabled(disabled || self.value >= self.max);
        let value =
            display_scaled(self.value, self.scale).unwrap_or_else(|| "Invalid scale".into());
        let label = self.label.clone();
        let has_edit = self.edit.is_some();
        let mut center = if let Some(edit) = self.edit {
            let mut field =
                TextField::new(format!("{key}-draft"), edit, disabled).label(self.label.clone());
            if parse_scaled(edit.text(), self.scale, self.min, self.max).is_none() {
                field = field.error("Invalid number");
            }
            if !disabled && let Some(f) = self.draft {
                field = f(field)
            }
            let label = self.label.clone();
            let shown = value.clone();
            field
                .map_input(move |el| {
                    el.align(r::Align::End)
                        .role("spinbutton")
                        .label(label)
                        .a11y_value(shown)
                })
                .build(t)
                .el
        } else {
            r::text(value.clone())
                .align(r::Align::End)
                .font(text_style(tok::TYPE.body))
                .color(colour(q.text))
        };
        center = center
            .key(key.clone())
            .focusable(!disabled && !has_edit)
            .grow(1.)
            .shrink();
        if !has_edit {
            center = center
                .role("spinbutton")
                .label(self.label)
                .a11y_value(value);
        }
        let (lo, hi, center) = if let Some(f) = self.bind.filter(|_| !disabled) {
            f(lo, hi, center, self.draft_access, self.scale)
        } else {
            (lo, hi, center)
        };
        let step_button = |button: Button| {
            button
                .build(t)
                .el
                .size(36., 36.)
                .padding(0.)
                .center()
                .radius(tok::RADIUS.control)
                .fill(colour(q.card))
                .border(1., colour(q.sep))
        };
        Node::from_el(
            r::row()
                .w_full()
                .center_y()
                .gap(tok::SPACE.s)
                .child(step_button(lo).label(format!("Decrease {label}")))
                .child(center)
                .child(step_button(hi).label(format!("Increase {label}"))),
        )
    }
}
