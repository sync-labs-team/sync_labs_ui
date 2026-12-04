use crate::{Ctx, Node, Tx};
use rune as r;
pub fn el(n: Node) -> r::El {
    n.el
}
pub fn ctx<S>(cx: &r::Cx<S>) -> Ctx {
    Ctx {
        system_dark: cx.system_dark(),
        reduced_motion: cx.is_reduced_motion(),
        reduced_transparency: cx.system_reduced_transparency(),
    }
}
pub fn tx(tx: &mut r::Tx) -> Tx<'_> {
    Tx::new(tx)
}
