//! Rules that compare the normal capture with an extra pass.

use super::{Group, RuleOutput, finding};
use crate::config::{FocusIndicator, Limits};
use crate::image::{CHANNEL_TOL, Image, crop_bounds};
use crate::report::{Pass, Verdict};
use crate::tree::Element;
use serde_json::json;

/// C6: every element with a backdrop blur is painted opaque when transparency is reduced.
pub fn glass_opaque(group: &Group<'_>, _: &Limits) -> RuleOutput {
    let (Some(normal), Some(c6)) = (
        group.normal.tree.as_ref(),
        group.reduced_transparency.and_then(|c| c.tree.as_ref()),
    ) else {
        return RuleOutput {
            findings: vec![],
            measured: 0,
        };
    };
    let mut out = RuleOutput {
        findings: vec![],
        measured: 0,
    };
    for e in normal
        .elements
        .iter()
        .filter(|e| e.backdrop_blur.is_some_and(|b| b > 0.0))
    {
        let name = e.key.as_deref().unwrap_or(&e.path);
        let mut f = finding(
            group,
            "glass-opaque",
            Verdict::Indeterminate,
            e.key.as_deref(),
            &e.path,
        );
        // the finding belongs to the C6 pass, not to the normal one it was matched from
        f.pass = Pass::ReducedTransparency;
        f.id = f.make_id(name);
        f.rect = e.rect;
        f.role = e.role.clone();
        f.limit = "alpha 255".into();
        let twin = c6.elements.iter().find(|c| same(c, e));
        match twin.map(|t| t.fill) {
            None => f.reason = Some(format!("{name} is not in the reduced-transparency tree")),
            Some(None) => {
                f.reason = Some(format!(
                    "{name} has no `fill` in the reduced-transparency tree"
                ))
            }
            Some(Some(fill)) => {
                out.measured += 1;
                if fill.3 == 255 {
                    continue;
                }
                f.verdict = Verdict::Fail;
                // `capture` and `tree` cite the normal pass; the C6 artifacts are the ones that show the failure
                let c6_cap = group.reduced_transparency;
                f.measured = json!({
                    "alpha": fill.3,
                    "c6_capture": c6_cap.and_then(|c| c.png_path.clone()),
                    "c6_tree": c6_cap.and_then(|c| c.tree_path.clone()),
                });
                f.hint = format!(
                    "Paint the opaque colour of {name} when transparency is reduced (AGENTS.md, C6)."
                );
                out.findings.push(f);
                continue;
            }
        }
        out.findings.push(f);
    }
    out
}

fn same(a: &Element, b: &Element) -> bool {
    match (&a.key, &b.key) {
        (Some(x), Some(y)) => x == y,
        _ => a.path == b.path,
    }
}

const RING_BAND_PT: f32 = 4.0;
const RING_MIN_CHANGED: f32 = 0.01;

/// D-26: compare the focus band after a Tab with the normal pass of the same group.
pub(super) fn focus_visible(group: &Group<'_>, limits: &Limits) -> RuleOutput {
    focus_visible_with_bindings(group, limits, &[])
}

