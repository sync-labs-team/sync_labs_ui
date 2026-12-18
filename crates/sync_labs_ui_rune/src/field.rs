use crate::theme::{colour, text_style};
use crate::{Button, Node, Select, TextField, Theme, Tx};
use rune as r;
use sync_labs_ui_tokens as tok;

type Submit = Box<dyn FnOnce(Button, Option<String>) -> Button>;

/// Label, required state and feedback for an application-owned field.
/// ```
/// use sync_labs_ui_rune::{Field, text, Theme, Accent};
/// let _ = Field::new("field", "Name", text("Sample")).required(true).build(&Theme::new(false, Accent::Blue));
/// ```
pub struct Field {
    key: String,
    label: String,
    child: Node,
    editor: Option<TextField>,
    selector: Option<Select>,
    help: Option<String>,
    error: Option<String>,
    required: bool,
    input_key: Option<String>,
}
impl Field {
    pub fn new(key: impl Into<String>, label: impl Into<String>, child: Node) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            child,
            editor: None,
            selector: None,
            help: None,
            error: None,
            required: false,
            input_key: None,
        }
    }
    /// Compose a TextField before rendering so accessibility metadata reaches its actual editor.
    pub fn editor(key: impl Into<String>, label: impl Into<String>, editor: TextField) -> Self {
        let mut field = Self::new(key, label, Node::from_el(r::el()));
        field.editor = Some(editor);
        field
    }
    /// Compose a Select before rendering so the field metadata reaches its combobox.
    pub fn select(key: impl Into<String>, label: impl Into<String>, selector: Select) -> Self {
        let mut field = Self::new(key, label, Node::from_el(r::el()));
        field.selector = Some(selector);
        field
    }
    pub fn help(mut self, s: impl Into<String>) -> Self {
        self.help = Some(s.into());
        self
    }
    pub fn error(mut self, s: impl Into<String>) -> Self {
        self.error = Some(s.into());
        self
    }
    pub fn required(mut self, b: bool) -> Self {
        self.required = b;
        self
    }
    /// Key of the associated editor (the host's focus target).
    pub fn input_key(mut self, k: impl Into<String>) -> Self {
        self.input_key = Some(k.into());
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key;
        let label_key = format!("{key}-label");
        let mut caption = r::text(if self.required {
            format!("{} *", self.label)
        } else {
            self.label.clone()
        })
        .key(label_key.clone())
        .font(text_style(tok::TYPE.callout_strong))
        .color(colour(q.text));
        if let Some(k) = self.input_key {
            caption = caption.controls(k)
        }
        let description = [self.help.as_deref(), self.error.as_deref()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(". ");
        let required = self.required;
        let invalid = self.error.is_some();
        let name = self.label.clone();
        let decorate = move |el: r::El| {
            el.label(name)
                .labelled_by(label_key)
                .required(required)
                .invalid(invalid)
                .description(description)
        };
        let child = if let Some(editor) = self.editor {
            editor.map_input(decorate).build(t).el
        } else if let Some(selector) = self.selector {
            selector.map_trigger(decorate).build(t).el
        } else {
            decorate(self.child.el)
        };
        let mut wrap = r::col()
            .key(key.clone())
            .role("group")
            .label(self.label)
            .w_full()
            .gap(tok::SPACE.xs)
            .child(caption)
            .child(child);
        if let Some(help) = self.help {
            wrap = wrap.child(
                r::text(help)
                    .key(format!("{key}-help"))
                    .color(colour(q.text2))
                    .wrap(),
            );
        }
        if let Some(error) = self.error {
            wrap = wrap.child(
                r::text(error)
                    .key(format!("{key}-error"))
                    .role("alert")
                    .color(colour(q.red_text))
                    .wrap(),
            );
        }
        Node::from_el(wrap)
    }
}
/// A form only asks the host to submit. A host-supplied first error focuses its input instead.
/// ```
/// use sync_labs_ui_rune::{Form, text, Theme, Accent};
/// let _ = Form::new("form").field(text("Example")).build(&Theme::new(false, Accent::Blue));
/// ```
pub struct Form {
    key: String,
    fields: Vec<Node>,
    footer: Option<Node>,
    error: Option<String>,
    pending: bool,
    primary_label: Option<String>,
    submit: Option<Submit>,
}
impl Form {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            fields: vec![],
            footer: None,
            error: None,
            pending: false,
            primary_label: None,
            submit: None,
        }
    }
    pub fn field(mut self, n: Node) -> Self {
        self.fields.push(n);
        self
    }
    pub fn footer(mut self, n: Node) -> Self {
        self.footer = Some(n);
        self
    }
    pub fn first_error(mut self, key: impl Into<String>) -> Self {
        self.error = Some(key.into());
        self
    }
    /// Use a filled primary submit action with a host-supplied label.
    /// The default neutral Submit action and validation behavior remain available.
    pub fn primary_submit(mut self, label: impl Into<String>) -> Self {
        self.primary_label = Some(label.into());
        self
    }
    pub fn pending(mut self, on: bool) -> Self {
        self.pending = on;
        self
    }
    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.submit = Some(Box::new(move |b, first| {
            b.on_press(move |s: &mut S, tx| {
                if let Some(k) = &first {
                    tx.focus(k)
                } else {
                    f(s, tx)
                }
            })
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let mut wrap = r::col()
            .key(self.key.clone())
            .role("form")
            .label("Form")
            .w_full()
            .gap(tok::SPACE.m)
            .children(self.fields.into_iter().map(|n| n.el));
        if let Some(footer) = self.footer {
            wrap = wrap.child(footer.el)
        }
        let key = format!("{}-submit", self.key);
        let mut submit = match self.primary_label {
            Some(label) => Button::primary_row(
                key,
                if self.pending {
                    "Submitting".into()
                } else {
                    label
                },
            ),
            None => Button::row(key, if self.pending { "Submitting" } else { "Submit" }),
        }
        .disabled(self.pending || self.submit.is_none());
        if let Some(f) = self.submit {
            submit = f(submit, self.error)
        }
        Node::from_el(wrap.child(submit.build(t).el))
    }
}
