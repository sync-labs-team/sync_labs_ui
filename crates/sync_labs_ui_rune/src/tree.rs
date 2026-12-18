use crate::{Node, Theme, TreeBranch, Tx, tree_group};
use rune as r;
use std::{any::Any, borrow::Cow, collections::HashMap, rc::Rc};
pub use sync_labs_ui_core::tree::TreeNode;
use sync_labs_ui_core::tree::{visible_rows, visible_selection};

type Pick = Rc<dyn Fn(TreeBranch, String) -> TreeBranch>;
type Toggle = Rc<dyn Fn(TreeBranch, String) -> TreeBranch>;
struct Relation {
    key: String,
    id: String,
    parent: Option<String>,
    first_child: Option<String>,
    expanded: Option<bool>,
}
fn key(prefix: &str, id: &str) -> String {
    format!("{prefix}-row-{}-{id}", id.len())
}
type Wire<E> = Box<dyn FnOnce(E, Vec<Relation>) -> E>;
type KeyPick = Rc<dyn Fn(&mut dyn Any, String, &mut Tx<'_>) -> bool>;
type KeyToggle = Rc<dyn Fn(&mut dyn Any, String, bool, &mut Tx<'_>) -> bool>;

/// Host-provided state of a known branch whose children have not arrived.
/// The tree never fetches data, starts a timer, or requests a load on render.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeLoadState {
    /// Children have not been loaded.
    Unloaded,
    /// The host is obtaining the children.
    Loading,
    /// The last host request failed; the host provides the reason.
    Failed(String),
}
impl TreeLoadState {
    fn status(&self) -> (String, bool) {
        match self {
            Self::Unloaded => ("Não carregado".into(), false),
            Self::Loading => ("Carregando".into(), false),
            Self::Failed(reason) => (format!("Falha: {reason}"), true),
        }
    }
}

struct RowSpec {
    key: String,
    id: String,
    label: String,
    depth: u16,
    expanded: Option<bool>,
    selected: bool,
    position: usize,
    siblings: usize,
    load: Option<TreeLoadState>,
}
struct TreePaint {
    rows: Vec<RowSpec>,
    theme: Theme,
    pick: Option<Pick>,
    toggle: Option<Toggle>,
    focus_owner: Option<String>,
    kind_badges: bool,
}
impl TreePaint {
    fn row(&self, i: usize, virtualized: bool) -> r::El {
        let item = &self.rows[i];
        let mut row = TreeBranch::new(item.key.clone(), item.label.clone())
            .depth(item.depth)
            .expanded(item.expanded)
            .selected(item.selected)
            .kind_badges(self.kind_badges);
        if let Some(owner) = &self.focus_owner {
            row = row.focus_owner(owner.clone());
        }
        if let Some(load) = &item.load {
            let (status, failed) = load.status();
            row = row.load_status(status, failed);
        }
        if let Some(f) = &self.pick {
            row = f(row, item.id.clone());
        }
        if item.expanded.is_some()
            && let Some(f) = &self.toggle
        {
            row = f(row, item.id.clone());
        }
        let el = row.build(&self.theme).el;
        if virtualized {
            el.h(44.)
                .position_in_set(item.position, item.siblings)
                .focusable(false)
        } else {
            el
        }
    }
}
struct VirtualRows {
    height: f32,
    mount: fn(r::El, Rc<TreePaint>) -> r::El,
    wire: fn(r::El, VirtualKeyboard) -> r::El,
}

struct VirtualKeyboard {
    rows: Vec<Relation>,
    selected: Option<String>,
    viewport: String,
    pick: Option<KeyPick>,
    toggle: Option<KeyToggle>,
}

// Stable tree focus avoids relying on Rune's offscreen text-field pinning for
// ordinary treeitems. Host selection is the logical cursor across remounts.
fn wire_virtual<S: 'static>(el: r::El, nav: VirtualKeyboard) -> r::El {
    el.on_key(move |s: &mut S, ev, tx| {
        if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt || ev.mods.shift {
            return false;
        }
        let Some((index, row)) = nav
            .selected
            .as_ref()
            .and_then(|id| nav.rows.iter().enumerate().find(|(_, row)| &row.id == id))
            .or_else(|| nav.rows.first().map(|row| (0, row)))
        else {
            return false;
        };
        let reveal = |tx: &mut r::Tx, item: &Relation| {
            tx.scroll_into_view_in(nav.viewport.clone(), item.key.clone());
        };
        if let Some(toggle) = &nav.toggle {
            let expanded = match (ev.key.clone(), row.expanded) {
                (r::Key::Left, Some(true)) => Some(false),
                (r::Key::Right, Some(false)) => Some(true),
                _ => None,
            };
            if let Some(expanded) = expanded {
                if toggle(s, row.id.clone(), expanded, &mut Tx::new(tx)) {
                    reveal(tx, row);
                    return true;
                }
                return false;
            }
        }
        let Some(pick) = &nav.pick else {
            return false;
        };
        let by_id = |id: &str| nav.rows.iter().find(|row| row.id == id);
        let activate =
            matches!(ev.key, r::Key::Enter) || matches!(&ev.key, r::Key::Text(text) if text == " ");
        let target = match ev.key {
            r::Key::Left => row.parent.as_deref().and_then(by_id),
            r::Key::Right => row.first_child.as_deref().and_then(by_id),
            r::Key::Up => index.checked_sub(1).and_then(|i| nav.rows.get(i)),
            r::Key::Down => nav.rows.get(index + 1),
            r::Key::Home => nav.rows.first(),
            r::Key::End => nav.rows.last(),
            _ if activate => Some(row),
            _ => return false,
        };
        if let Some(target) = target {
            // Home/End at the current logical endpoint can still reveal it
            // after a manual scroll, without emitting another host pick.
            if (activate || nav.selected.as_ref() != Some(&target.id))
                && !pick(s, target.id.clone(), &mut Tx::new(tx))
            {
                return false;
            }
            reveal(tx, target);
            return true;
        }
        matches!(
            ev.key,
            r::Key::Up | r::Key::Down | r::Key::Home | r::Key::End
        )
    })
}
fn mount_rows<S: 'static>(stack: r::El, paint: Rc<TreePaint>) -> r::El {
    let keys = paint.clone();
    stack
        .growth(r::GrowthSpec::default())
        .virtual_rows::<S>(
            paint.rows.len(),
            44.,
            move |_, i| Cow::Owned(keys.rows[i].key.clone()),
            move |_, i| paint.row(i, true),
        )
        .virtual_overscan(0.75, 0.5)
}

