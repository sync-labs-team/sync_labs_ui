//! Generic tree identity and visibility.
use std::collections::HashSet;

/// A host-owned item; IDs are unique across the entire tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeNode {
    /// Stable key.
    pub id: String,
    /// Accessible display label.
    pub label: String,
    /// Child nodes in display order.
    pub children: Vec<TreeNode>,
}
impl TreeNode {
    /// Create a leaf.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            children: Vec::new(),
        }
    }
    /// Replace children with host data.
    pub fn children(mut self, children: Vec<TreeNode>) -> Self {
        self.children = children;
        self
    }
}

/// A flat visible row and its ancestry for focus navigation.
#[derive(Clone, Copy, Debug)]
pub struct TreeRow<'a> {
    /// Source item.
    pub node: &'a TreeNode,
    /// Depth, starting at zero (bounded to 64).
    pub depth: u16,
    /// Parent ID; none for roots.
    pub parent: Option<&'a str>,
    /// Whether any valid child exists.
    pub branch: bool,
}
fn all_rows<'a>(nodes: &'a [TreeNode], expanded: &[String]) -> Vec<(TreeRow<'a>, bool)> {
    let open: HashSet<&str> = expanded.iter().map(String::as_str).collect();
    let mut seen = HashSet::new();
    let mut stack: Vec<_> = nodes.iter().rev().map(|n| (n, 0u16, None, true)).collect();
    let mut rows: Vec<(TreeRow<'a>, bool)> = Vec::new();
    while let Some((node, depth, parent, visible)) = stack.pop() {
        if node.id.is_empty() || !seen.insert(node.id.as_str()) {
            continue;
        }
        rows.push((
            TreeRow {
                node,
                depth,
                parent,
                branch: false,
            },
            visible,
        ));
        if depth < 64 {
            let child_visible = visible && open.contains(node.id.as_str());
            stack.extend(
                node.children
                    .iter()
                    .rev()
                    .map(|n| (n, depth + 1, Some(node.id.as_str()), child_visible)),
            );
        }
        // Branch availability is finalized below, after duplicates have been discarded.
    }
    let parents: HashSet<_> = rows.iter().filter_map(|(r, _)| r.parent).collect();
    for (r, _) in &mut rows {
        r.branch = parents.contains(r.node.id.as_str());
    }
    rows
}

/// Visible rows, in preorder; invalid/duplicate IDs and descendants past depth 64 are omitted.
pub fn visible_rows<'a>(nodes: &'a [TreeNode], expanded: &[String]) -> Vec<TreeRow<'a>> {
    all_rows(nodes, expanded)
        .into_iter()
        .filter_map(|(row, visible)| visible.then_some(row))
        .collect()
}
/// Resolve a stale/hidden selection to a visible ancestor or the first visible node. Does not
/// mutate the host selection; a collapsed descendant can be selected again when reopened.
pub fn visible_selection<'a>(
    nodes: &'a [TreeNode],
    expanded: &[String],
    selected: &str,
) -> Option<&'a str> {
    let rows = all_rows(nodes, expanded);
    let mut current = rows.iter().find(|(row, _)| row.node.id == selected);
    while let Some((row, visible)) = current {
        if *visible {
            return Some(row.node.id.as_str());
        }
        current = row
            .parent
            .and_then(|parent| rows.iter().find(|(r, _)| r.node.id == parent));
    }
    rows.iter()
        .find_map(|(row, visible)| visible.then_some(row.node.id.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn visibility_duplicates_and_removed_selection() {
        let nodes = vec![
            TreeNode::new("a", "A")
                .children(vec![TreeNode::new("b", "B"), TreeNode::new("c", "C")]),
            TreeNode::new("a", "duplicate"),
            TreeNode::new("d", "D"),
        ];
        let visible = visible_rows(&nodes, &["a".to_owned()]);
        assert_eq!(
            visible
                .iter()
                .map(|x| x.node.id.as_str())
                .collect::<Vec<_>>(),
            ["a", "b", "c", "d"]
        );
        assert_eq!((visible[1].depth, visible[1].parent), (1, Some("a")));
        assert_eq!(visible_selection(&nodes, &[], "b"), Some("a"));
        assert_eq!(visible_selection(&nodes, &[], "removed"), Some("a"));
        assert_eq!(visible_selection(&nodes, &[], "d"), Some("d"));
        assert_eq!(visible_selection(&[], &[], "gone"), None);
    }
}
