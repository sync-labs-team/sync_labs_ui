use crate::{Node, TextEdit, TextField, Theme, Tx};
use rune as r;
use std::rc::Rc;
pub use sync_labs_ui_core::fields::Mask;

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
    pub fn on_change<S: 'static>(
        mut self,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        let mask = self.mask;
        let access = Rc::new(access);
        let read = access.clone();
        let key_access = access.clone();
        let key_callback = Rc::new(f);
        let change_callback = key_callback.clone();
        self.bind = Some(Box::new(move |field| {
            field.on_edit(move |s| read(s)).map_input(move |el| {
                el.on_input_change(move |s: &mut S, tx| {
                    let edit = access(s);
                    let digits = mask.normalize(edit.text());
                    let cursor = edit.inner().focus;
                    let mut before = edit
                        .text()
                        .get(..cursor)
                        .unwrap_or(edit.text())
                        .bytes()
                        .filter(u8::is_ascii_digit)
                        .count();
                    if mask == Mask::Money {
                        let total = edit.text().bytes().filter(u8::is_ascii_digit).count();
                        before = before.saturating_sub(total.saturating_sub(digits.len()));
                    }
                    let display = mask.display(&digits);
                    if edit.text() != display {
                        edit.set_text(&display);
                        let before = if mask == Mask::Money {
                            before
                                + display
                                    .bytes()
                                    .filter(u8::is_ascii_digit)
                                    .count()
                                    .saturating_sub(digits.len())
                        } else {
                            before
                        };
                        let at = if before == 0 {
                            0
                        } else {
                            display
                                .bytes()
                                .enumerate()
                                .filter(|(_, b)| b.is_ascii_digit())
                                .nth(before - 1)
                                .map_or(display.len(), |(i, _)| i + 1)
                        };
                        edit.inner_mut().anchor = at;
                        edit.inner_mut().focus = at;
                    }
                    change_callback(s, digits, &mut Tx::new(tx));
                })
                .on_input_key(move |s: &mut S, ev, tx| {
                    if ev.key != r::Key::Backspace {
                        return false;
                    }
                    let edit = key_access(s);
                    let model = edit.inner();
                    if model.anchor != model.focus {
                        return false;
                    }
                    let Some((display, at)) = mask.backspace_separator(edit.text(), model.focus)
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
        let normalized = TextEdit::new(&self.mask.display(self.edit.text()));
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
