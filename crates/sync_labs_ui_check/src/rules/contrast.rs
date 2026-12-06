//! Rules that read the captured PNG.

use super::{Group, RuleOutput, finding};
use crate::color::{blend, contrast};
use crate::config::Limits;
use crate::image::{Background, background};
use crate::report::Verdict;
use crate::tree::{Element, Tree};
use serde_json::json;

fn hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

fn round2(v: f32) -> f64 {
    (f64::from(v) * 100.0).round() / 100.0
}

/// Text ink against the dominant colour behind it, sampled from the PNG.
/// `opacity` and `layerOpacity` of an element are already effective (S1): never recomposed.
pub(super) fn text_contrast(group: &Group<'_>, _limits: &Limits) -> RuleOutput {
    ink_contrast(group, "text-contrast", "4.5:1", 4.5, |e, t| {
        e.text.as_deref().is_some_and(|s| !s.trim().is_empty()) && !disabled_text(e, t)
    })
}

// The named disabled control owns its non-focusable anonymous *direct* text
// child. Do not infer ownership from names, path prefixes or uncertain AX keys.
fn disabled_text(e: &Element, t: &Tree) -> bool {
    if let Some(key) = &e.key {
        // Preserve the existing explicit-key rule.
        return t
            .a11y
            .iter()
            .any(|n| n.key.as_ref() == Some(key) && n.states.iter().any(|s| s == "disabled"));
    }
    if e.role.as_deref() != Some("text") || e.focusable != Some(false) {
        return false;
    }
    let Some((parent_path, leaf)) = e.path.rsplit_once('/') else {
        return false;
    };
    if !leaf
        .strip_prefix('#')
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    {
        return false;
    }
    let mut parents = t.elements.iter().filter(|p| p.path == parent_path);
    let Some(parent) = parents.next() else {
        return false;
    };
    if parents.next().is_some()
        || parent.role.as_deref() != Some("button")
        || parent.focusable != Some(false)
    {
        return false;
    }
    let Some(key) = parent.key.as_ref() else {
        return false;
    };
    if t.elements
        .iter()
        .filter(|p| p.key.as_ref() == Some(key))
        .count()
        != 1
    {
        return false;
    }
    let mut matches = t.a11y.iter().filter(|n| n.key.as_ref() == Some(key));
    let Some(owner) = matches.next() else {
        return false;
    };
    matches.next().is_none()
        && owner.role.as_deref() == Some("button")
        && owner.states.iter().any(|s| s == "disabled")
        && owner.actions.is_empty()
}
/// D-22: decorative icons are out of scope; named icons and glyphs presented by a clickable
/// control must have 3:1 contrast (WCAG 1.4.11).
pub(super) fn icon_contrast(group: &Group<'_>, _limits: &Limits) -> RuleOutput {
    ink_contrast(group, "icon-contrast", "3:1", 3.0, |e, t| {
        e.role.as_deref() == Some("icon")
            && (e.key.as_ref().is_some_and(|k| {
                t.a11y.iter().any(|n| {
                    n.key.as_ref() == Some(k)
                        && n.name.as_deref().is_some_and(|s| !s.trim().is_empty())
                })
            }) || t.elements.iter().any(|parent| {
                e.path
                    .strip_prefix(parent.path.as_str())
                    .is_some_and(|p| p.starts_with('/'))
                    && parent.key.as_ref().is_some_and(|k| {
                        t.a11y.iter().any(|n| {
                            n.key.as_ref() == Some(k) && n.actions.iter().any(|a| a == "click")
                        })
                    })
            }))
    })
}

fn ink_contrast(
    group: &Group<'_>,
    rule: &str,
    limit: &str,
    threshold: f32,
    eligible: impl Fn(&Element, &Tree) -> bool,
) -> RuleOutput {
    let mut out = RuleOutput {
        findings: vec![],
        measured: 0,
    };
    let c = group.normal;
    let Some(t) = c.tree.as_ref() else {
        return out;
    };
    // A tree that came from the app (it has a path) was captured with a PNG too: a missing or
    // undecodable one is indeterminate. A tree-only fixture has no path and no PNG to expect.
    let img = c.image.as_ref();
    if img.is_none() && c.tree_path.is_none() {
        return out;
    }
    let fills: Vec<[u8; 3]> = t
        .elements
        .iter()
        .filter_map(|e| e.fill)
        .filter(|f| f.3 == 255)
        .map(|f| [f.0, f.1, f.2])
        .collect();
    for e in t.elements.iter().filter(|e| !e.is_unstable()) {
        if e.color.is_some_and(|c| c.3 == 0) {
            continue; // fully transparent ink is not visible
        }
        if !eligible(e, t) || e.inert == Some(true) {
            continue;
        }
        let eff = e.opacity.zip(e.layer_opacity).map(|(a, b)| a * b);
        if eff.is_some_and(|v| v < 0.05) {
            continue;
        }
        let label = e.key.as_deref().unwrap_or(&e.path);
        let mut f = finding(
            group,
            rule,
            Verdict::Indeterminate,
            e.key.as_deref(),
            &e.path,
        );
        f.role = e.role.clone();
        f.rect = e.rect;
        f.limit = limit.into();
        let rect = if t.visibility_requested {
            e.visible_rect
        } else {
            e.rect
        };
        if t.visibility_requested {
            let Some(visible) = rect else {
                f.reason = Some("same-frame visibility not verified".into());
                out.findings.push(f);
                continue;
            };
            if visible[2] == 0.0 || visible[3] == 0.0 {
                continue;
            }
            f.rect = Some(visible);
        }
        let reason = match (rect, t.scale, eff, e.color, img) {
            (_, _, _, _, None) => Some("no capture image".to_string()),
            (_, _, _, None, _) => Some("colour missing".into()),
            (None, ..) => Some("rect missing".into()),
            (_, None, ..) => Some("scale missing".into()),
            (_, _, None, ..) => Some("opacity missing".into()),
            (Some(rect), Some(scale), Some(_), Some(ink), Some(img)) => {
                match background(img, rect, scale, &fills) {
                    None => Some("rect outside the capture".into()),
                    Some(Background::Mixed { share }) => Some(format!(
                        "background not flat (largest colour covers {}%)",
                        (share * 100.0).round()
                    )),
                    Some(Background::Flat { rgb, share }) => {
                        out.measured += 1;
                        let ink_rgb = blend(ink, eff.unwrap_or(1.0), rgb);
                        let ratio = contrast(ink_rgb, rgb);
                        if ratio < threshold {
                            f.verdict = Verdict::Fail;
                            f.measured = json!({"ratio": round2(ratio), "ink": hex(ink_rgb),
                                "background": hex(rgb), "share": round2(share)});
                            f.hint = format!(
                                "Raise the contrast of {label} against its background to {limit}."
                            );
                            out.findings.push(f);
                        }
                        continue;
                    }
                }
            }
        };
        f.reason = reason;
        out.findings.push(f);
    }
    out
}
