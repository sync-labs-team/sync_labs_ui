mod common;

use common::capture;
use sync_labs_ui_check::{
    Capture, Group, Limits, RuleOutput, RuleStatus, Verdict, parse_tree, rule,
};

fn check(id: &str, capture: &Capture) -> RuleOutput {
    (rule(id).unwrap().check)(
        &Group {
            normal: capture,
            reduced_transparency: None,
            tab: None,
        },
        &Limits::default(),
    )
}

fn overflow(elements: &str) -> RuleOutput {
    let tree = parse_tree(&format!(
        r#"{{"viewport":[100,100],"elements":{elements}}}"#
    ))
    .unwrap();
    check("viewport-overflow", &capture("synthetic", tree))
}

#[test]
fn overflow_without_clips_is_indeterminate() {
    let out = overflow(r#"[{"path":"r/item","rect":[98,10,10,20],"opacity":1}]"#);
    assert_eq!(out.findings.len(), 1);
    let f = &out.findings[0];
    assert_eq!(f.verdict, Verdict::Indeterminate);
    assert_eq!(
        f.reason.as_deref(),
        Some("no per-element clip information in --tree")
    );
}

#[test]
fn overflow_inside_scroll_view_is_ignored() {
    let out = overflow(
        r#"[{"path":"r/scroll","role":"scroll-view","rect":[0,0,100,100],"opacity":1},
        {"path":"r/scroll/item","rect":[98,10,10,20],"clips":true,"opacity":1}]"#,
    );
    assert!(out.findings.is_empty(), "{:?}", out.findings);
}

#[test]
fn overflow_inside_clipping_group_is_ignored() {
    let out = overflow(
        r#"[{"path":"r/body","key":"body","role":"group","rect":[0,0,100,100],"clips":true,"opacity":1},
        {"path":"r/body/row-9","key":"row-9","role":"group","rect":[0,400,100,20],"clips":false,"opacity":1}]"#,
    );
    assert!(out.findings.is_empty(), "{:?}", out.findings);
}

#[test]
fn overflow_inside_non_clipping_group_fails() {
    let out = overflow(
        r#"[{"path":"r/body","key":"body","role":"group","rect":[0,0,100,100],"clips":false,"opacity":1},
        {"path":"r/body/row-9","key":"row-9","role":"group","rect":[0,400,100,20],"clips":false,"opacity":1}]"#,
    );
    assert_eq!(out.findings.len(), 1);
    assert_eq!(out.findings[0].verdict, Verdict::Fail);
    assert_eq!(out.findings[0].key.as_deref(), Some("row-9"));
}

#[test]
fn overflow_with_clips_fails() {
    let out = overflow(
        r#"[{"path":"r/item","key":"item","rect":[-1,10,10,20],"clips":false,"opacity":1}]"#,
    );
    assert_eq!(out.measured, 1);
    assert_eq!(out.findings.len(), 1);
    assert_eq!(out.findings[0].verdict, Verdict::Fail);
    assert_eq!(out.findings[0].key.as_deref(), Some("item"));
}

#[test]
fn in_bounds_hidden_and_unstable_elements_do_not_fail() {
    let out = overflow(
        r#"[{"path":"r/item","rect":[99.5,20,1,20],"opacity":1},
        {"path":"r/hidden","rect":[100,20,10,10],"clips":true,"opacity":0},
        {"path":"r/moving","rect":[100,20,10,10],"clips":true,"moving":true,"opacity":1}]"#,
    );
    assert_eq!(out.measured, 1);
    assert!(out.findings.is_empty(), "{:?}", out.findings);
}

#[test]
fn motion_lines_become_findings() {
    let mut cap = capture("synthetic", parse_tree("{}").unwrap());
    cap.motion = Some("jump             row-3/bubble                                 @12   moved 40 pt in one frame\n\n".into());
    let out = check("motion", &cap);
    assert_eq!(out.findings.len(), 1);
    let f = &out.findings[0];
    assert_eq!(f.verdict, Verdict::Fail);
    assert_eq!(f.key.as_deref(), Some("row-3/bubble"));
    assert_eq!(f.measured["frame"], 12);
    assert_eq!(f.measured["kind"], "jump");
    assert_eq!(f.measured["detail"], "moved 40 pt in one frame");
}

#[test]
fn empty_motion_gate_passes() {
    let mut cap = capture("synthetic", parse_tree("{}").unwrap());
    cap.motion = Some(String::new());
    let out = check("motion", &cap);
    assert_eq!(out.measured, 1);
    assert!(out.findings.is_empty());
}

#[test]
fn malformed_motion_gate_is_indeterminate() {
    let mut cap = capture("synthetic", parse_tree("{}").unwrap());
    cap.motion = Some("invalid line\n".into());
    let out = check("motion", &cap);
    assert_eq!(out.findings.len(), 1);
    assert_eq!(out.findings[0].verdict, Verdict::Indeterminate);
}

#[test]
fn overflow_and_motion_are_observing() {
    for id in ["viewport-overflow", "motion"] {
        assert_eq!(rule(id).unwrap().status, RuleStatus::Observing);
    }
}
