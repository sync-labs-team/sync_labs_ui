use crate::{Node, TextEdit, TextField, Theme, Tx};
use rune as r;
use std::rc::Rc;
pub use sync_labs_ui_core::fields::Mask;

fn format_draft(mask: Mask, edit: &mut TextEdit) -> String {
    let digits = mask.normalize(edit.text());
    let display = mask.display(&digits);
    if edit.text() == display || edit.inner().is_composing() {
        return digits;
    }

    // Map each caret by significant-digit ordinal, accounting for Money's padded zeros.
    let map_caret = |offset| {
        let mut before = edit
            .text()
            .get(..offset)
            .unwrap_or(edit.text())
            .bytes()
            .filter(u8::is_ascii_digit)
            .count();
        if mask == Mask::Money {
            let old_total = edit.text().bytes().filter(u8::is_ascii_digit).count();
            let new_total = display.bytes().filter(u8::is_ascii_digit).count();
            before = before.saturating_sub(old_total.saturating_sub(digits.len()))
                + new_total.saturating_sub(digits.len());
        }
        if before == 0 {
            0
        } else {
            display
                .bytes()
                .enumerate()
                .filter(|(_, b)| b.is_ascii_digit())
                .nth(before - 1)
                .map_or(display.len(), |(i, _)| i + 1)
        }
    };
    let anchor = map_caret(edit.inner().anchor);
    let focus = map_caret(edit.inner().focus);
    edit.set_text(&display);
    edit.inner_mut().anchor = anchor;
    edit.inner_mut().focus = focus;
    digits
}
/// Text field limited to digits, with a formatted display and separate callback value.
/// ```
/// use sync_labs_ui_rune::{MaskedField, Mask, TextEdit, Theme, Accent};
/// let edit=TextEdit::new("");
/// let _=MaskedField::new("cpf","CPF",Mask::Cpf,&edit).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct MaskedField<'a> {
    key: String,
    label: String,
    mask: Mask,
    edit: &'a TextEdit,
    disabled: bool,
    error: Option<String>,
    bind: Option<Box<dyn FnOnce(TextField) -> TextField>>,
}
impl<'a> MaskedField<'a> {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        mask: Mask,
        edit: &'a TextEdit,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            mask,
            edit,
            disabled: false,
            error: None,
            bind: None,
        }
    }
    pub fn disabled(mut self, b: bool) -> Self {
        self.disabled = b;
        self
    }
    pub fn error(mut self, s: impl Into<String>) -> Self {
        self.error = Some(s.into());
        self
    }
    /// The editable draft stores the formatted text; callbacks receive normalized digits.
    /// Raw initial text is formatted on first edit access without requesting a value change.
    pub fn on_change<S: 'static>(
        mut self,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        let mask = self.mask;
        // If the host supplied raw initial digits, synchronize its live draft on access
        // before Rune selects or edits against the already formatted presentation.
        let initial = (mask.display(self.edit.text()) != self.edit.text())
            .then(|| self.edit.text().to_owned());
        let access = Rc::new(access);
        let read = access.clone();
        let key_access = access.clone();
        let key_callback = Rc::new(f);
        let change_callback = key_callback.clone();
        self.bind = Some(Box::new(move |field| {
            field
                .on_edit(move |s| {
                    let edit = read(s);
                    if initial.as_deref() == Some(edit.text()) {
                        format_draft(mask, edit);
                    }
                    edit
                })
                .map_input(move |el| {
                    el.on_input_change(move |s: &mut S, tx| {
                        let edit = access(s);
                        let digits = format_draft(mask, edit);
                        change_callback(s, digits, &mut Tx::new(tx));
                    })
                    .on_input_key(move |s: &mut S, ev, tx| {
                        if ev.key != r::Key::Backspace {
                            return false;
                        }
                        let edit = key_access(s);
                        let model = edit.inner();
                        // Native IME composition is updated by Preedit/Commit events.
                        // Falling through here would delete committed text and cancel it.
                        if model.is_composing() {
                            return true;
                        }
                        if model.anchor != model.focus {
                            return false;
                        }
                        let Some((display, at)) =
                            mask.backspace_separator(edit.text(), model.focus)
                        else {
                            return false;
                        };
                        let digits = mask.normalize(&display);
                        edit.set_text(&display);
                        edit.inner_mut().anchor = at;
                        edit.inner_mut().focus = at;
                        key_callback(s, digits, &mut Tx::new(tx));
                        true
                    })
                })
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let mut normalized = self.edit.snapshot();
        format_draft(self.mask, &mut normalized);
        let editor = if normalized.text() == self.edit.text() {
            self.edit
        } else {
            &normalized
        };
        let mut field = TextField::new(self.key, editor, self.disabled || self.bind.is_none())
            .label(self.label);
        if let Some(error) = self.error {
            field = field.error(error)
        }
        if !self.disabled
            && let Some(f) = self.bind
        {
            field = f(field)
        }
        field.build(t)
    }
}
