//! Rule registry. A rule reads one `Group` (the normal capture plus its optional extra passes).

mod a11y;
mod color;
mod contrast;
mod geometry;
mod passes;
mod process;

pub(crate) use passes::focus_visible_with_bindings;

use crate::config::Limits;
use crate::report::{Capture, Finding, Verdict};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleStatus {
    Blocking,
    Observing,
}

pub struct Group<'a> {
    pub normal: &'a Capture,
    pub reduced_transparency: Option<&'a Capture>,
    pub tab: Option<&'a Capture>,
}

pub struct RuleOutput {
    pub findings: Vec<Finding>,
    /// Items that reached a pass or a fail (not the indeterminate ones).
    pub measured: usize,
}

pub struct Rule {
    pub id: &'static str,
    pub status: RuleStatus,
    pub check: fn(&Group<'_>, &Limits) -> RuleOutput,
}

pub static RULES: &[Rule] = &[
    Rule {
        id: "target-size",
        status: RuleStatus::Blocking,
        check: a11y::target_size,
    },
    Rule {
        id: "unnamed-control",
        status: RuleStatus::Blocking,
        check: a11y::unnamed_control,
    },
    Rule {
        id: "missing-state",
        status: RuleStatus::Blocking,
        check: a11y::missing_state,
    },
    Rule {
        id: "hidden-control",
        status: RuleStatus::Blocking,
        check: a11y::hidden_control,
    },
    Rule {
        id: "unfocusable-control",
        status: RuleStatus::Observing,
        check: a11y::unfocusable_control,
    },
    Rule {
        id: "duplicate-key",
        status: RuleStatus::Blocking,
        check: a11y::duplicate_key,
    },
    Rule {
        id: "off-token-color",
        status: RuleStatus::Blocking,
        check: color::off_token_color,
    },
    Rule {
        id: "text-contrast",
        status: RuleStatus::Observing,
        check: contrast::text_contrast,
    },
    Rule {
        id: "icon-contrast",
        status: RuleStatus::Observing,
        check: contrast::icon_contrast,
    },
    Rule {
        id: "glass-opaque",
        // Blocking since F2-7: zero false positive in the whole showcase (laudo provas/tela-f2).
        status: RuleStatus::Blocking,
        check: passes::glass_opaque,
    },
    Rule {
        id: "focus-visible",
        status: RuleStatus::Observing,
        check: passes::focus_visible,
    },
    Rule {
        id: "viewport-overflow",
        status: RuleStatus::Observing,
        check: geometry::viewport_overflow,
    },
    Rule {
        id: "motion",
        status: RuleStatus::Observing,
        check: process::motion,
    },
];

pub fn rule(id: &str) -> Option<&'static Rule> {
    RULES.iter().find(|r| r.id == id)
}

/// A `fail` finding with the group's context filled in; the rule sets the rest.
/// `blocking` is set later by `judge`, from the rule status.
pub(crate) fn finding(
    group: &Group<'_>,
    rule: &str,
    verdict: Verdict,
    key: Option<&str>,
    path: &str,
) -> Finding {
    let c = group.normal;
    let mut f = Finding {
        id: String::new(),
        rule: rule.into(),
        verdict,
        blocking: false,
        scene: c.context.scene.clone(),
        theme: c.context.theme,
        width: c.context.width.clone(),
        pass: c.context.pass,
        key: key.map(String::from),
        path: Some(path.into()),
        role: None,
        name: None,
        rect: None,
        measured: serde_json::Value::Null,
        limit: String::new(),
        hint: String::new(),
        reason: None,
        crop: None,
        capture: c.png_path.clone(),
        tree: c.tree_path.clone(),
    };
    f.id = f.make_id(key.unwrap_or(path));
    f
}
