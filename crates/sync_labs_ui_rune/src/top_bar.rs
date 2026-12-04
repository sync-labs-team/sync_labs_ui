//! Line 12 of the catalogue: TopBar (R4 option 1 "Barra de vidro"). Built from `r::row`: the
//! kit's `Toolbar` is 48 high with no sticky or blur (`docs/rune.md`).
use crate::theme::{colour, shadow, text_style};
use crate::{Node, Theme};
use rune as r;
use sync_labs_ui_tokens as tok;

/// A 54 opaque bar that sticks to the top of the scrolling content it is a direct child of.
pub struct TopBar {
    key: String,
    title: String,
    leading: Vec<Node>,
    trailing: Vec<Node>,
}
impl TopBar {
    /// `title` names the banner landmark (`<header>`) and shows small once the bar has held 40 pt of scroll.
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> TopBar {
        TopBar {
            key: key.into(),
            title: title.into(),
            leading: Vec::new(),
            trailing: Vec::new(),
        }
    }
    /// Compatibility setter: the bar is always opaque and never blurs.
    /// ```
    /// use sync_labs_ui_rune::{TopBar,Theme,Accent};
    /// let bar=TopBar::new("bar","Projetos").reduced_transparency(true)
    ///     .build(&Theme::new(true,Accent::Blue));
    /// let _=bar;
    /// ```
    pub fn reduced_transparency(self, _on: bool) -> Self {
        self
    }
    /// Repeatable; the group is spaced 4.
    pub fn leading(mut self, n: Node) -> Self {
        self.leading.push(n);
        self
    }
    /// Repeatable; the group is spaced 4.
    pub fn trailing(mut self, n: Node) -> Self {
        self.trailing.push(n);
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key;
        let group = |k: String, nodes: Vec<Node>| {
            r::row()
                .key(k)
                .gap(tok::SPACE.xs)
                .center_y()
                .children(nodes.into_iter().map(|n| n.el))
        };
        let card = if t.dark() {
            tok::SHADOW.card.dark
        } else {
            tok::SHADOW.card.light
        };
        let mut el = r::row()
            .key(key.clone())
            .role("banner")
            .label(self.title.clone())
            .w_full()
            .h(tok::SIZE.top_bar)
            .px(tok::SPACE.m)
            .gap(tok::SPACE.s)
            .center_y()
            .justify_between()
            .fill(colour(q.side))
            .sticky_top(0.);

        for layer in &card {
            el = el.stuck_shadow(shadow(q, layer));
        }
        let compact_layer = r::el()
            .key(format!("{key}-compact-layer"))
            .pin(Some(0.), Some(0.), Some(0.), Some(0.))
            .fill(colour(q.card))
            .backdrop_blur(0.)
            .stuck_reveal(40.)
            .a11y_hidden();
        // The HTML shows title and shadow at 40 pt with a 0.24 s fade; Rune follows the scroll:
        // the title from 0 at rest to 1 at 40 pt, the shadow over the first 8 pt.
        let title = r::text(self.title)
            .key(format!("{key}-title"))
            .font(text_style(tok::Text {
                line: tok::TYPE.body.line,
                ..tok::TYPE.ui_strong
            }))
            .color(colour(q.text))
            .truncate()
            .stuck_reveal(40.)
            .a11y_hidden();
        Node::from_el(
            el.child(compact_layer)
                .child(group(format!("{key}-leading"), self.leading))
                .child(title)
                .child(group(format!("{key}-trailing"), self.trailing)),
        )
    }
}
