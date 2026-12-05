use crate::button::{Act, act, ring};
use crate::theme::{colour, text_style};
use crate::{Node, Theme, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;

type Toggle<E> = Box<dyn FnOnce(E, E, bool) -> (E, E)>;

/// A single app-owned tree row. `None` expansion means a leaf; children are rendered by the app.
/// Arrow Right opens, Arrow Left closes, and Space/Return selects. The chevron toggles independently.
/// ```
/// use sync_labs_ui_rune::{Accent, Theme, TreeBranch};
/// let _ = TreeBranch::new("design", "Design").depth(1).expanded(Some(false)).build(&Theme::new(false, Accent::Blue));
/// ```
pub struct TreeBranch {
    key: String,
    label: String,
    depth: u16,
    expanded: Option<bool>,
    selected: bool,
    pick: Option<Act>,
    toggle: Option<Toggle<r::El>>,
}
impl TreeBranch {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            depth: 0,
            expanded: None,
            selected: false,
            pick: None,
            toggle: None,
        }
    }
    pub fn depth(mut self, depth: u16) -> Self {
        self.depth = depth;
        self
    }
    pub fn expanded(mut self, expanded: Option<bool>) -> Self {
        self.expanded = expanded;
        self
    }
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }
    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.pick = Some(act(f));
        self
    }
    pub fn on_toggle<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        let key = self.key.clone();
        self.toggle = Some(Box::new(move |row, button, open| {
            let g = f.clone();
            let row = row.on_key(move |s: &mut S, ev, tx| {
                let next = match ev.key {
                    r::Key::Left if open => false,
                    r::Key::Right if !open => true,
                    _ => return false,
                };
                g(s, next, &mut Tx::new(tx));
                true
            });
            (
                row,
                act(move |s: &mut S, tx| {
                    f(s, !open, tx);
                    tx.focus_ring(&key, false);
                })
                .apply(button),
            )
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let mut row = r::row()
            .key(self.key.clone())
            .role("treeitem")
            .level(u32::from(self.depth) + 1)
            .label(self.label.clone())
            .focus_selected(self.selected)
            .w_full()
            .center_y()
            .gap(tok::SPACE.s)
            .padding(tok::SPACE.s)
            .pl(tok::SPACE.s + 12. * f32::from(self.depth.min(8)))
            .radius(tok::RADIUS.row);
        if self.selected {
            row = row.fill(colour(q.fill2));
        }
        if let Some(pick) = self.pick {
            row = pick.apply(ring(row, t, 2.));
        }
        if let Some(open) = self.expanded {
            row = row.expanded(open);
            let mut toggle = r::row()
                .key(format!("{}-toggle", self.key))
                .a11y_hidden()
                .size(28., 28.)
                .center()
                .child(
                    r::text(if open { "⌄" } else { "›" })
                        .color(colour(q.text2))
                        .a11y_hidden(),
                );
            if let Some(f) = self.toggle {
                (row, toggle) = f(ring(row, t, 2.), toggle.focusable(false), open);
            }
            row = row.child(toggle);
        } else {
            row = row.child(r::el().size(28., 28.).a11y_hidden());
        }
        Node::from_el(
            row.child(
                r::text(self.label)
                    .font(text_style(tok::TYPE.body))
                    .color(colour(if self.selected && t.dark() {
                        q.accent_text
                    } else {
                        q.text
                    }))
                    .truncate()
                    .a11y_hidden(),
            ),
        )
    }
}

/// A labelled tree containing the currently visible branch rows in display order.
/// Up, Down, Home and End move focus and select; each group has one Tab stop.
/// ```
/// use sync_labs_ui_rune::{tree_group, TreeBranch, Theme, Accent};
/// let t = Theme::new(false, Accent::Blue);
/// let _ = tree_group("tree", "Projects", [TreeBranch::new("a", "Design").build(&t)]);
/// ```
pub fn tree_group(
    key: impl Into<String>,
    label: impl Into<String>,
    rows: impl IntoIterator<Item = Node>,
) -> Node {
    Node::from_el(
        r::col()
            .key(key.into())
            .role("tree")
            .label(label.into())
            .focus_group()
            .focus_follows()
            .w_full()
            .children(rows.into_iter().map(|n| n.el)),
    )
}
