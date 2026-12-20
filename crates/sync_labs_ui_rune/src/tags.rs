use crate::theme::{colour, text_style};
use crate::{Button, Node, TextEdit, TextField, Theme, Tx};
use rune as r;
use std::collections::HashSet;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;
type Add = Box<dyn FnOnce(TextField, Button, Vec<String>) -> (TextField, Button)>;

/// Application-owned stable tag identity and visible name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    pub id: String,
    pub label: String,
}
/// Wrapping tag editor; deletion and additions are requests, never hidden mutations.
/// ```
/// use sync_labs_ui_rune::{Tags,Tag,Theme,Accent};
/// let _=Tags::new("tags","Labels", &[Tag{id:"a".into(),label:"Draft".into()}]).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Tags<'a> {
    key: String,
    label: String,
    values: &'a [Tag],
    edit: Option<&'a TextEdit>,
    disabled: bool,
    error: Option<String>,
    add: Option<Add>,
    remove: Option<Rc<dyn Fn(Button, String) -> Button>>,
}
impl<'a> Tags<'a> {
    pub fn new(key: impl Into<String>, label: impl Into<String>, values: &'a [Tag]) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            values,
            edit: None,
            disabled: false,
            error: None,
            add: None,
            remove: None,
        }
    }
    pub fn edit(mut self, edit: &'a TextEdit) -> Self {
        self.edit = Some(edit);
        self
    }
    pub fn disabled(mut self, b: bool) -> Self {
        self.disabled = b;
        self
    }
    pub fn error(mut self, s: impl Into<String>) -> Self {
        self.error = Some(s.into());
        self
    }
    pub fn on_add<S: 'static>(
        mut self,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        let access = Rc::new(access);
        let a = access.clone();
        let f = Rc::new(f);
        self.add = Some(Box::new(move |field, button, duplicates| {
            let enter_access = access.clone();
            let click_access = access.clone();
            let enter_f = f.clone();
            let click_f = f.clone();
            let enter_dups = duplicates.clone();
            let field = field.on_edit(move |s| a(s)).on_submit(move |s, tx| {
                let value = enter_access(s).text().trim().to_owned();
                if !value.is_empty() && !enter_dups.contains(&value.to_lowercase()) {
                    enter_f(s, value, tx)
                }
            });
            let button = button.on_press(move |s: &mut S, tx| {
                let value = click_access(s).text().trim().to_owned();
                if !value.is_empty() && !duplicates.contains(&value.to_lowercase()) {
                    click_f(s, value, tx)
                }
            });
            (field, button)
        }));
        self
    }
    pub fn on_remove<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.remove = Some(Rc::new(move |button, id| {
            let f = f.clone();
            button.on_press(move |s: &mut S, tx| f(s, id.clone(), tx))
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key;
        let mut list = r::row()
            .key(format!("{key}-list"))
            .role("list")
            .w_full()
            .flex_wrap()
            .gap(tok::SPACE.s);
        let mut seen = HashSet::new();
        for tag in self.values {
            if !seen.insert(tag.id.as_str()) {
                continue;
            }
            let mut remove = Button::row(format!("{key}-remove-{}", tag.id), "×")
                .disabled(self.disabled || self.remove.is_none());
            if let Some(f) = &self.remove {
                remove = f(remove, tag.id.clone())
            }
            let chip = r::row()
                .key(format!("{key}-tag-{}", tag.id))
                .role("listitem")
                .label(tag.label.clone())
                .center_y()
                .max_w(240.)
                .shrink()
                .radius(tok::RADIUS.pill)
                .fill(colour(q.fill2))
                .pl(tok::SPACE.m)
                .pr(tok::SPACE.xs)
                .py(tok::SPACE.xs)
                .gap(tok::SPACE.xs)
                .child(
                    r::text(tag.label.clone())
                        .font(text_style(tok::TYPE.body))
                        .color(colour(q.text))
                        .wrap_anywhere()
                        .shrink(),
                )
                .child(
                    remove
                        .build(t)
                        .el
                        .w(32.)
                        .padding(0.)
                        .center()
                        .label(format!("Remove {}", tag.label)),
                );
            list = list.child(chip)
        }
        if seen.is_empty() {
            list = list.child(r::text("No tags").role("status").color(colour(q.text2)))
        }
        let mut wrap = r::col()
            .key(key.clone())
            .role("group")
            .label(self.label.clone())
            .w_full()
            .gap(tok::SPACE.s)
            .child(
                r::text(self.label.clone())
                    .font(text_style(tok::TYPE.callout_strong))
                    .color(colour(q.text)),
            );
        if let Some(edit) = self.edit {
            let mut field = TextField::new(
                format!("{key}-add"),
                edit,
                self.disabled || self.add.is_none(),
            )
            .label("Add tag");
            let duplicates: Vec<_> = self
                .values
                .iter()
                .flat_map(|tag| [tag.id.to_lowercase(), tag.label.trim().to_lowercase()])
                .collect();
            let value = edit.text().trim().to_lowercase();
            let duplicate = !value.is_empty() && duplicates.contains(&value);
            let mut button = Button::primary_row(format!("{key}-add-button"), "Adicionar")
                .disabled(self.disabled || self.add.is_none() || value.is_empty() || duplicate);
            if let Some(f) = self.add {
                (field, button) = f(field, button, duplicates)
            }
            if duplicate {
                const DUPLICATE_ERROR: &str = "Tag already exists";
                let message = self
                    .error
                    .filter(|err| !err.is_empty() && err != DUPLICATE_ERROR)
                    .map_or_else(
                        || DUPLICATE_ERROR.to_owned(),
                        |err| {
                            format!(
                                "{err}
{DUPLICATE_ERROR}"
                            )
                        },
                    );
                field = field.error(message)
            } else if let Some(err) = self.error {
                field = field.error(err)
            }
            wrap = wrap.child(
                r::row()
                    .w_full()
                    .gap(tok::SPACE.s)
                    .child(field.build(t).el.grow(1.).shrink())
                    .child(button.build(t).el.w(96.)),
            );
        }
        Node::from_el(wrap.child(list))
    }
}
