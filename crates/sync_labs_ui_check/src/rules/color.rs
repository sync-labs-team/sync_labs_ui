//! Colour rules over the element tree.

use super::{Group, RuleOutput, finding};
use crate::palette::{preset_colors, token_colors};
use crate::report::Verdict;
use serde_json::json;

pub(super) fn off_token_color(group: &Group<'_>, _limits: &crate::config::Limits) -> RuleOutput {
    let mut out = RuleOutput {
        findings: vec![],
        measured: 0,
    };
    let Some(t) = group.normal.tree.as_ref() else {
        return out;
    };
    let tokens = token_colors();
    // Preset colours are token colours only where a preset is on show. shortcut: the capture does
    // not say which theme it renders, so every `v2-theme*` scene accepts all presets; compare with
    // the active theme's palette once the context carries it.
    let presets = group
        .normal
        .context
        .scene
        .starts_with("v2-theme")
        .then(preset_colors);
    for e in t.elements.iter().filter(|e| !e.is_unstable()) {
        let label = e.key.as_deref().unwrap_or(&e.path);
        for (field, c) in [
            ("fill", e.fill),
            ("color", e.color),
            ("border-color", e.border_color),
        ] {
            let Some(c) = c.filter(|c| c.3 != 0) else {
                continue;
            };
            out.measured += 1;
            let rgb = [c.0, c.1, c.2];
            if tokens.contains(&rgb) || presets.is_some_and(|p| p.contains(&rgb)) {
                continue;
            }
            let mut f = finding(
                group,
                "off-token-color",
                Verdict::Fail,
                e.key.as_deref(),
                &e.path,
            );
            f.id = f.make_id(&format!("{label}:{field}"));
            f.role = e.role.clone();
            f.rect = e.rect;
            f.measured = json!({"field": field, "value": format!("#{:02x}{:02x}{:02x}{:02x}", c.0, c.1, c.2, c.3)});
            f.limit = "a design token colour".into();
            f.hint = format!("Use a sync_labs_ui token for {field} of {label}.");
            out.findings.push(f);
        }
    }
    out
}
