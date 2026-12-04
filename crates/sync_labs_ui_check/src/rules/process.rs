//! Findings from Rune's motion gate on one reference capture per scene.

use super::{Group, RuleOutput, finding};
use crate::{config::Limits, report::Verdict};
use serde_json::json;

pub(super) fn motion(group: &Group<'_>, _: &Limits) -> RuleOutput {
    let mut out = RuleOutput {
        findings: vec![],
        measured: 0,
    };
    let Some(text) = &group.normal.motion else {
        return out;
    };
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let mut words = line.split_whitespace();
        let kind = words.next();
        let key = words.next();
        let frame = words
            .next()
            .and_then(|s| s.strip_prefix('@'))
            .and_then(|s| s.parse::<u64>().ok());
        let mut f = finding(group, "motion", Verdict::Indeterminate, key, "motion-gate");
        f.path = None; // the gate reports a short element name, not a full element path
        f.limit = "no motion gate findings".into();
        if let (Some(kind), Some(key), Some(frame)) = (kind, key, frame) {
            out.measured += 1;
            f.verdict = Verdict::Fail;
            f.measured = json!({"kind":kind,"element":key,"frame":frame,"detail":words.collect::<Vec<_>>().join(" ")});
            f.hint = "Review the motion gate finding at this frame.".into();
        } else {
            f.reason = Some("unrecognized motion gate line".into());
        }
        out.findings.push(f);
    }
    if out.findings.is_empty() {
        out.measured = 1;
    }
    out
}
