use crate::button::{Act, act, ring};
use crate::theme::{colour, text_style};
use crate::{Node, Theme, Tx};
use rune as r;
use sync_labs_ui_tokens as tok;
/// Passive label, explicit filter toggle and independent removal.
/// ```
/// use sync_labs_ui_rune::{Chip,Theme,Accent};
/// let _=Chip::new("chip","Active").selected(true).on_toggle(|_: &mut (),_,_|{}).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Chip {
    key: String,
    label: String,
    selected: bool,
    disabled: bool,
    toggle: Option<Box<dyn FnOnce(bool) -> Act>>,
    remove: Option<Act>,
}
impl Chip {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            selected: false,
            disabled: false,
            toggle: None,
            remove: None,
        }
    }
    pub fn selected(mut self, v: bool) -> Self {
        self.selected = v;
        self
    }
    pub fn disabled(mut self, v: bool) -> Self {
        self.disabled = v;
        self
    }
    pub fn on_toggle<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.toggle = Some(Box::new(move |next| act(move |s, tx| f(s, next, tx))));
        self
    }
    pub fn on_remove<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.remove = Some(act(f));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let mut root = r::row()
            .key(self.key.clone())
            .radius(tok::RADIUS.pill)
            .fill(colour(if self.selected { q.fill2 } else { q.fill }))
            .center_y()
            .shrink()
            .gap(tok::SPACE.xxs);
        let mut body = r::row()
            .key(format!("{}-toggle", self.key))
            .min_w(32.)
            .min_h(32.)
            .px(tok::SPACE.s)
            .radius(tok::RADIUS.pill)
            .center_y()
            .shrink()
            .child(
                r::text(self.label.clone())
                    .font(text_style(tok::TYPE.callout))
                    .color(colour(if self.disabled {
                        q.text2
                    } else if self.selected {
                        q.accent_text
                    } else {
                        q.text
                    }))
                    .wrap()
                    .shrink(),
            );
        if let Some(toggle) = self.toggle {
            body = body
                .role("button")
                .label(self.label.clone())
                .checked(self.selected);
            if self.disabled {
                body = body.disabled(true);
            } else {
                body = toggle(!self.selected).apply(ring(body, t, -2.));
            }
        }
        root = root.child(body);
        if let Some(remove) = self.remove {
            let mut button = r::row()
                .key(format!("{}-remove", self.key))
                .role("button")
                .label(format!("Remover {}", self.label))
                .size(32., 32.)
                .radius(tok::RADIUS.pill)
                .center()
                .child(r::text("×").color(colour(q.text2)).a11y_hidden());
            button = if self.disabled {
                button.disabled(true)
            } else {
                remove.apply(ring(button, t, -2.))
            };
            root = root.child(button);
        }
        Node::from_el(root)
    }
}
