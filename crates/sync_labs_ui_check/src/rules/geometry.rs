//! Rules over the geometry reported by the element tree.

use super::{Group, RuleOutput, finding};
use crate::{config::Limits, report::Verdict};
use serde_json::json;

pub(super) fn viewport_overflow(group: &Group<'_>, _: &Limits) -> RuleOutput {
    let mut out = RuleOutput {
        findings: vec![],
        measured: 0,
    };
    let Some(tree) = &group.normal.tree else {
        return out;
    };
    for e in tree
        .elements
        .iter()
        .filter(|e| !e.is_unstable() && e.opacity.is_none_or(|o| o > 0.0))
    {
        if !tree.visibility_requested
            && tree.elements.iter().any(|parent| {
                // Rune emits scroll viewports as role "group".
                (parent.role.as_deref() == Some("scroll-view") || parent.clips == Some(true))
                    && e.path
                        .strip_prefix(parent.path.as_str())
                        .is_some_and(|p| p.starts_with('/'))
            })
        {
            continue;
        }
        let mut f = finding(
            group,
            "viewport-overflow",
            Verdict::Indeterminate,
            e.key.as_deref(),
            &e.path,
        );
        f.rect = e.rect;
        f.role = e.role.clone();
        f.limit = "viewport + 0.5pt".into();
        let rect = if tree.visibility_requested {
            e.visible_rect
        } else {
            e.rect
        };
        if tree.visibility_requested {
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
        let reason = match (rect, tree.viewport) {
            (Some([x, y, w, h]), Some([vw, vh]))
                if [x, y, w, h, vw, vh].iter().all(|v| v.is_finite())
                    && w >= 0.0
                    && h >= 0.0
                    && vw > 0.0
                    && vh > 0.0 =>
            {
                if x >= -0.5 && y >= -0.5 && x + w <= vw + 0.5 && y + h <= vh + 0.5 {
                    if e.opacity.is_some() {
                        out.measured += 1;
                    }
                    continue;
                }
                f.measured = json!({"rect":[x,y,w,h],"viewport":[vw,vh]});
                if e.opacity.is_none() {
                    "opacity missing"
                } else if !tree.visibility_requested && e.clips.is_none() {
                    "no per-element clip information in --tree"
                } else {
                    out.measured += 1;
                    f.verdict = Verdict::Fail;
                    f.hint = "Keep visible elements within the viewport or a scroll view.".into();
                    out.findings.push(f);
                    continue;
                }
            }
            _ => "rect or viewport missing or invalid",
        };
        f.reason = Some(reason.into());
        out.findings.push(f);
    }
    out
}
