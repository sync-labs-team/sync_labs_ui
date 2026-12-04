use crate::preview_wiring::{self, PreviewEvent, Toggle};
use crate::theme::{colour, kit, text_style};
use crate::{Node, Theme, Tx};
use rune as r;
use rune_kit as rk;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;

/// Noninteractive auxiliary text. The host owns visibility. When using on_toggle, pass a
/// passive anchor content Node (the component wires the trigger) and its independent name.
/// Apply input intents to the host PreviewState, and render open(state.showing()).
/// ```
/// use sync_labs_ui_rune::{Tooltip,Theme,Accent,text};
/// let mut layer=vec![];
/// let _=Tooltip::<()>::new("tip","Additional help",text("Help")).anchor_label("Help").open(true).build(&Theme::new(false,Accent::Blue),&mut layer);
/// ```
pub struct Tooltip<S: 'static = ()> {
    key: String,
    label: String,
    anchor: Node,
    name: Option<String>,
    show: bool,
    toggle: Option<Toggle<S>>,
}
impl<S: 'static> Tooltip<S> {
    pub fn new(key: impl Into<String>, label: impl Into<String>, anchor: Node) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            anchor,
            name: None,
            show: false,
            toggle: None,
        }
    }
    pub fn anchor_label(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
    pub fn open(mut self, on: bool) -> Self {
        self.show = on;
        self
    }
    /// Input intents, not guessed visibility. Apply each event to a host PreviewState.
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
                interactive: false,
                toggle: self.toggle.as_ref(),
            },
            t,
        );
        if self.show {
            let tip = r::col()
                .key(self.key.clone())
                .role("tooltip")
                .label(self.label.clone())
                .max_w(250.)
                .padding(tok::SPACE.s)
                .radius(tok::RADIUS.control)
                .fill(colour(q.toast_bg))
                .child(
                    r::text(self.label)
                        .font(text_style(tok::TYPE.caption))
                        .color(colour(q.toast_fg))
                        .wrap()
                        .a11y_hidden(),
                );
            layer.push(Node::from_el(rk::popover::anchored(
                kit(t),
                preview_wiring::panel(tip, &anchor_key, self.toggle.as_ref()),
                &anchor_key,
                rk::Placement::BottomStart,
                0.,
            )));
        }
        anchor
    }
}
