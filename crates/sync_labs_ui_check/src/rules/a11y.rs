//! Rules over the accessibility tree and its elements.

use super::{Group, RuleOutput, finding};
use crate::config::Limits;
use crate::report::{Finding, Verdict};
use crate::tree::{A11yNode, Tree};
use serde_json::json;
use std::collections::HashSet;

fn tree<'a>(group: &Group<'a>) -> Option<&'a Tree> {
    group.normal.tree.as_ref()
}

fn empty() -> RuleOutput {
    RuleOutput {
        findings: vec![],
        measured: 0,
    }
}

/// A `fail` for an a11y node, with the node fields copied in.
fn node_finding(group: &Group<'_>, rule: &str, verdict: Verdict, n: &A11yNode) -> Finding {
    let mut f = finding(group, rule, verdict, n.key.as_deref(), &n.path);
    f.role = n.role.clone();
    f.name = n.name.clone();
    f.rect = n.bounds;
    f
}

fn label(n: &A11yNode) -> &str {
    n.key.as_deref().unwrap_or(&n.path)
}

fn has(n: &A11yNode, action: &str) -> bool {
    n.actions.iter().any(|a| a == action)
}

fn has_field(n: &A11yNode, field: &str) -> bool {
    n.fields.iter().any(|f| f == field)
}

fn any_field(t: &Tree, field: &str) -> bool {
    t.a11y.iter().any(|n| has_field(n, field))
}

/// Focusable elements exist, yet no accessibility node carries `actions`: the field is gone, not
/// the controls (a scene with no control legitimately has no `actions`).
fn no_actions(t: &Tree) -> bool {
    !t.a11y.is_empty()
        && !any_field(t, "actions")
        && t.elements.iter().any(|e| e.focusable == Some(true))
}

/// `indeterminate`: the tree lacks a whole field (a Rune rename?), so the rule cannot tell a bad
/// control from a missing schema. Never a `fail` (D-1).
fn gap(group: &Group<'_>, rule: &str, what: &str) -> RuleOutput {
    let mut f = finding(group, rule, Verdict::Indeterminate, None, "accessibility");
    f.reason = Some(format!("no node of the tree has the `{what}` field"));
    f.measured = json!({ "missing": what });
    f.limit = format!("the `{what}` field is present in --tree");
    f.hint = format!("Check that this Rune revision still writes `{what}` in --tree.");
    RuleOutput {
        findings: vec![f],
        measured: 0,
    }
}

/// Two decimals, as an f64 that prints short (`20.1`, not `20.100000381469727`).
fn round2(x: f32) -> f64 {
    (f64::from(x) * 100.0).round() / 100.0
}

/// Index of an other target that stops `c` from having a free circle of diameter `l`, if any.
/// The circle must not touch another target rectangle, nor sit closer than `l` to the centre of
/// another undersized target (WCAG 2.5.8 spacing exception, as in sonda_alvo.py).
fn blocker(c: [f32; 2], others: &[(usize, [f32; 4])], l: f32) -> Option<usize> {
    others.iter().find_map(|&(i, [x, y, w, h])| {
        let dx = (x - c[0]).max(0.0).max(c[0] - (x + w));
        let dy = (y - c[1]).max(0.0).max(c[1] - (y + h));
        let touches = dx.hypot(dy) < l / 2.0;
        let (ox, oy) = (x + w / 2.0, y + h / 2.0);
        let close_small = (w < l || h < l) && (ox - c[0]).hypot(oy - c[1]) < l;
        (touches || close_small).then_some(i)
    })
}

pub(super) fn target_size(group: &Group<'_>, limits: &Limits) -> RuleOutput {
    let Some(t) = tree(group) else {
        return empty();
    };
    let l = limits.target_size;
    let unstable: HashSet<&str> = t
        .elements
        .iter()
        .filter(|e| e.is_unstable())
        .filter_map(|e| e.key.as_deref())
        .collect();
    let targets: Vec<(usize, &A11yNode)> = t
        .a11y
        .iter()
        .enumerate()
        .filter(|(_, n)| has(n, "click"))
        .collect();
    // A neighbour in motion has no reliable position: it does not block the free circle (D-15).
    let rects: Vec<(usize, [f32; 4])> = targets
        .iter()
        .filter(|(_, n)| !n.key.as_deref().is_some_and(|k| unstable.contains(k)))
        .filter_map(|&(i, n)| n.bounds.map(|b| (i, b)))
        .collect();
    if no_actions(t) {
        return gap(group, "target-size", "actions");
    }
    let mut out = empty();
    for &(i, n) in &targets {
        if n.key.as_deref().is_some_and(|k| unstable.contains(k)) {
            continue; // D-15
        }
        let Some([x, y, w, h]) = n.bounds else {
            let mut f = node_finding(group, "target-size", Verdict::Indeterminate, n);
            f.reason = Some("the node has no bounds".into());
            f.measured = json!({});
            f.limit = format!("{l}x{l}, or a free {l} circle");
            f.hint = format!(
                "Expose the bounds of {} in the accessibility tree.",
                label(n)
            );
            out.findings.push(f);
            continue;
        };
        out.measured += 1;
        if w >= l && h >= l {
            continue;
        }
        let others: Vec<_> = rects.iter().copied().filter(|&(j, _)| j != i).collect();
        if let Some(j) = blocker([x + w / 2.0, y + h / 2.0], &others, l) {
            let other = label(&t.a11y[j]);
            let mut f = node_finding(group, "target-size", Verdict::Fail, n);
            f.measured = json!({ "w": round2(w), "h": round2(h), "touches": other });
            f.limit = format!("{l}x{l}, or a free {l} circle");
            f.hint = format!(
                "Make the hit area of {} at least {l}x{l} or move {other} away.",
                label(n)
            );
            out.findings.push(f);
        }
    }
    out
}

