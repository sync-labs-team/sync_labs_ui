use rune as r;
#[derive(Default)]
pub struct TextEdit {
    edit: r::TextEdit,
}
impl TextEdit {
    pub fn new(t: &str) -> Self {
        Self {
            edit: r::TextEdit::new(t),
        }
    }
    pub fn text(&self) -> &str {
        &self.edit.text
    }
    pub fn set_text(&mut self, t: &str) {
        self.edit.replace_text(t)
    }
    pub fn clear(&mut self) {
        self.edit.clear()
    }
    pub fn is_focused(&self) -> bool {
        self.edit.focused
    }
    pub(crate) fn snapshot(&self) -> Self {
        Self {
            edit: self.edit.clone(),
        }
    }
    pub(crate) fn inner(&self) -> &r::TextEdit {
        &self.edit
    }
    pub(crate) fn inner_mut(&mut self) -> &mut r::TextEdit {
        &mut self.edit
    }
}
