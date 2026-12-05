use crate::navigation;
use crate::theme::colour;
use crate::{Node, Theme, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_core::pagination::{PageToken, page_window};
use sync_labs_ui_tokens as tok;

/// Bounded, one-based paging. No current page or callback is synthesized on empty input.
/// ```
/// use sync_labs_ui_rune::{Pagination,Theme,Accent};
/// let _=Pagination::new("pages","Pages",1,12).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Pagination {
    key: String,
    label: String,
    page: usize,
    total: usize,
    pick: Option<Rc<dyn Fn(r::El, usize) -> r::El>>,
}
impl Pagination {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        page: usize,
        total_pages: usize,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            page,
            total: total_pages,
            pick: None,
        }
    }
    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx<'_>) + 'static) -> Self {
        self.pick = Some(navigation::pick(f));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let (current, tokens) = page_window(self.page, self.total);
        let mut root = r::row()
            .key(self.key.clone())
            .role("navigation")
            .label(self.label)
            .w_full()
            .flex_wrap()
            .gap(tok::SPACE.xs)
            .padding(tok::SPACE.xs);
        if current.is_none() {
            return Node::from_el(
                root.child(
                    r::text("Sem p\u{e1}ginas")
                        .key(format!("{}-status", self.key))
                        .role("status")
                        .color(colour(q.text2)),
                ),
            );
        }
        let button =
            |id: &str, name: String, glyph: String, page: usize, disabled: bool, active: bool| {
                let mut el = r::row()
                    .key(format!("{}-{id}", self.key))
                    .role("button")
                    .label(name)
                    .min_w(32.)
                    .min_h(32.)
                    .padding(tok::SPACE.xs)
                    .radius(tok::RADIUS.pill)
                    .center();
                if active {
                    el = el.current(r::Current::Page).fill(colour(q.fill2));
                }
                // The light selected pill uses neutral ink: accent text is below 4.5:1 on fill2.
                navigation::wire(
                    el.child(navigation::label(glyph, t, active && t.dark(), disabled)),
                    t,
                    disabled,
                    self.pick.as_ref(),
                    page,
                )
            };
        let p = current.unwrap_or(0);
        root = root
            .child(button(
                "first",
                "Primeira página".into(),
                "«".into(),
                1,
                p <= 1,
                false,
            ))
            .child(button(
                "prev",
                "Anterior".into(),
                "‹".into(),
                p.saturating_sub(1),
                p <= 1,
                false,
            ));
        for token in tokens {
            match token {
                PageToken::Number(n) => {
                    root = root.child(button(
                        &format!("page-{n}"),
                        format!("Página {n}"),
                        n.to_string(),
                        n,
                        false,
                        n == p,
                    ));
                }
                PageToken::Gap => {
                    root = root.child(r::text("…").color(colour(q.text2)).a11y_hidden());
                }
            }
        }
        root = root
            .child(button(
                "next",
                "Próxima".into(),
                "›".into(),
                p.saturating_add(1),
                p == 0 || p >= self.total,
                false,
            ))
            .child(button(
                "last",
                "Última página".into(),
                "»".into(),
                self.total,
                p == 0 || p >= self.total,
                false,
            ));
        Node::from_el(root)
    }
}
