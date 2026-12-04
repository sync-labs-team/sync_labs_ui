//! A compact, human-readable projection of the captured accessibility tree.

use crate::Tree;
use std::fmt::Write;

fn one_line(text: &str) -> String {
    text.replace(['\n', '\r'], " ")
}

pub fn outline(tree: &Tree) -> String {
    let mut out = String::new();
    for node in &tree.a11y {
        let depth = node.path.matches('/').count();
        let _ = write!(
            out,
            "{}{}",
            " ".repeat(depth),
            one_line(node.role.as_deref().unwrap_or("node"))
        );
        if let Some(name) = &node.name {
            let _ = write!(out, " {}", one_line(name));
        }
        if let Some(key) = &node.key {
            let _ = write!(out, " #{}", one_line(key));
        }
        if !node.states.is_empty() {
            let _ = write!(out, " [{}]", one_line(&node.states.join(",")));
        }
        out.push('\n');
    }
    out
}
