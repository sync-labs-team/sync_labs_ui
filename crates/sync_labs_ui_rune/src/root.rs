use crate::Node;
use rune_kit as rk;
pub fn root(base: Node, overlays: impl IntoIterator<Item = Node>) -> Node {
    Node::from_el(rk::root(base.el, overlays.into_iter().map(|n| n.el)))
}
