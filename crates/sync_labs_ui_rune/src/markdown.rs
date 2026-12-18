//! Passive Markdown for UI descriptions and comments. The pinned kit renders text, never HTML.
use crate::theme::{colour, kit};
use crate::{Node, Theme};
use rune_kit as rk;

/// Read-only Markdown (headings, bold, lists, code and link text). No task mutations, navigation,
/// external image loader or link menu is installed. Long words and code wrap in the available width.
/// ```
/// use sync_labs_ui_rune::{Accent, Markdown, Theme};
/// let _ = Markdown::new("notes", "# Notes\n\n**Draft**").build(&Theme::new(false, Accent::Blue));
/// ```
pub struct Markdown {
    key: String,
    source: String,
}
impl Markdown {
    pub fn new(key: impl Into<String>, source: &str) -> Markdown {
        Markdown {
            key: key.into(),
            source: source.to_owned(),
        }
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let style = rk::markdown::MarkdownStyle::from_kit(kit(t)).quote(
            colour(q.accent_text),
            3.,
            12.,
            colour(q.text2),
        );
        Node::from_el(
            rk::markdown::Markdown::new(self.source)
                .style(style)
                .autolink(false)
                .link_menu(false)
                .tasks_read_only()
                .wrap_anywhere(true)
                .wrap_code(true)
                .build(kit(t))
                .key(self.key)
                .role("group")
                .label("Markdown"),
        )
    }
}