pub(crate) fn focus_visible_with_bindings(
    group: &Group<'_>,
    _: &Limits,
    bindings: &[FocusIndicator],
) -> RuleOutput {
    let mut out = RuleOutput {
        findings: vec![],
        measured: 0,
    };
    let Some(tab) = group.tab else { return out };
    let Some(tree) = tab.tree.as_ref() else {
        return out;
    };
    let focused: Vec<_> = tree
        .elements
        .iter()
        .filter(|e| e.focused == Some(true) && e.focus_visible == Some(true))
        .collect();
    let focused_one = if focused.len() == 1 {
        Some(focused[0])
    } else {
        None
    };
    let key = focused_one.and_then(|e| e.key.as_deref());
    let path = focused_one.map_or("tab", |e| e.path.as_str());
    let mut f = finding(group, "focus-visible", Verdict::Indeterminate, key, path);
    f.pass = Pass::Tab;
    f.capture = tab.png_path.clone();
    f.tree = tab.tree_path.clone();
    f.id = f.make_id(key.unwrap_or(path));
    f.rect = focused_one.and_then(|e| e.rect);
    f.role = focused_one.and_then(|e| e.role.clone());
    f.limit = "one visible focus; >=1% changed in the 4pt focus band".into();
    let reason = if !tree.elements.iter().any(|e| e.focusable == Some(true)) {
        Some(
            if tree.elements.iter().all(|e| e.focusable == Some(false)) {
                "no focusable element"
            } else {
                "focusability fields missing"
            },
        )
    } else if tree.elements.iter().any(|e| {
        (e.focusable == Some(true) || e.focused == Some(true))
            && (e.focused.is_none() || e.focus_visible.is_none())
    }) {
        Some("focus state fields missing")
    } else if let Some(e) = focused_one {
        let measured_rect = match indicator_rect(group, e, bindings) {
            Ok(rect) => rect,
            Err(reason) => {
                f.reason = Some(reason.into());
                out.findings.push(f);
                return out;
            }
        };
        f.rect = measured_rect;
        let scale = group.normal.tree.as_ref().and_then(|t| t.scale);
        let changed = match (
            measured_rect,
            scale,
            tree.scale,
            group.normal.image.as_ref(),
            tab.image.as_ref(),
        ) {
            (Some(rect), Some(scale), Some(tab_scale), Some(normal), Some(after))
                if scale == tab_scale && !e.is_unstable() =>
            {
                ring_changed(normal, after, rect, scale)
            }
            _ => None,
        };
        if let Some(changed) = changed {
            // An identical capture of the same already-focused control has no
            // visual before/after baseline. It cannot prove a missing ring.
            if changed == 0.0 && identical_prefocused_baseline(group, e) {
                f.reason = Some("same control already focused in identical baseline; no unfocused visual comparison".into());
                out.findings.push(f);
                return out;
            }
            out.measured += 1;
            if changed >= RING_MIN_CHANGED {
                return out;
            }
            f.verdict = Verdict::Fail;
            f.measured = json!({"changed_share": changed, "focused_visible":1});
            f.hint = "Draw a visible keyboard focus indicator around the focused element.".into();
            None
        } else {
            Some("focus band cannot be compared (missing or incompatible image, rect or scale)")
        }
    } else {
        out.measured += 1;
        f.verdict = Verdict::Fail;
        f.measured = json!({"focused_visible": focused.len()});
        f.hint = "Keep exactly one visible keyboard focus after Tab.".into();
        None
    };
    f.reason = reason.map(String::from);
    out.findings.push(f);
    out
}

