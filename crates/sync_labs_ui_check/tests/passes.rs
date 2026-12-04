mod common;

use common::{capture, edit, fixture, meta};
use serde_json::Value;
use sync_labs_ui_check::{
    Config, Finding, Group, Image, Limits, Pass, Report, RuleStatus, Tree, Verdict, judge,
    parse_tree, rule,
};

/// The real `painel` tree as the normal pass, plus a C6 copy where `f` edits the elements.
fn with_c6(f: impl FnOnce(&mut Vec<Value>)) -> Report {
    let c6: Tree = edit("painel", |v| f(v["elements"].as_array_mut().unwrap()));
    let mut reduced = capture("painel", c6);
    reduced.context.pass = Pass::ReducedTransparency;
    let normal = capture("painel", fixture("painel"));
    judge(
        &[normal, reduced],
        &Config::default(),
        &Limits::default(),
        meta(),
    )
}

fn glass(r: &Report) -> Vec<&Finding> {
    r.failures
        .iter()
        .chain(&r.indeterminate)
        .chain(&r.observing)
        .filter(|f| f.rule == "glass-opaque")
        .collect()
}

fn set_fill(els: &mut [Value], key: &str, fill: &str) {
    els.iter_mut().find(|e| e["key"] == key).unwrap()["fill"] = fill.into();
}

#[test]
fn translucent_glass_fails() {
    let r = with_c6(|els| set_fill(els, "pn-bar", "#1a1e24d6"));
    let g = glass(&r);
    assert_eq!(g.len(), 1, "{g:#?}");
    assert_eq!(g[0].verdict, Verdict::Fail);
    assert_eq!(
        g[0].id,
        "glass-opaque:painel:dark:1280x800:reduced-transparency:pn-bar"
    );
    assert_eq!(g[0].pass, Pass::ReducedTransparency);
    assert_eq!(g[0].measured["alpha"], 214);
    assert_eq!(g[0].limit, "alpha 255");
    assert_eq!(
        g[0].hint,
        "Paint the opaque colour of pn-bar when transparency is reduced (AGENTS.md, C6)."
    );
    // Blocking since F2-7 (laudo provas/tela-f2): the fail lands in `failures` (D-2).
    assert!(r.failures.iter().any(|f| f.rule == "glass-opaque"));
}

#[test]
fn opaque_glass_passes() {
    let r = with_c6(|els| set_fill(els, "pn-bar", "#1a1e24ff"));
    assert!(glass(&r).is_empty(), "{:#?}", glass(&r));
}

#[test]
fn missing_in_c6_is_indeterminate() {
    let r = with_c6(|els| els.retain(|e| e["key"] != "pn-bar"));
    let g = glass(&r);
    assert_eq!(g.len(), 1, "{g:#?}");
    assert_eq!(g[0].verdict, Verdict::Indeterminate);
}

#[test]
fn glass_opaque_is_blocking() {
    assert_eq!(rule("glass-opaque").unwrap().status, RuleStatus::Blocking);
}

#[test]
fn glass_failure_cites_the_c6_artifacts() {
    let c6: Tree = edit("painel", |v| {
        set_fill(v["elements"].as_array_mut().unwrap(), "pn-bar", "#1a1e24d6")
    });
    let mut reduced = capture("painel", c6);
    reduced.context.pass = Pass::ReducedTransparency;
    reduced.png_path = Some("c6.png".into());
    reduced.tree_path = Some("c6.json".into());
    let mut normal = capture("painel", fixture("painel"));
    normal.png_path = Some("n.png".into());
    normal.tree_path = Some("n.json".into());
    let r = judge(
        &[normal, reduced],
        &Config::default(),
        &Limits::default(),
        meta(),
    );
    let g = glass(&r);
    assert_eq!(g.len(), 1, "{g:#?}");
    assert_eq!(g[0].measured["c6_capture"], "c6.png");
    assert_eq!(g[0].measured["c6_tree"], "c6.json");
}

