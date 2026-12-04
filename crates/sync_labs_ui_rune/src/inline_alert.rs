use crate::theme::{colour, text_style};
use crate::{Node, Theme};
use rune as r;
use sync_labs_ui_tokens as tok;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InlineAlertKind {
    Info,
    Success,
    Warning,
    Error,
}
/// Non-modal message. Only urgent errors use role alert; no implicit close or retry.
/// ```
/// use sync_labs_ui_rune::{InlineAlert,InlineAlertKind,Theme,Accent};
/// let _=InlineAlert::new("notice","Info",InlineAlertKind::Info).body("Local data").build(&Theme::new(false,Accent::Blue));
/// ```
pub struct InlineAlert {
    key: String,
    label: String,
    kind: InlineAlertKind,
    body: Option<String>,
    action: Option<Node>,
    urgent: Option<bool>,
}
impl InlineAlert {
    pub fn new(key: impl Into<String>, label: impl Into<String>, kind: InlineAlertKind) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            kind,
            body: None,
            action: None,
            urgent: None,
        }
    }
    pub fn body(mut self, text: impl Into<String>) -> Self {
        self.body = Some(text.into());
        self
    }
    pub fn action(mut self, node: Node) -> Self {
        self.action = Some(node);
        self
    }
    pub fn urgent(mut self, on: bool) -> Self {
        self.urgent = Some(on);
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let (symbol, ink, state) = match self.kind {
            InlineAlertKind::Info => ("i", q.accent_text, "Informação"),
            InlineAlertKind::Success => ("✓", q.green_text, "Sucesso"),
            InlineAlertKind::Warning => ("!", q.orange, "Atenção"),
            InlineAlertKind::Error => ("×", q.red_text, "Erro"),
        };
        let urgent = self.urgent.unwrap_or(self.kind == InlineAlertKind::Error);
        let mut words = r::col().grow(1.).shrink().gap(tok::SPACE.xs).child(
            r::text(self.label.clone())
                .font(text_style(tok::TYPE.callout_strong))
                .color(colour(q.text))
                .wrap(),
        );
        if let Some(body) = self.body {
            words = words.child(r::text(body).color(colour(q.text2)).wrap());
        }
        if let Some(action) = self.action {
            words = words.child(action.el);
        }
        Node::from_el(
            r::row()
                .key(self.key)
                .role(if urgent { "alert" } else { "status" })
                .label(self.label)
                .a11y_value(state)
                .live_region(if urgent {
                    r::LiveRegion::Assertive
                } else {
                    r::LiveRegion::Polite
                })
                .w_full()
                .gap(tok::SPACE.s)
                .padding(tok::SPACE.m)
                .radius(tok::RADIUS.sheet)
                .fill(colour(q.side))
                .border_sides([0., 0., 0., 3.], colour(ink))
                .child(
                    r::text(symbol)
                        .font(text_style(tok::TYPE.headline))
                        .color(colour(ink))
                        .a11y_hidden(),
                )
                .child(words),
        )
    }
}
