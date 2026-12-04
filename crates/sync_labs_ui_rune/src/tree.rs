use crate::{Node, Theme, TreeBranch, Tx, tree_group};
use rune as r;
use std::{collections::HashMap, rc::Rc};
pub use sync_labs_ui_core::tree::TreeNode;
use sync_labs_ui_core::tree::{visible_rows, visible_selection};

type Pick = Rc<dyn Fn(TreeBranch, String) -> TreeBranch>;
type Toggle = Rc<dyn Fn(TreeBranch, String) -> TreeBranch>;
struct Relation {
    key: String,
    id: String,
    parent: Option<String>,
    first_child: Option<String>,
}
fn key(prefix: &str, id: &str) -> String {
    format!("{prefix}-row-{}-{id}", id.len())
}
type Wire<E> = Box<dyn FnOnce(E, Vec<Relation>) -> E>;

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
        for row in &visible {
            if let Some(parent) = row.parent {
                first_children.entry(parent).or_insert(row.node.id.as_str());
            }
        }
        let mut rows = Vec::new();
        let mut relations = Vec::new();
        for item in &visible {
            let id = &item.node.id;
            let row_key = key(&self.key, id);
            let open = self.expanded.contains(id);
            let mut row = TreeBranch::new(row_key.clone(), item.node.label.clone())
                .depth(item.depth)
                .expanded(item.branch.then_some(open))
                .selected(selected == Some(id.as_str()));
            if let Some(f) = &self.pick {
                row = f(row, id.clone());
            }
            if item.branch
                && let Some(f) = &self.toggle
            {
                row = f(row, id.clone());
            }
            rows.push(row.build(t));
            relations.push(Relation {
                key: row_key,
                id: id.clone(),
                parent: item.parent.map(str::to_owned),
                first_child: first_children.get(id.as_str()).map(|v| (*v).to_owned()),
            });
        }
        let mut root = tree_group(self.key, self.label, rows);
        if let Some(wire) = self.wire {
            root = Node::from_el(wire(root.el, relations));
        }
        root
    }
}