/// Generic host-owned tree. Collapse retains the host ID; hidden/removed IDs resolve to a
/// visible ancestor/root for focus without generating a host callback on render.
/// ```
/// use sync_labs_ui_rune::{Tree,TreeNode,Theme,Accent};
/// let _=Tree::new("tree","Folders",&[TreeNode::new("root","Root")]).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Tree<'a> {
    key: String,
    label: String,
    nodes: &'a [TreeNode],
    expanded: Vec<String>,
    selected: Option<String>,
    pick: Option<Pick>,
    toggle: Option<Toggle>,
    wire: Option<Wire<r::El>>,
    key_pick: Option<KeyPick>,
    key_toggle: Option<KeyToggle>,
    virtual_rows: Option<VirtualRows>,
    lazy_branches: HashMap<String, TreeLoadState>,
    kind_badges: bool,
}
impl<'a> Tree<'a> {
    pub fn new(key: impl Into<String>, label: impl Into<String>, nodes: &'a [TreeNode]) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            nodes,
            expanded: Vec::new(),
            selected: None,
            pick: None,
            toggle: None,
            wire: None,
            key_pick: None,
            key_toggle: None,
            virtual_rows: None,
            lazy_branches: HashMap::new(),
            kind_badges: false,
        }
    }
    pub fn expanded(mut self, ids: &[String]) -> Self {
        self.expanded = ids.to_vec();
        self
    }
    pub fn selected(mut self, id: Option<&str>) -> Self {
        self.selected = id.map(str::to_owned);
        self
    }
    /// Show right-aligned node kind labels (`Grupo` and `Item`).
    /// A lazy branch's load status takes precedence over its kind label.
    pub fn kind_badges(mut self, on: bool) -> Self {
        self.kind_badges = on;
        self
    }
    /// Opt in to a bounded vertical viewport of 44pt rows. Only mounted rows and
    /// overscan exist in the semantic tree; level and sibling position describe
    /// the host's logical hierarchy. The stable tree owns focus while the host
    /// selection is the logical cursor (first row if none). Its active descendant
    /// resolves only to a mounted item. The host model is
    /// still traversed to prepare the visible preorder. Height is clamped to 44..1200pt
    /// (320pt for a non-finite value). With on_pick, arrows/Home/End reveal the logical
    /// destination and select it once; Return/Space activate the logical item.
    /// Tab enters the stable tree; manual scroll never changes host selection.
    /// An external offscreen selection is not auto-scrolled.
    /// Pass the same state type as the callbacks.
    ///
    /// ```
    /// use sync_labs_ui_rune::{Tree, TreeNode, Theme, Accent};
    /// let items = [TreeNode::new("a", "A")];
    /// let _ = Tree::new("items", "Items", &items).virtual_rows::<()>(220.)
    ///     .build(&Theme::new(false, Accent::Blue));
    /// ```
    pub fn virtual_rows<S: 'static>(mut self, viewport_height: f32) -> Self {
        self.virtual_rows = Some(VirtualRows {
            height: if viewport_height.is_finite() {
                viewport_height.clamp(44., 1200.)
            } else {
                320.
            },
            mount: mount_rows::<S>,
            wire: wire_virtual::<S>,
        });
        self
    }
    /// Mark an existing empty node as a branch with host-owned load status.
    /// Expanding it explicitly uses the existing on_toggle callback; no load is
    /// requested on render. Last registration for an ID wins. Valid loaded children
    /// take priority over stale load metadata. Omit the metadata once an empty branch
    /// is resolved, making it an ordinary leaf. Retrying is an explicit close/open;
    /// the host owns request deduplication, results and errors.
    ///
    /// ```
    /// use sync_labs_ui_rune::{Tree, TreeNode, TreeLoadState, Theme, Accent};
    /// let items = [TreeNode::new("a", "A")];
    /// let _ = Tree::new("items", "Items", &items)
    ///     .lazy_branch("a", TreeLoadState::Unloaded).build(&Theme::new(false, Accent::Blue));
    /// ```
    pub fn lazy_branch(mut self, id: impl Into<String>, state: TreeLoadState) -> Self {
        self.lazy_branches.insert(id.into(), state);
        self
    }
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        let g = f.clone();
        self.pick = Some(Rc::new(move |row, id| {
            let g = g.clone();
            row.on_pick(move |s, tx| g(s, id.clone(), tx))
        }));
        let virtual_pick = f.clone();
        self.key_pick = Some(Rc::new(move |s, id, tx| {
            let Some(s) = s.downcast_mut::<S>() else {
                return false;
            };
            virtual_pick(s, id, tx);
            true
        }));
        self.wire = Some(Box::new(move |el, rows| {
            el.on_key(move |s: &mut S, ev, tx| {
                let current = tx.focused().and_then(|k| rows.iter().find(|r| r.key == k));
                let Some(row) = current else {
                    return false;
                };
                let target = match ev.key {
                    r::Key::Left => row.parent.as_deref(),
                    r::Key::Right => row.first_child.as_deref(),
                    _ => None,
                };
                if let Some(target) = target
                    && let Some(row) = rows.iter().find(|r| r.id == target)
                {
                    tx.focus(row.key.clone(), true);
                    f(s, row.id.clone(), &mut Tx::new(tx));
                    return true;
                }
                false
            })
        }));
        self
    }
    pub fn on_toggle<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, bool, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        let virtual_toggle = f.clone();
        self.key_toggle = Some(Rc::new(move |s, id, expanded, tx| {
            let Some(s) = s.downcast_mut::<S>() else {
                return false;
            };
            virtual_toggle(s, id, expanded, tx);
            true
        }));
        self.toggle = Some(Rc::new(move |row, id| {
            let f = f.clone();
            row.on_toggle(move |s, on, tx| f(s, id.clone(), on, tx))
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let visible = visible_rows(self.nodes, &self.expanded);
        let selected = self
            .selected
            .as_deref()
            .and_then(|id| visible_selection(self.nodes, &self.expanded, id));
        let mut first_children = HashMap::new();
        let mut sibling_counts = HashMap::new();
        for row in &visible {
            *sibling_counts.entry(row.parent).or_insert(0usize) += 1;
            if let Some(parent) = row.parent {
                first_children.entry(parent).or_insert(row.node.id.as_str());
            }
        }
        let mut rows = Vec::new();
        let mut relations = Vec::new();
        let mut positions = HashMap::new();
        for item in &visible {
            let id = &item.node.id;
            let row_key = key(&self.key, id);
            let open = self.expanded.contains(id);
            let load = (!item.branch)
                .then(|| self.lazy_branches.get(id).cloned())
                .flatten();
            let position = positions.entry(item.parent).or_insert(0usize);
            *position += 1;
            rows.push(RowSpec {
                key: row_key.clone(),
                id: id.clone(),
                label: item.node.label.clone(),
                depth: item.depth,
                expanded: (item.branch || load.is_some()).then_some(open),
                selected: selected == Some(id.as_str()),
                position: *position,
                siblings: sibling_counts[&item.parent],
                load,
            });
            relations.push(Relation {
                key: row_key,
                id: id.clone(),
                parent: item.parent.map(str::to_owned),
                first_child: first_children.get(id.as_str()).map(|v| (*v).to_owned()),
                expanded: (item.branch || self.lazy_branches.contains_key(id)).then_some(open),
            });
        }
        let paint = Rc::new(TreePaint {
            rows,
            theme: *t,
            pick: self.pick,
            toggle: self.toggle,
            focus_owner: self.virtual_rows.as_ref().map(|_| self.key.clone()),
            kind_badges: self.kind_badges,
        });
        if let Some(virtual_rows) = self.virtual_rows {
            let name = format!("{}-viewport", self.key);
            let list =
                (virtual_rows.mount)(r::col().w_full().key(format!("{}-items", self.key)), paint);
            let viewport = r::col()
                .key(name.clone())
                .w_full()
                .h(virtual_rows.height)
                .scroll(r::ScrollSpec {
                    stick_bottom: false,
                })
                .child(list);
            let active = selected
                .map(|id| key(&self.key, id))
                .or_else(|| relations.first().map(|r| r.key.clone()));
            let mut root = crate::button::ring(
                r::col()
                    .key(self.key)
                    .role("tree")
                    .label(self.label)
                    .w_full()
                    .child(viewport),
                t,
                2.,
            );
            if let Some(active) = active {
                root = root.active_descendant(active);
            }
            Node::from_el((virtual_rows.wire)(
                root,
                VirtualKeyboard {
                    rows: relations,
                    selected: selected.map(str::to_owned),
                    viewport: name,
                    pick: self.key_pick,
                    toggle: self.key_toggle,
                },
            ))
        } else {
            let mut root = tree_group(
                self.key,
                self.label,
                (0..paint.rows.len()).map(|i| Node::from_el(paint.row(i, false))),
            );
            if let Some(wire) = self.wire {
                root = Node::from_el(wire(root.el, relations));
            }
            root
        }
    }
}