// A declared relation changes the measurement rectangle, not the threshold.
// Verify the owner and focused control independently in both actual trees.
fn indicator_rect(
    group: &Group<'_>,
    focused: &Element,
    bindings: &[FocusIndicator],
) -> Result<Option<[f32; 4]>, &'static str> {
    let mut candidates = bindings.iter().filter(|b| {
        b.scene == group.normal.context.scene && focused.key.as_deref() == Some(&b.focused_key)
    });
    let Some(binding) = candidates.next() else {
        return Ok(focused.rect);
    };
    let invalid = "declared focus indicator owner is missing, ambiguous, unstable or unrelated";
    if candidates.next().is_some() {
        return Err(invalid);
    }
    let normal = group.normal.tree.as_ref().ok_or(invalid)?;
    let tab = group.tab.and_then(|c| c.tree.as_ref()).ok_or(invalid)?;
    let n_focus = unique_key(normal, &binding.focused_key).ok_or(invalid)?;
    let t_focus = unique_key(tab, &binding.focused_key).ok_or(invalid)?;
    let n_owner = unique_key(normal, &binding.owner_key).ok_or(invalid)?;
    let t_owner = unique_key(tab, &binding.owner_key).ok_or(invalid)?;
    let stable = |a: &Element, b: &Element| {
        a.path == b.path
            && a.role == b.role
            && a.rect.is_some()
            && a.rect == b.rect
            && !a.is_unstable()
            && !b.is_unstable()
    };
    if !stable(n_focus, t_focus)
        || !stable(n_owner, t_owner)
        || t_owner.focusable != Some(false)
        || n_owner.focusable != Some(false)
        || t_owner.role.as_deref() != Some("group")
        || n_owner.role.as_deref() != Some("group")
        || t_focus.focusable != Some(true)
        || n_focus.focusable != Some(true)
    {
        return Err(invalid);
    }
    if n_focus.focused != Some(false) {
        return Err("declared focus indicator has no unfocused visual baseline");
    }
    let focus_rect = t_focus.rect.ok_or(invalid)?;
    let owner_rect = t_owner.rect.ok_or(invalid)?;
    let parent_of = |a: &str, b: &str| b.rsplit_once('/').is_some_and(|(p, _)| p == a);
    let relation = match t_focus.role.as_deref() {
        Some("textbox" | "combobox") => {
            parent_of(&t_owner.path, &t_focus.path) && encloses(owner_rect, focus_rect)
        }
        Some("slider") => {
            parent_of(&t_focus.path, &t_owner.path) && encloses(focus_rect, owner_rect)
        }
        _ => false,
    };
    if !relation {
        return Err(invalid);
    }
    Ok(Some(owner_rect))
}
fn unique_key<'a>(tree: &'a crate::tree::Tree, key: &str) -> Option<&'a Element> {
    let mut matches = tree
        .elements
        .iter()
        .filter(|e| e.key.as_deref() == Some(key));
    let first = matches.next()?;
    matches.next().is_none().then_some(first)
}
fn encloses(outer: [f32; 4], inner: [f32; 4]) -> bool {
    let valid = |r: [f32; 4]| r.iter().all(|v| v.is_finite()) && r[2] > 0. && r[3] > 0.;
    valid(outer)
        && valid(inner)
        && inner[0] >= outer[0]
        && inner[1] >= outer[1]
        && inner[0] + inner[2] <= outer[0] + outer[2]
        && inner[1] + inner[3] <= outer[1] + outer[3]
}
fn identical_prefocused_baseline(group: &Group<'_>, focused: &Element) -> bool {
    let Some(key) = focused.key.as_ref() else {
        return false;
    };
    let (Some(normal_tree), Some(before), Some(after)) = (
        group.normal.tree.as_ref(),
        group.normal.image.as_ref(),
        group.tab.and_then(|c| c.image.as_ref()),
    ) else {
        return false;
    };
    if before.rgba != after.rgba || (before.width, before.height) != (after.width, after.height) {
        return false;
    }
    let mut matches = normal_tree
        .elements
        .iter()
        .filter(|e| e.key.as_ref() == Some(key));
    let Some(normal) = matches.next() else {
        return false;
    };
    matches.next().is_none()
        && normal.path == focused.path
        && normal.rect == focused.rect
        && normal.focusable == Some(true)
        && normal.focused == Some(true)
        && !normal.is_unstable()
}

/// Compare a clipped band straddling the rectangle edges, not content far inside the control.
fn ring_changed(normal: &Image, tab: &Image, rect: [f32; 4], scale: f32) -> Option<f32> {
    let [x, y, w, h] = rect;
    if scale <= 0.0
        || !scale.is_finite()
        || !rect.iter().all(|v| v.is_finite())
        || w <= 0.0
        || h <= 0.0
        || (normal.width, normal.height) != (tab.width, tab.height)
    {
        return None;
    }
    let [a, b, cols, rows] = crop_bounds(normal, rect, scale, RING_BAND_PT, u32::MAX)?;
    let mut total = 0usize;
    let mut changed = 0usize;
    for py in b..b + rows {
        for px in a..a + cols {
            let (lx, ly) = ((px as f32 + 0.5) / scale, (py as f32 + 0.5) / scale);
            if lx > x + RING_BAND_PT
                && lx < x + w - RING_BAND_PT
                && ly > y + RING_BAND_PT
                && ly < y + h - RING_BAND_PT
            {
                continue;
            }
            let i = ((py as usize)
                .checked_mul(normal.width as usize)?
                .checked_add(px as usize)?)
            .checked_mul(4)?;
            let end = i.checked_add(4)?;
            let before = normal.rgba.get(i..end)?;
            let after = tab.rgba.get(i..end)?;
            total += 1;
            if before[..3]
                .iter()
                .zip(&after[..3])
                .any(|(a, b)| a.abs_diff(*b) > CHANNEL_TOL)
            {
                changed += 1;
            }
        }
    }
    (total > 0).then(|| changed as f32 / total as f32)
}