pub(super) fn unnamed_control(group: &Group<'_>, _: &Limits) -> RuleOutput {
    let Some(t) = tree(group) else {
        return empty();
    };
    if no_actions(t) {
        return gap(group, "unnamed-control", "actions");
    }
    if !any_field(t, "name") && t.a11y.iter().any(|n| !n.actions.is_empty()) {
        return gap(group, "unnamed-control", "name");
    }
    let mut out = empty();
    for n in t
        .a11y
        .iter()
        .filter(|n| ["click", "focus", "set-value"].iter().any(|a| has(n, a)))
    {
        out.measured += 1;
        let named = n.name.as_deref().is_some_and(|s| !s.trim().is_empty());
        if !named && !has_field(n, "value") {
            let mut f = node_finding(group, "unnamed-control", Verdict::Fail, n);
            f.measured = json!({ "name": n.name });
            f.limit = "a non-empty name, or a value".into();
            f.hint = format!("Give {} an accessible name.", label(n));
            out.findings.push(f);
        }
    }
    out
}

pub(super) fn missing_state(group: &Group<'_>, _: &Limits) -> RuleOutput {
    let Some(t) = tree(group) else {
        return empty();
    };
    const STATEFUL: [&str; 5] = [
        "check-box",
        "radio-button",
        "switch",
        "menu-item-check-box",
        "menu-item-radio",
    ];
    if !any_field(t, "states")
        && t.a11y
            .iter()
            .any(|n| n.role.as_deref().is_some_and(|r| STATEFUL.contains(&r)))
    {
        return gap(group, "missing-state", "states");
    }
    let mut out = empty();
    for n in &t.a11y {
        let (ok, needs) = match n.role.as_deref() {
            Some(
                "check-box" | "radio-button" | "switch" | "menu-item-check-box" | "menu-item-radio",
            ) => (
                n.states
                    .iter()
                    .any(|s| ["checked", "unchecked", "mixed"].contains(&s.as_str())),
                "a state among checked, unchecked, mixed",
            ),
            // D #56/#59 expose unknown totals without a fabricated numeric range.
            // Only an explicit accessible description of indeterminacy satisfies this alternative.
            Some("progress-indicator") => (
                has_field(n, "range")
                    || n.description.as_deref() == Some("Progresso indeterminado"),
                "the range field or explicit indeterminate progress description",
            ),
            Some("text-input" | "multiline-text-input") => {
                (has_field(n, "value"), "the value field")
            }
            _ => continue, // P-18: outside the table nothing is judged
        };
        out.measured += 1;
        if !ok {
            let mut f = node_finding(group, "missing-state", Verdict::Fail, n);
            f.measured = json!({ "states": n.states });
            f.limit = needs.into();
            f.hint = format!("Expose {needs} on {}.", label(n));
            out.findings.push(f);
        }
    }
    out
}

pub(super) fn hidden_control(group: &Group<'_>, _: &Limits) -> RuleOutput {
    let Some(t) = tree(group) else {
        return empty();
    };
    let seen: HashSet<&str> = t.a11y.iter().filter_map(|n| n.key.as_deref()).collect();
    let focusable = |e: &crate::tree::Element| {
        e.key.is_some() && e.focusable == Some(true) && e.inert != Some(true)
    };
    // Without an accessibility tree no element can be called hidden: that is a missing schema.
    if t.a11y.is_empty() && t.elements.iter().any(focusable) {
        return gap(group, "hidden-control", "accessibility");
    }
    let mut out = empty();
    for e in &t.elements {
        let Some(key) = e.key.as_deref() else {
            continue;
        };
        if e.focusable != Some(true) || e.inert == Some(true) {
            continue;
        }
        out.measured += 1;
        if !seen.contains(key) {
            let mut f = finding(group, "hidden-control", Verdict::Fail, Some(key), &e.path);
            f.role = e.role.clone();
            f.rect = e.rect;
            f.measured = json!({ "in_a11y_tree": false });
            f.limit = "a focusable element appears in the accessibility tree".into();
            f.hint = format!("Expose {key} in the accessibility tree, or make it inert.");
            out.findings.push(f);
        }
    }
    out
}

