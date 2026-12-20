//! Public controlled hierarchical menus backed by the pinned native menu toolkit.
use crate::{Node, Theme, Tx, theme::kit};
use rune_kit as rk;
use std::{collections::HashSet, rc::Rc};

/// A stable host-owned menu action or branch. IDs are unique across one menu tree.
#[derive(Clone, Debug)]
pub struct MenuTreeItem {
    id: String,
    label: String,
    disabled: bool,
    children: Option<Vec<MenuTreeItem>>,
}
impl MenuTreeItem {
    /// Construct a named action. The ID is reported unchanged to the host.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            disabled: false,
            children: None,
        }
    }
    /// Turn this item into a branch. Branches request expansion rather than a pick.
    pub fn submenu(mut self, children: Vec<Self>) -> Self {
        self.children = Some(children);
        self
    }
    /// Disabled actions and branches cannot be chosen or opened.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

type RootChange<S> = Rc<dyn Fn(&mut S, Option<&str>, &mut Tx<'_>)>;
type BranchChange<S> = Rc<dyn Fn(&mut S, &[String], bool)>;
type Pick<S> = Rc<dyn Fn(&mut S, &str, &mut Tx<'_>)>;

/// A native horizontal menubar with cascading hierarchical menus.
/// The host owns the open path, root/branch changes and the selected action.
/// Blank IDs/labels and duplicate IDs are ignored, preserving the first occurrence.
/// Root items must be branches. Engine keys encode IDs to preserve identity across reordering.
///
/// ```
/// use sync_labs_ui_rune::{Menubar, MenuTreeItem, Theme, Accent};
/// let mut layers = vec![];
/// let _ = Menubar::<()>::new("bar", "Application", vec![
///     MenuTreeItem::new("file", "File").submenu(vec![MenuTreeItem::new("save", "Save")]),
/// ]).build(&Theme::new(false, Accent::Blue), &mut layers);
/// ```
pub struct Menubar<S: 'static = ()> {
    key: String,
    label: String,
    roots: Vec<MenuTreeItem>,
    path: Vec<String>,
    root_change: Option<RootChange<S>>,
    branch_change: Option<BranchChange<S>>,
    pick: Option<Pick<S>>,
}
impl<S: 'static> Menubar<S> {
    /// Construct the tree. Only root branches appear in the menubar.
    pub fn new(key: impl Into<String>, label: impl Into<String>, roots: Vec<MenuTreeItem>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            roots,
            path: vec![],
            root_change: None,
            branch_change: None,
            pick: None,
        }
    }
    /// Display a host path of root ID followed by opened branch IDs. The empty path closes all.
    pub fn open_path(mut self, path: &[String]) -> Self {
        self.path = path.to_vec();
        self
    }
    /// Request a root change. The host should replace the path with that root or clear it.
    pub fn on_root_change(
        mut self,
        f: impl Fn(&mut S, Option<&str>, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.root_change = Some(Rc::new(f));
        self
    }
    /// Request branch expansion or collapse. The slice includes the root and every ancestor.
    /// On expansion, set the path to this slice; on collapse, truncate only if it is a prefix.
    pub fn on_submenu_change(mut self, f: impl Fn(&mut S, &[String], bool) + 'static) -> Self {
        self.branch_change = Some(Rc::new(f));
        self
    }
    /// Request a leaf action by its ID. The host may close the path or keep the menu open.
    pub fn on_pick(mut self, f: impl Fn(&mut S, &str, &mut Tx<'_>) + 'static) -> Self {
        self.pick = Some(Rc::new(f));
        self
    }
    /// Build the menubar in place and append its native floating layers to the host root.
    pub fn build(self, theme: &Theme, layer: &mut Vec<Node>) -> Node {
        let mut bar = rk::Menubar::new(self.key.clone()).label(self.label.clone());
        let mut seen = HashSet::new();
        let mut root_ids = Vec::new();
        let mut open_key = None;
        for root in &self.roots {
            let Some(children) = &root.children else {
                continue;
            };
            if !valid(root, &mut seen) {
                continue;
            }
            let key = engine_key(&self.key, "root", &root.id);
            let path = vec![root.id.clone()];
            let entries = self.entries(children, &path, &mut seen);
            let disabled = root.disabled || entries.is_empty() || self.root_change.is_none();
            if !disabled && self.path.first() == Some(&root.id) {
                open_key = Some(key.clone());
            }
            let mut menu = rk::Menu::new(key.clone()).label(root.label.clone());
            for entry in entries {
                menu = menu.item(entry);
            }
            bar = bar.menu(rk::MenubarMenu::new(root.label.clone(), menu).disabled(disabled));
            root_ids.push((key, root.id.clone()));
        }
        bar = bar.open(open_key.as_deref());
        if let Some(change) = self.root_change {
            bar = bar.on_open_change_tx(move |s: &mut S, root, tx| {
                let id = root.and_then(|key| {
                    root_ids
                        .iter()
                        .find(|(engine, _)| engine == key)
                        .map(|(_, id)| id.as_str())
                });
                change(s, id, &mut Tx::new(tx));
            });
        }
        let mut overlays = Vec::new();
        let node = bar.build(kit(theme), &mut overlays);
        layer.extend(overlays.into_iter().map(Node::from_el));
        Node::from_el(node)
    }

    fn entries(
        &self,
        items: &[MenuTreeItem],
        parent: &[String],
        seen: &mut HashSet<String>,
    ) -> Vec<rk::MenuItem> {
        let mut entries = Vec::new();
        for item in items {
            if !valid(item, seen) {
                continue;
            }
            let mut row =
                rk::MenuItem::new(item.label.clone()).key(engine_key(&self.key, "item", &item.id));
            if let Some(children) = &item.children {
                let mut path = parent.to_vec();
                path.push(item.id.clone());
                let children = self.entries(children, &path, seen);
                let disabled = item.disabled || children.is_empty() || self.branch_change.is_none();
                row = row.disabled(disabled).submenu(
                    children.into_iter().map(rk::MenuEntry::item).collect(),
                    !disabled && self.path.starts_with(&path),
                );
                if let Some(change) = &self.branch_change {
                    let change = change.clone();
                    row = row.on_submenu(move |s: &mut S, open| change(s, &path, open));
                }
            } else {
                row = row.disabled(item.disabled || self.pick.is_none());
                if let Some(pick) = &self.pick {
                    let pick = pick.clone();
                    let id = item.id.clone();
                    row = row.on_select_tx(move |s: &mut S, tx| pick(s, &id, &mut Tx::new(tx)));
                }
            }
            entries.push(row);
        }
        entries
    }
}

fn valid(item: &MenuTreeItem, seen: &mut HashSet<String>) -> bool {
    !item.id.trim().is_empty() && !item.label.trim().is_empty() && seen.insert(item.id.clone())
}
fn engine_key(prefix: &str, kind: &str, id: &str) -> String {
    use std::fmt::Write;
    let mut key = format!("{prefix}-{kind}-");
    for byte in id.bytes() {
        write!(key, "{byte:02x}").expect("write to String");
    }
    key
}
