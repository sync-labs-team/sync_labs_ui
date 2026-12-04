use crate::theme::{colour, text_style};
use crate::{Node, Surface, Theme};
use rune as r;
use sync_labs_ui_tokens as tok;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmptyStateKind {
    #[default]
    Empty,
    Success,
    Unavailable,
}

/// Explicit empty result, not a fabricated item. An action is rendered only when supplied.
/// ```
/// use sync_labs_ui_rune::{EmptyState,Theme,Accent};
/// let _=EmptyState::new("empty","All done").description("No pending items").build(&Theme::new(false,Accent::Blue));
/// ```
pub struct EmptyState {
    key: String,
    title: String,
    description: Option<String>,
    action: Option<Node>,
    announce: bool,
    kind: EmptyStateKind,
}
impl EmptyState {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            description: None,
            action: None,
            announce: true,
            kind: EmptyStateKind::Empty,
        }
    }
    pub fn kind(mut self, kind: EmptyStateKind) -> Self {
        self.kind = kind;
        self
    }
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
    pub fn action(mut self, action: Node) -> Self {
        self.action = Some(action);
        self
    }
    pub fn announce(mut self, on: bool) -> Self {
        self.announce = on;
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let (symbol, ink) = match self.kind {
            EmptyStateKind::Empty => ("—", q.text2),
            EmptyStateKind::Success => ("✓", q.green_text),
            EmptyStateKind::Unavailable => ("!", q.red_text),
        };
        let mut content = r::col()
            .gap(tok::SPACE.s)
            .items_center()
            .w_full()
            .child(
                r::row()
                    .size(52., 52.)
                    .radius(tok::RADIUS.pill)
                    .fill(colour(q.fill))
                    .center()
                    .child(
                        r::text(symbol)
                            .key(format!("{}-symbol", self.key))
                            .color(colour(ink)),
                    )
                    .a11y_hidden(),
            )
            .child(
                r::text(self.title.clone())
                    .font(text_style(tok::TYPE.headline))
                    .color(colour(q.text))
                    .wrap()
                    .a11y_hidden(),
            );
        if let Some(description) = self.description {
            content = content.child(r::text(description).color(colour(q.text2)).wrap());
        }
        if let Some(action) = self.action {
            content = content.child(action.el);
        }
        let mut el = Surface::card(self.key, Node::from_el(content))
            .build(t)
            .el
            .role("status")
            .label(self.title);
        if self.announce {
            el = el.live_region(r::LiveRegion::Polite);
        }
        Node::from_el(el)
    }
}
