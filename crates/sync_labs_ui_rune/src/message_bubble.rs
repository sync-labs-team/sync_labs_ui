//! Host-owned message presentation; no conversation state, transport or implicit actions.
use crate::theme::{colour, text_style};
use crate::{Node, Theme};
use rune as r;
use sync_labs_ui_tokens as tok;

/// Delivery information supplied by the application. It never initiates a send or retry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MessageDelivery {
    Pending,
    Delivered,
    Failed(String),
}

impl MessageDelivery {
    fn label(&self) -> String {
        match self {
            Self::Pending => "Pendente".into(),
            Self::Delivered => "Entregue".into(),
            Self::Failed(reason) if reason.trim().is_empty() => "Falha".into(),
            Self::Failed(reason) => format!("Falha: {reason}"),
        }
    }
}

/// A named, read-only message group with arbitrary app-owned content and optional actions.
///
/// The author, time, status and content are supplied on every build. The app chooses the
/// enclosing layout and supplies any action nodes (including their labels and callbacks).
/// There is no hidden selection, clock, transport, retry, or conversation management.
///
/// ```
/// use sync_labs_ui_rune::{Accent, MessageBubble, MessageDelivery, Theme, text};
/// let preview = MessageBubble::new("local-msg", "Ana", text("Illustrative note").wrap())
///     .time("09:42")
///     .delivery(MessageDelivery::Pending)
///     .build(&Theme::new(false, Accent::Blue));
/// # let _ = preview;
/// ```
pub struct MessageBubble {
    key: String,
    author: String,
    content: Node,
    time: Option<String>,
    delivery: Option<MessageDelivery>,
    actions: Vec<Node>,
}

impl MessageBubble {
    pub fn new(key: impl Into<String>, author: impl Into<String>, content: Node) -> Self {
        let author = author.into();
        Self {
            key: key.into(),
            author: if author.trim().is_empty() {
                "Autor não informado".into()
            } else {
                author
            },
            content,
            time: None,
            delivery: None,
            actions: Vec::new(),
        }
    }

    /// Display a host-provided time label, without reading a clock or formatting a timestamp.
    pub fn time(mut self, label: impl Into<String>) -> Self {
        let label = label.into();
        self.time = (!label.trim().is_empty()).then_some(label);
        self
    }

    pub fn delivery(mut self, value: MessageDelivery) -> Self {
        self.delivery = Some(value);
        self
    }

    /// Append an explicit app-owned action. Provide a contextual accessible label and handle
    /// disabled/activation through the action itself; the message group is never clickable.
    pub fn action(mut self, action: Node) -> Self {
        self.actions.push(action);
        self
    }

    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let mut meta = r::row()
            .w_full()
            .min_w(0.)
            .gap(tok::SPACE.s)
            .flex_wrap()
            .child(
                r::text(self.author.clone())
                    .font(text_style(tok::TYPE.callout_strong))
                    .color(colour(q.text))
                    .wrap()
                    .a11y_hidden(),
            );
        let mut description = Vec::new();
        if let Some(time) = self.time {
            description.push(time.clone());
            meta = meta.child(
                r::text(time)
                    .font(text_style(tok::TYPE.caption))
                    .color(colour(q.text2))
                    .wrap()
                    .a11y_hidden(),
            );
        }
        if let Some(delivery) = self.delivery {
            let label = delivery.label();
            let ink = match delivery {
                MessageDelivery::Failed(_) => q.red_text,
                _ => q.text2,
            };
            description.push(label.clone());
            meta = meta.child(
                r::text(label)
                    .font(text_style(tok::TYPE.caption))
                    .color(colour(ink))
                    .wrap()
                    .a11y_hidden(),
            );
        }
        let mut root = r::col()
            .key(self.key)
            .role("group")
            .label(self.author)
            .w_full()
            .min_w(0.)
            .gap(tok::SPACE.s)
            .padding(tok::SPACE.m)
            .radius(tok::RADIUS.sheet)
            .fill(colour(q.card))
            .child(meta)
            .child(self.content.el.w_full().min_w(0.).shrink());
        if !description.is_empty() {
            root = root.description(description.join(" · "));
        }
        if !self.actions.is_empty() {
            root = root.child(
                r::col()
                    .w_full()
                    .min_w(0.)
                    .gap(tok::SPACE.xs)
                    .children(self.actions.into_iter().map(|a| a.el)),
            );
        }
        Node::from_el(root)
    }
}