// Only a positive, uniquely linked composite AX/element owner is evidence of the
// active-descendant pattern; no static snapshot proves keyboard reachability.
fn composite_owner<'a>(t: &'a Tree, row: &A11yNode) -> Option<&'a str> {
    fn descendant(child: &str, parent: &str) -> bool {
        child
            .strip_prefix(parent)
            .is_some_and(|tail| tail.starts_with('/'))
    }
    fn row_kind(role: Option<&str>) -> Option<&'static str> {
        match role {
            Some("tree-item" | "treeitem") => Some("tree"),
            Some("option" | "list-box-option") => Some("listbox"),
            _ => None,
        }
    }
    fn owner_kind(role: Option<&str>) -> Option<&'static str> {
        match role {
            Some("tree") => Some("tree"),
            Some("listbox" | "list-box") => Some("listbox"),
            _ => None,
        }
    }
    fn unique_ax<'a>(t: &'a Tree, key: &str) -> Option<&'a A11yNode> {
        let mut matches = t.a11y.iter().filter(|n| n.key.as_deref() == Some(key));
        let found = matches.next()?;
        matches.next().is_none().then_some(found)
    }
    fn element<'a>(t: &'a Tree, n: &A11yNode) -> Option<&'a crate::tree::Element> {
        let key = n.key.as_deref()?;
        unique_ax(t, key)?;
        let mut matches = t.elements.iter().filter(|e| e.key.as_deref() == Some(key));
        let found = matches.next()?;
        let rect = found.rect?;
        (matches.next().is_none()
            && Some(rect) == n.bounds
            && rect.iter().all(|v| v.is_finite())
            && rect[2] > 0.0
            && rect[3] > 0.0
            && found.inert == Some(false)
            && found.opacity.is_some_and(|v| v.is_finite() && v > 0.0)
            && found
                .layer_opacity
                .is_some_and(|v| v.is_finite() && v > 0.0))
        .then_some(found)
    }
    let kind = row_kind(row.role.as_deref())?;
    let owner = t
        .a11y
        .iter()
        .filter(|n| owner_kind(n.role.as_deref()).is_some() && descendant(&row.path, &n.path))
        .max_by_key(|n| n.path.len())?;
    if owner_kind(owner.role.as_deref()) != Some(kind) || !has(owner, "focus") {
        return None;
    }
    let owner_el = element(t, owner)?;
    if owner_kind(owner_el.role.as_deref()) != Some(kind) || owner_el.focusable != Some(true) {
        return None;
    }
    let active = unique_ax(t, owner.active_descendant.as_deref()?)?;
    for n in [row, active] {
        if row_kind(n.role.as_deref()) != Some(kind)
            || !descendant(&n.path, &owner.path)
            || !has(n, "click")
        {
            return None;
        }
        let el = element(t, n)?;
        if row_kind(el.role.as_deref()) != Some(kind) || !descendant(&el.path, &owner_el.path) {
            return None;
        }
        // A nested composite belongs to its own nearest focus owner.
        if t.a11y.iter().any(|nested| {
            owner_kind(nested.role.as_deref()).is_some()
                && descendant(&nested.path, &owner.path)
                && descendant(&n.path, &nested.path)
        }) {
            return None;
        }
    }
    owner.key.as_deref()
}

pub(super) fn unfocusable_control(group: &Group<'_>, _: &Limits) -> RuleOutput {
    let Some(t) = tree(group) else {
        return empty();
    };
    if no_actions(t) {
        return gap(group, "unfocusable-control", "actions");
    }
    let mut out = empty();
    // D-20: list-box options are reached by the arrow keys of their list, not by Tab.
    for n in t
        .a11y
        .iter()
        .filter(|n| has(n, "click") && n.role.as_deref() != Some("list-box-option"))
    {
        if has(n, "focus") {
            out.measured += 1;
        } else {
            let owner = composite_owner(t, n);
            if owner.is_none() {
                out.measured += 1;
            }
            let mut f = node_finding(
                group,
                "unfocusable-control",
                if owner.is_some() {
                    Verdict::Indeterminate
                } else {
                    Verdict::Fail
                },
                n,
            );
            f.measured = json!({ "actions": n.actions });
            f.limit = "a clickable control accepts focus".into();
            f.hint = format!("Make {} focusable by keyboard.", label(n));
            if let Some(owner) = owner {
                f.measured["composite_owner"] = json!(owner);
                f.reason = Some(
                    "valid active-descendant relation; keyboard reachability requires replay"
                        .into(),
                );
                f.hint =
                    format!("Verify navigation and activation through composite owner {owner}.");
            }
            out.findings.push(f);
        }
    }
    out
}

pub(super) fn duplicate_key(group: &Group<'_>, _: &Limits) -> RuleOutput {
    let Some(t) = tree(group) else {
        return empty();
    };
    let mut out = empty();
    for (i, w) in t.warnings.iter().enumerate() {
        let key = format!("warning-{}", i + 1);
        out.measured += 1;
        let mut f = finding(group, "duplicate-key", Verdict::Fail, Some(&key), &key);
        f.measured = json!({ "warning": w });
        f.limit = "no tree warnings".into();
        f.hint = format!("Fix the duplicate key reported by the tree: {w}");
        out.findings.push(f);
    }
    out
}