fn focus_tree(elements: &str) -> Tree {
    parse_tree(&format!(
        r#"{{"scale":1,"viewport":[24,24],"elements":{elements}}}"#
    ))
    .unwrap()
}

const FOCUSED: &str = r#"[{"path":"r/button","key":"button","rect":[8,8,8,8],
    "focusable":true,"focused":true,"focusVisible":true}]"#;

fn focus_image(ring: bool, inside_only: bool) -> Image {
    let mut rgba = vec![0; 24 * 24 * 4];
    for y in 0..24 {
        for x in 0..24 {
            let i = (y * 24 + x) * 4;
            let outer = (6..18).contains(&x) && (6..18).contains(&y);
            let inner = (8..16).contains(&x) && (8..16).contains(&y);
            if ring && outer && !inner
                || inside_only && (11..13).contains(&x) && (11..13).contains(&y)
            {
                rgba[i..i + 3].fill(255);
            }
            rgba[i + 3] = 255;
        }
    }
    Image {
        width: 24,
        height: 24,
        rgba,
    }
}

fn focus_output(elements: &str, image: Image) -> sync_labs_ui_check::RuleOutput {
    let mut normal = capture("synthetic", focus_tree(FOCUSED));
    normal.image = Some(focus_image(false, false));
    let mut tab = capture("synthetic", focus_tree(elements));
    tab.context.pass = Pass::Tab;
    tab.image = Some(image);
    tab.png_path = Some("tab.png".into());
    tab.tree_path = Some("tab.json".into());
    (rule("focus-visible").unwrap().check)(
        &Group {
            normal: &normal,
            reduced_transparency: None,
            tab: Some(&tab),
        },
        &Limits::default(),
    )
}

#[test]
fn ring_band_changes_passes() {
    let out = focus_output(FOCUSED, focus_image(true, false));
    assert_eq!(out.measured, 1);
    assert!(out.findings.is_empty(), "{:?}", out.findings);
}

#[test]
fn no_ring_fails() {
    let out = focus_output(FOCUSED, focus_image(false, false));
    assert_eq!(out.measured, 1);
    assert_eq!(out.findings.len(), 1);
    let f = &out.findings[0];
    assert_eq!(f.verdict, Verdict::Fail);
    assert_eq!(f.pass, Pass::Tab);
    assert_eq!(f.capture.as_deref(), Some("tab.png"));
    assert_eq!(f.tree.as_deref(), Some("tab.json"));
}

#[test]
fn two_focused_fails() {
    let out = focus_output(
        r#"[
        {"path":"a","focusable":true,"focused":true,"focusVisible":true},
        {"path":"b","focusable":true,"focused":true,"focusVisible":true}
    ]"#,
        focus_image(true, false),
    );
    assert_eq!(out.findings.len(), 1);
    assert_eq!(out.findings[0].verdict, Verdict::Fail);
}

#[test]
fn no_focused_when_focusable_fails() {
    let out = focus_output(
        r#"[{"path":"a","focusable":true,"focused":false,"focusVisible":false}]"#,
        focus_image(false, false),
    );
    assert_eq!(out.findings.len(), 1);
    assert_eq!(out.findings[0].verdict, Verdict::Fail);
}

#[test]
fn no_focusable_is_indeterminate() {
    let out = focus_output(
        r#"[{"path":"a","focusable":false,"focused":false,"focusVisible":false}]"#,
        focus_image(false, false),
    );
    assert_eq!(out.findings.len(), 1);
    assert_eq!(out.findings[0].verdict, Verdict::Indeterminate);
    assert_eq!(
        out.findings[0].reason.as_deref(),
        Some("no focusable element")
    );
}

#[test]
fn missing_focus_fields_are_indeterminate() {
    let out = focus_output(
        r#"[{"path":"a","focusable":true}]"#,
        focus_image(false, false),
    );
    assert_eq!(out.findings.len(), 1);
    assert_eq!(out.findings[0].verdict, Verdict::Indeterminate);
}

#[test]
fn focus_visible_starts_observing() {
    assert_eq!(rule("focus-visible").unwrap().status, RuleStatus::Observing);
}
