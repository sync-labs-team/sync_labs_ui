use crate::button::{act, ring};
use crate::overlay;
use crate::preview_wiring::{self, PreviewEvent, Toggle};
use crate::theme::{colour, kit, shadow, text_style};
use crate::{Node, Theme, Tx};
use rune as r;
use rune_kit as rk;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;
/// Host-controlled interactive context card. Pointer/focus/touch open, Escape or explicit
/// close returns to the trigger. The anchor content is passive when on_toggle owns the action.
/// Apply each event to the host PreviewState and render show(state.showing()).
/// ```
/// use sync_labs_ui_rune::{HoverCard,Theme,Accent,text};
/// let mut layer=vec![];
/// let _=HoverCard::<()>::new("peek",text("Project"),text("Details")).show(true).build(&Theme::new(false,Accent::Blue),&mut layer);
/// ```
pub struct HoverCard<S: 'static = ()> {
    key: String,
    anchor: Node,
    body: Node,
    name: Option<String>,
    label: String,
    show: bool,
    toggle: Option<Toggle<S>>,
}
impl<S: 'static> HoverCard<S> {
    pub fn new(key: impl Into<String>, anchor: Node, body: Node) -> Self {
        Self {
            key: key.into(),
            anchor,
            body,
            name: None,
            label: "Prévia de contexto".into(),
            show: false,
            toggle: None,
        }
    }
    pub fn anchor_label(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
    pub fn label(mut self, name: impl Into<String>) -> Self {
        self.label = name.into();
        self
    }
    pub fn show(mut self, on: bool) -> Self {
        self.show = on;
        self
    }
    /// Input intents, not guessed visibility. Apply them to the host PreviewState.
    pub fn on_toggle(mut self, f: impl Fn(&mut S, PreviewEvent, &mut Tx<'_>) + 'static) -> Self {
        self.toggle = Some(Rc::new(f));
        self
    }
    pub fn build(self, t: &Theme, layer: &mut Vec<Node>) -> Node {
        let q = t.tone();
        let anchor_key = format!("{}-anchor", self.key);
        let anchor = preview_wiring::anchor(
            self.anchor,
            preview_wiring::AnchorWiring {
                key: &anchor_key,
                panel: &self.key,
                name: self.name,
                show: self.show,
                interactive: true,
                toggle: self.toggle.as_ref(),
            },
            t,
        );
        if self.show {
            let mut head = r::row().w_full().center_y().gap(tok::SPACE.s).child(
                r::text(self.label.clone())
                    .font(text_style(tok::TYPE.callout_strong))
                    .color(colour(q.text))
                    .grow(1.)
                    .shrink()
                    .wrap(),
            );
            if let Some(f) = &self.toggle {
                let f = f.clone();
                let back = anchor_key.clone();
                head = head.child(
                    act(move |s, tx| {
                        f(s, PreviewEvent::Dismiss, tx);
                        tx.focus(&back);
                    })
                    .apply(ring(
                        overlay::close_button(
                            format!("{}-close", self.key),
                            "Fechar prévia".into(),
                            32.,
                            14.,
                            q,
                        ),
                        t,
                        -2.,
                    )),
                );
            }
            let mut card = r::col()
                .key(self.key.clone())
                .role("group")
                .label(self.label)
                .w(280.)
                .max_w(320.)
                .padding(tok::SPACE.m)
                .gap(tok::SPACE.s)
                .radius(tok::RADIUS.card)
                .fill(colour(q.menu))
                .child(head)
                .child(self.body.el);
            card = tok::SHADOW
                .menu
                .iter()
                .fold(card, |e, l| e.box_shadow(shadow(q, l)));
            card = preview_wiring::panel(card, &anchor_key, self.toggle.as_ref());
            layer.push(Node::from_el(rk::popover::anchored(
                kit(t),
                card,
                &anchor_key,
                rk::Placement::BottomStart,
                0.,
            )));
        }
        anchor
    }
}
