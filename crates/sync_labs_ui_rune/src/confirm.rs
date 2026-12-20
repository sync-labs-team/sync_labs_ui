use crate::button::{act, ring};
use crate::overlay;
use crate::theme::colour;
use crate::{Dialog, Node, Theme, Tx, text};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;
type Action<S> = Rc<dyn Fn(&mut S, &mut Tx<'_>)>;
/// Explicit confirmation prompt. The cancel button gets initial focus; Escape and outside
/// dismissal request cancellation. Confirm only emits a host callback, never performs an action.
/// The host closes the prompt after confirmation and owns any application state transition.
/// Without on_cancel, build mounts no modal, because it cannot provide a safe dismissal path.
/// ```
/// use sync_labs_ui_rune::{ConfirmDestructive,Theme,Accent};
/// let mut layer=vec![];
/// ConfirmDestructive::<()>::new("confirm","Confirm","The sample item will be removed").on_cancel(|_:&mut (),_|{}).build(&Theme::new(false,Accent::Blue),&mut layer);
/// ```
pub struct ConfirmDestructive<S: 'static = ()> {
    key: String,
    title: String,
    description: String,
    opener: Option<String>,
    confirm_label: String,
    cancel: Option<Action<S>>,
    confirm: Option<Action<S>>,
    reduced: bool,
    max_height: Option<f32>,
    details: Option<Node>,
}
impl<S: 'static> ConfirmDestructive<S> {
    pub fn new(
        key: impl Into<String>,
        title: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            description: description.into(),
            opener: None,
            confirm_label: "Confirmar".into(),
            cancel: None,
            confirm: None,
            reduced: false,
            max_height: None,
            details: None,
        }
    }
    pub fn opener(mut self, k: impl Into<String>) -> Self {
        self.opener = Some(k.into());
        self
    }
    pub fn confirm_label(mut self, label: impl Into<String>) -> Self {
        self.confirm_label = label.into();
        self
    }
    pub fn on_cancel(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.cancel = Some(Rc::new(f));
        self
    }
    pub fn on_confirm(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.confirm = Some(Rc::new(f));
        self
    }
    pub fn reduced_motion(mut self, on: bool) -> Self {
        self.reduced = on;
        self
    }
    /// Optional additional host-controlled content below the consequence.
    pub fn details(mut self, node: Node) -> Self {
        self.details = Some(node);
        self
    }
    /// Set the dialog height cap; uses the same bounds as Dialog::max_height.
    pub fn max_height(mut self, height: f32) -> Self {
        if height.is_finite() {
            self.max_height = Some(height);
        }
        self
    }
    pub fn build(self, t: &Theme, layer: &mut Vec<Node>) {
        // A modal without a host cancellation path is never mounted.
        if self.cancel.is_none() {
            return;
        }
        let q = t.tone();
        let key = self.key;
        let cancel_key = format!("{key}-cancel");
        let mut cancel = r::row()
            .key(cancel_key.clone())
            .role("button")
            .label("Cancelar")
            .min_h(36.)
            .min_w(72.)
            .radius(tok::RADIUS.control)
            .padding(tok::SPACE.s)
            .center()
            .fill(colour(q.card))
            .border(1., colour(q.sep))
            .child(r::text("Cancelar").color(colour(q.text)).a11y_hidden());
        let to = self.opener.clone();
        if let Some(f) = &self.cancel {
            let f = f.clone();
            cancel = act(move |s, tx| {
                overlay::back(tx, to.as_deref());
                f(s, tx);
            })
            .apply(ring(cancel, t, -2.));
        } else {
            cancel = cancel.disabled(true);
        }
        let mut confirm = r::row()
            .key(format!("{key}-do"))
            .role("button")
            .label(self.confirm_label.clone())
            .min_h(36.)
            .min_w(72.)
            .radius(tok::RADIUS.control)
            .padding(tok::SPACE.s)
            .center()
            .fill(colour(q.card))
            .border(2., colour(q.red_text))
            .child(
                r::text(self.confirm_label)
                    .font(crate::theme::text_style(tok::TYPE.body_strong))
                    .color(colour(q.red_text))
                    .wrap()
                    .a11y_hidden(),
            );
        if let Some(f) = self.confirm {
            let to = self.opener.clone();
            confirm = act(move |s, tx| {
                overlay::back(tx, to.as_deref());
                f(s, tx);
            })
            .apply(ring(confirm, t, -2.));
        } else {
            confirm = confirm.disabled(true);
        }
        let footer = Node::from_el(
            r::row()
                .w_full()
                .flex_wrap()
                .justify_end()
                .gap(tok::SPACE.s)
                .child(cancel)
                .child(confirm),
        );
        let mut body = crate::col()
            .w_full()
            .gap(tok::SPACE.s)
            .child(text(self.description.clone()).wrap().color(q.text));
        if let Some(details) = self.details {
            body = body.child(details);
        }
        let mut dialog = Dialog::new(key, self.title)
            .warning_mark()
            .alert_description(self.description)
            .body(body)
            .footer(footer)
            .reduced_motion(self.reduced)
            .initial_focus(cancel_key);
        if let Some(height) = self.max_height {
            dialog = dialog.max_height(height);
        }
        if let Some(to) = self.opener {
            dialog = dialog.opener(to);
        }
        if let Some(f) = self.cancel {
            dialog = dialog.on_close(move |s: &mut S, tx| f(s, tx));
        }
        dialog.build(t, layer);
    }
}
