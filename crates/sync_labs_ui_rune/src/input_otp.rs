use crate::button::ring;
use crate::theme::{colour, text_style};
use crate::{Node, TextEdit, Theme, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;

const MAX_SLOTS: usize = 12;

/// Host-owned draft of a short numeric code. Length is bounded to 1..=12.
/// Does not verify, submit, persist or retrieve any code.
pub struct OtpEdit {
    len: usize,
    slots: [Option<char>; MAX_SLOTS],
    editor: TextEdit,
    active: usize,
    // Rune notifies on_input_change after a paste mutates the bound editor.
    paste_changed: bool,
}
impl OtpEdit {
    pub fn new(length: usize, value: &str) -> Self {
        let mut edit = Self {
            len: length.clamp(1, MAX_SLOTS),
            slots: [None; MAX_SLOTS],
            editor: TextEdit::default(),
            active: 0,
            paste_changed: false,
        };
        edit.set_code(value);
        edit
    }
    pub fn length(&self) -> usize {
        self.len
    }
    pub fn digit(&self, index: usize) -> Option<char> {
        if index < self.len {
            self.slots[index]
        } else {
            None
        }
    }
    /// Only a fully populated draft is returned as a code.
    pub fn code(&self) -> Option<String> {
        self.slots[..self.len].iter().copied().collect()
    }
    /// Replace the draft with bounded ASCII digits; clear every remaining slot.
    pub fn set_code(&mut self, value: &str) {
        self.slots.fill(None);
        self.apply(0, value);
        self.sync_editor();
    }
    fn apply(&mut self, start: usize, value: &str) -> (bool, usize) {
        let mut next = start;
        let mut changed = false;
        for digit in value
            .chars()
            .filter(char::is_ascii_digit)
            .take(self.len - start)
        {
            changed |= self.slots[next] != Some(digit);
            self.slots[next] = Some(digit);
            next += 1;
        }
        (changed, next.min(self.len - 1))
    }
    fn clear_slot(&mut self, index: usize) -> bool {
        self.slots[index].take().is_some()
    }
    fn selection(&self) -> Option<std::ops::Range<usize>> {
        let editor = self.editor.inner();
        let start = editor.anchor.min(editor.focus).min(self.len);
        let end = editor.anchor.max(editor.focus).min(self.len);
        (start < end).then_some(start..end)
    }
    fn replace_selection(&mut self, value: &str) -> (bool, usize) {
        let before = self.slots;
        let start = if let Some(selection) = self.selection() {
            self.slots[selection.clone()].fill(None);
            selection.start
        } else {
            self.active
        };
        let (_, next) = self.apply(start, value);
        (before != self.slots, next)
    }
    fn sync_editor(&mut self) {
        let value: String = self.slots[..self.len]
            .iter()
            .map(|slot| slot.unwrap_or(' '))
            .collect();
        let value = value.trim_end();
        if self.editor.text() != value {
            self.editor.set_text(value);
        }
        let cursor = self.active.min(value.len());
        self.editor.inner_mut().anchor = cursor;
        self.editor.inner_mut().focus = cursor;
    }
}

/// One named numeric textbox with visible digit slots. The host owns the draft and active
/// slot, paste fills from the current slot, typing advances, and arrows move within the field.
/// The native editor publishes the one-time-code autofill hint; platform delivery is optional.
/// No automatic submit or verification. Use synthetic examples, never live credentials.
///
/// ```
/// use sync_labs_ui_rune::{Accent, InputOtp, OtpEdit, Theme};
/// let code = OtpEdit::new(6, "");
/// let _ = InputOtp::new("code", "Sample code", &code)
///     .on_edit(|state: &mut OtpEdit| state, |_, _| {})
///     .build(&Theme::new(false, Accent::Blue));
/// ```
pub struct InputOtp {
    key: String,
    label: String,
    editor: r::TextEdit,
    digits: Vec<Option<char>>,
    active: usize,
    disabled: bool,
    error: Option<String>,
    bind: Option<Box<dyn FnOnce(r::El) -> r::El>>,
    slot_bind: Option<Rc<dyn Fn(r::El, usize) -> r::El>>,
}
impl InputOtp {
    pub fn new(key: impl Into<String>, label: impl Into<String>, edit: &OtpEdit) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            editor: edit.editor.inner().clone(),
            digits: edit.slots[..edit.len].to_vec(),
            active: edit.active,
            disabled: false,
            error: None,
            bind: None,
            slot_bind: None,
        }
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn error(mut self, message: impl Into<String>) -> Self {
        let message = message.into();
        self.error = (!message.trim().is_empty()).then_some(message);
        self
    }
    pub fn on_edit<S: 'static>(
        mut self,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut OtpEdit + 'static,
        changed: impl Fn(&mut S, &mut Tx<'_>) + 'static,
    ) -> Self {
        let access = Rc::new(access);
        let changed = Rc::new(changed);
        let slot_access = access.clone();
        let input_key = format!("{}-input", self.key);
        self.slot_bind = Some(Rc::new(move |el, i| {
            let access = slot_access.clone();
            let key = input_key.clone();
            el.on_press_tx(move |s: &mut S, tx| {
                let edit = access(s);
                if i < edit.len {
                    edit.active = i;
                    edit.sync_editor();
                    tx.focus(key.clone(), true);
                }
            })
            .focusable(false)
        }));
        self.bind = Some(Box::new(move |el| {
            let read = access.clone();
            let key_access = access.clone();
            let paste_access = access.clone();
            let key_changed = changed.clone();
            el.on_edit(move |s: &mut S| read(s).editor.inner_mut())
                .on_input_key(move |s: &mut S, ev, tx| {
                    let edit = key_access(s);
                    let i = edit.active;
                    if ev.mods.shift
                        && matches!(
                            ev.key,
                            r::Key::Left | r::Key::Right | r::Key::Home | r::Key::End
                        )
                    {
                        return false;
                    }
                    let selection = edit.selection();
                    let (did_change, target) = match &ev.key {
                        r::Key::Text(value) if !ev.mods.cmd && !ev.mods.ctrl => {
                            if !value.chars().any(|c| c.is_ascii_digit()) {
                                return true;
                            }
                            edit.replace_selection(value)
                        }
                        r::Key::Left => (
                            false,
                            selection.map_or(i.saturating_sub(1), |range| range.start),
                        ),
                        r::Key::Right => (
                            false,
                            selection.map_or((i + 1).min(edit.len - 1), |range| {
                                range.end.min(edit.len - 1)
                            }),
                        ),
                        r::Key::Home => (false, 0),
                        r::Key::End => (false, edit.len - 1),
                        r::Key::Backspace | r::Key::Delete if selection.is_some() => {
                            edit.replace_selection("")
                        }
                        r::Key::Backspace => {
                            let target = if edit.digit(i).is_none() {
                                i.saturating_sub(1)
                            } else {
                                i
                            };
                            (edit.clear_slot(target), target)
                        }
                        r::Key::Delete => (edit.clear_slot(i), i),
                        _ => return false,
                    };
                    edit.active = target;
                    edit.sync_editor();
                    if did_change {
                        key_changed(s, &mut Tx::new(tx));
                    }
                    true
                })
                .on_input_paste(move |s: &mut S, content, _| {
                    let edit = paste_access(s);
                    if !content.text().chars().any(|c| c.is_ascii_digit()) {
                        return true;
                    }
                    let (did_change, target) = edit.replace_selection(content.text());
                    edit.active = target;
                    edit.paste_changed = did_change;
                    edit.sync_editor();
                    true
                })
                .on_input_change(move |s: &mut S, tx| {
                    let edit = access(s);
                    let did_change = if std::mem::take(&mut edit.paste_changed) {
                        true
                    } else {
                        // Native editing, IME and autofill replace the whole bounded value.
                        let before = edit.slots;
                        let value = edit.editor.text().to_owned();
                        edit.set_code(&value);
                        before != edit.slots
                    };
                    if did_change {
                        changed(s, &mut Tx::new(tx));
                    }
                })
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let disabled = self.disabled || self.bind.is_none();
        let mut input = r::text_input(&self.editor, text_style(tok::TYPE.headline))
            .key(format!("{}-input", self.key))
            .label(self.label.clone())
            .single_line()
            .input_mode(r::InputMode::Numeric)
            .autofill(r::Autofill::OneTimeCode)
            .w_full()
            .h_full()
            .color(r::Color::TRANSPARENT)
            .caret(r::Color::TRANSPARENT, r::Color::TRANSPARENT);
        if disabled {
            input = input.read_only(true).disabled(true);
        } else if let Some(bind) = self.bind {
            input = bind(ring(input, t, 2.));
        }
        let mut row = r::row().gap(tok::SPACE.s).w_full().flex_wrap();
        for (i, digit) in self.digits.into_iter().enumerate() {
            let active = self.editor.focused && i == self.active && !disabled;
            let selected = self.editor.focused
                && !disabled
                && (self.editor.anchor.min(self.editor.focus)
                    ..self.editor.anchor.max(self.editor.focus))
                    .contains(&i);
            let mut slot = r::row()
                .key(format!("{}-slot-{i}", self.key))
                .size(tok::SIZE.round_button, tok::SIZE.round_button)
                .center()
                .fill(colour(if selected { q.fill2 } else { q.fill }))
                .border(
                    if active || selected { 2. } else { 1. },
                    colour(if active || selected {
                        q.accent_text
                    } else {
                        q.sep
                    }),
                )
                .radius(tok::RADIUS.control)
                .child(
                    r::text(digit.map_or_else(String::new, |c| c.to_string()))
                        .font(text_style(tok::TYPE.headline))
                        .color(colour(q.text)),
                )
                .a11y_hidden();
            if !disabled && let Some(bind) = &self.slot_bind {
                slot = bind(slot, i);
            }
            row = row.child(slot);
        }
        let mut group = r::col()
            .key(self.key.clone())
            .role("group")
            .label(self.label)
            .gap(tok::SPACE.xs)
            .child(r::col().w_full().child(input.absolute(0., 0.)).child(row));
        if let Some(message) = self.error {
            group = group.child(
                r::text(message.clone())
                    .key(format!("{}-error", self.key))
                    .role("alert")
                    .label(message)
                    .font(text_style(tok::TYPE.callout))
                    .color(colour(q.red_text))
                    .wrap(),
            );
        }
        Node::from_el(group)
    }
}
