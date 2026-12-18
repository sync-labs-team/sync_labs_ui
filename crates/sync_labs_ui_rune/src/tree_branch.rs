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
    focus_owner: Option<String>,
    load_status: Option<(String, bool)>,
    kind_badges: bool,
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
            focus_owner: None,
            load_status: None,
            kind_badges: false,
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
    pub(crate) fn kind_badges(mut self, on: bool) -> Self {
        self.kind_badges = on;
        self
    }
    pub(crate) fn load_status(mut self, text: String, failed: bool) -> Self {
        self.load_status = Some((text, failed));
        self
    }
    pub(crate) fn focus_owner(mut self, key: String) -> Self {
        self.focus_owner = Some(key);
        self
    }
    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        let owner = self.focus_owner.clone();
        self.pick = Some(act(move |s, tx| {
            f(s, tx);
            if let Some(key) = &owner {
                tx.focus_ring(key, false);
            }
        }));
        self
    }
    pub fn on_toggle<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        let key = self.focus_owner.clone().unwrap_or_else(|| self.key.clone());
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
        // In the virtual tree, the stable container owns the only focus ring.
        // Rune paints a nonfocusable child's explicit ring for its focusable
        // ancestor; retaining row rings would outline every mounted row.
        let row_focus = |row| {
            if self.focus_owner.is_none() {
                ring(row, t, 2.)
            } else {
                row
            }
        };
        if let Some(pick) = self.pick {
            row = pick.apply(row_focus(row));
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
                (row, toggle) = f(row_focus(row), toggle.focusable(false), open);
            }
            row = row.child(toggle);
        } else {
            row = row.child(
                r::row().size(28., 28.).center().a11y_hidden().child(
                    r::el()
                        .key(format!("{}-leaf-marker", self.key))
                        .size(4., 4.)
                        .radius(2.)
                        .fill(colour(q.text2))
                        .a11y_hidden(),
                ),
            );
        }
        let label = r::text(self.label)
            .font(text_style(tok::TYPE.body))
            .color(colour(if self.selected && t.dark() {
                q.accent_text
            } else {
                q.text
            }))
            .truncate()
            .a11y_hidden();
        if let Some((status, failed)) = self.load_status {
            // Selected light rows paint fill2, where red_text falls below
            // 4.5:1. The explicit "Falha:" caption carries the error meaning;
            // use the existing high-contrast text foreground there.
            let status_ink = if failed {
                if self.selected && !t.dark() {
                    q.text
                } else {
                    q.red_text
                }
            } else {
                q.text2
            };
            row = row
                .description(status.clone())
                .child(label.grow(1.).min_w(0.).shrink())
                .child(
                    r::text(status)
                        .font(text_style(tok::TYPE.caption))
                        .color(colour(status_ink))
                        .max_w(130.)
                        .min_w(0.)
                        .shrink()
                        .truncate()
                        .a11y_hidden(),
                );
        } else if self.kind_badges {
            let kind = if self.expanded.is_some() {
                "Grupo"
            } else {
                "Item"
            };
            row = row
                .description(kind)
                .child(label.grow(1.).min_w(0.).shrink())
                .child(
                    r::text(kind)
                        .key(format!("{}-kind", self.key))
                        .font(text_style(tok::TYPE.caption))
                        .color(colour(q.text2))
                        .min_w(0.)
                        .shrink()
                        .truncate()
                        .a11y_hidden(),
                );
        } else {
            row = row.child(label);
        }
        Node::from_el(row)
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
