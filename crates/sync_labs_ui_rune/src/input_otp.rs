use crate::button::ring;
use crate::theme::{colour, kit, text_style};
use crate::{Node, TextEdit, Theme, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;

const MAX_SLOTS: usize = 12;

/// Host-owned draft of a short numeric code. Length is bounded to 1..=12.
/// Does not verify, submit, persist or retrieve any code.
pub struct OtpEdit {
    len: usize,
    slots: [TextEdit; MAX_SLOTS],
}
impl OtpEdit {
    pub fn new(length: usize, value: &str) -> Self {
        let mut edit = Self {
            len: length.clamp(1, MAX_SLOTS),
            slots: std::array::from_fn(|_| TextEdit::default()),
        };
        edit.set_code(value);
        edit
    }
    pub fn length(&self) -> usize {
        self.len
    }
    pub fn digit(&self, index: usize) -> Option<char> {
        (index < self.len)
            .then(|| self.slots[index].text())
            .and_then(|s| {
                let mut chars = s.chars();
                chars
                    .next()
                    .filter(|c| c.is_ascii_digit() && chars.next().is_none())
            })
    }
    /// Only a fully populated draft is returned as a code.
    pub fn code(&self) -> Option<String> {
        (0..self.len).map(|i| self.digit(i)).collect()
    }
    /// Replace the draft with bounded ASCII digits; clear every remaining slot.
    pub fn set_code(&mut self, value: &str) {
        for edit in &mut self.slots {
            edit.clear();
        }
        self.apply(0, value);
    }
    fn apply(&mut self, start: usize, value: &str) -> (bool, usize) {
        if start >= self.len {
            return (false, self.len - 1);
        }
        let mut next = start;
        let mut changed = false;
        for digit in value
            .chars()
            .filter(char::is_ascii_digit)
            .take(self.len - start)
        {
            let old = self.digit(next);
            if old != Some(digit) {
                self.slots[next].set_text(&digit.to_string());
                changed = true;
            }
            next += 1;
        }
        (changed, next.min(self.len - 1))
    }
    fn clear_slot(&mut self, index: usize) -> bool {
        if index >= self.len || self.slots[index].text().is_empty() {
            return false;
        }
        self.slots[index].clear();
        true
    }
}

/// Independent digit slots backed by real text editors, not a hidden textbox.
/// The app supplies the draft and change callback. Each slot is named and focusable,
/// paste fills from the current slot, typing advances, and arrows move between slots.
/// No automatic submit or autofill. Use synthetic examples, never live credentials.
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
    editors: Vec<r::TextEdit>,
    disabled: bool,
    error: Option<String>,
    bind: Option<Rc<dyn Fn(r::El, usize) -> r::El>>,
}
impl InputOtp {
    pub fn new(key: impl Into<String>, label: impl Into<String>, edit: &OtpEdit) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            editors: edit.slots[..edit.len]
                .iter()
                .map(|s| s.inner().clone())
                .collect(),
            disabled: false,
            error: None,
            bind: None,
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
        let root = self.key.clone();
        self.bind = Some(Rc::new(move |el, i| {
            let read = access.clone();
            let key_access = access.clone();
            let paste_access = access.clone();
            let input_access = access.clone();
            let key_changed = changed.clone();
            let input_changed = changed.clone();
            let key_root = root.clone();
            let input_root = root.clone();
            el.on_edit(move |s: &mut S| read(s).slots[i].inner_mut())
                .on_input_key(move |s: &mut S, ev, tx| {
                    let edit = key_access(s);
                    if i >= edit.len {
                        return true;
                    }
                    let (did_change, target) = match &ev.key {
                        r::Key::Text(value) if !ev.mods.cmd && !ev.mods.ctrl => {
                            edit.apply(i, value)
                        }
                        r::Key::Left => (false, i.saturating_sub(1)),
                        r::Key::Right => (false, (i + 1).min(edit.len - 1)),
                        r::Key::Home => (false, 0),
                        r::Key::End => (false, edit.len - 1),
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
                    tx.focus(format!("{key_root}-slot-{target}"), true);
                    if did_change {
                        key_changed(s, &mut Tx::new(tx));
                    }
                    true
                })
                .on_input_paste(move |s: &mut S, content, _| {
                    // Rune compares the focused editor before/after this hook and fires
                    // on_input_change once if it changed. Stage only that editor here;
                    // the change handler below distributes the digits and notifies host.
                    let edit = paste_access(s);
                    if i < edit.len {
                        let value: String = content
                            .text()
                            .chars()
                            .filter(char::is_ascii_digit)
                            .take(edit.len - i)
                            .collect();
                        if !value.is_empty() && value != edit.slots[i].text() {
                            edit.slots[i].set_text(&value);
                        }
                    }
                    true
                })
                .on_input_change(move |s: &mut S, tx| {
                    // IME / accessibility / runtime editor changes still normalize on commit.
                    let edit = input_access(s);
                    if i < edit.len {
                        let value = edit.slots[i].text().to_owned();
                        edit.clear_slot(i);
                        let (_, target) = edit.apply(i, &value);
                        tx.focus(format!("{input_root}-slot-{target}"), true);
                        input_changed(s, &mut Tx::new(tx));
                    }
                })
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let len = self.editors.len();
        let disabled = self.disabled || self.bind.is_none();
        let mut row = r::row().gap(tok::SPACE.s).w_full();
        for (i, editor) in self.editors.into_iter().enumerate() {
            let mut slot = r::text_input(&editor, text_style(tok::TYPE.headline))
                .key(format!("{}-slot-{i}", self.key))
                .label(format!("{} — {}/{}", self.label, i + 1, len))
                .single_line()
                .input_mode(r::InputMode::Numeric)
                .size(tok::SIZE.round_button, tok::SIZE.round_button)
                .align(r::Align::Center)
                .align_y(r::Align::Center)
                .color(colour(q.text))
                .caret(colour(q.text), kit(t).selection())
                .fill(colour(q.fill))
                .border(1., colour(q.sep))
                .radius(tok::RADIUS.control);
            if disabled {
                slot = slot.read_only(true).disabled(true);
            } else if let Some(bind) = &self.bind {
                slot = bind(ring(slot, t, 2.), i);
            }
            row = row.child(slot);
        }
        let mut group = r::col()
            .key(self.key.clone())
            .role("group")
            .label(self.label)
            .gap(tok::SPACE.xs)
            .child(Node::from_el(row).wrap_children().el);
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
