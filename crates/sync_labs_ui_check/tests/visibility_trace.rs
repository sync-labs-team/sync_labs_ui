mod common;
use common::capture;
use serde_json::json;
use sync_labs_ui_check::{Group, Image, Limits, Verdict, enrich_visibility, parse_tree, rule};

fn tree() -> sync_labs_ui_check::Tree {
    parse_tree(&json!({"t":1,"scale":1,"viewport":[100,100],"elements":[
        {"path":"root","role":"group","rect":[0,0,100,100],"opacity":1},
        {"path":"root/no-clip","key":"no-clip","role":"text","text":"Bad","rect":[95,10,20,10],"opacity":1,"layerOpacity":1,"color":"#191919ff"},
        {"path":"root/inside","key":"inside","role":"text","text":"Clipped","rect":[95,30,20,10],"opacity":1,"layerOpacity":1,"color":"#191919ff"},
        {"path":"root/hidden","key":"hidden","role":"text","text":"Hidden","rect":[120,50,20,10],"opacity":1,"layerOpacity":1,"color":"#191919ff"},
        {"path":"root/outside","key":"outside","role":"group","rect":[95,70,20,10],"opacity":1}
    ]}).to_string()).unwrap()
}
fn header() -> serde_json::Value {
    json!({"type":"header","launch":"rune","clock":"virtual","units":"pt","width":100,"height":100,"scale":1})
}
fn frame() -> serde_json::Value {
    json!({"t":1000,"n":1,"m":[
        {"id":1,"nm":"root","role":"group"},
        {"id":2,"nm":"root/no-clip","role":"text","pv":1},
        {"id":3,"nm":"root/inside","role":"text","pv":1},
        {"id":4,"nm":"root/hidden","role":"text","pv":1},
        {"id":5,"nm":"root/outside","role":"group","pv":1}],"e":[
        [1,0,0,100,100,1,0,0],[2,95,10,20,10,1,0,0],
        [3,95,30,20,10,1,0,8,95,30,5,10],
        [4,120,50,20,10,1,0,8,120,50,0,10],
        [5,95,70,20,10,1,0,8,95,70,10,10]]})
}
fn trace(f: &serde_json::Value) -> String {
    format!("{}\n{}\n", header(), f)
}
fn output(t: sync_labs_ui_check::Tree, id: &str) -> sync_labs_ui_check::RuleOutput {
    let mut c = capture("synthetic", t);
    c.image = Some(Image {
        width: 100,
        height: 100,
        rgba: [25, 25, 25, 255].repeat(10000),
    });
    (rule(id).unwrap().check)(
        &Group {
            normal: &c,
            reduced_transparency: None,
            tab: None,
        },
        &Limits::default(),
    )
}
#[test]
fn exact_trace_visibility_keeps_real_overflow_and_eliminates_clipped_geometry() {
    let mut t = tree();
    let proof = enrich_visibility(&mut t, &trace(&frame())).unwrap();
    assert_eq!(proof.matched, 5);
    assert_eq!(proof.zero_area, 1);
    assert_eq!(proof.fully_clipped, 1);
    let out = output(t, "viewport-overflow");
    let keys: Vec<_> = out
        .findings
        .iter()
        .map(|f| (f.key.as_deref(), f.verdict))
        .collect();
    assert_eq!(
        keys,
        [
            (Some("no-clip"), Verdict::Fail),
            (Some("outside"), Verdict::Fail)
        ]
    );
}
#[test]
fn trace_contrast_measures_visible_portion_and_excludes_zero_area() {
    let mut t = tree();
    enrich_visibility(&mut t, &trace(&frame())).unwrap();
    let out = output(t, "text-contrast");
    assert_eq!(out.measured, 2);
    assert_eq!(out.findings.len(), 2);
    assert!(out.findings.iter().all(|f| f.verdict == Verdict::Fail));
    assert!(
        out.findings
            .iter()
            .all(|f| f.key.as_deref() != Some("hidden"))
    );
}
#[test]
fn trace_missing_mismatched_or_ambiguous_rows_never_become_pass() {
    for mode in [
        "missing",
        "rect",
        "opacity",
        "role",
        "parent",
        "duplicate",
        "outside-visible",
        "impossible-zero-origin",
    ] {
        let mut t = tree();
        let mut f = frame();
        match mode {
            "missing" => {
                f["e"].as_array_mut().unwrap().remove(2);
            }
            "rect" => {
                f["e"][2][1] = json!(94);
            }
            "opacity" => {
                f["e"][2][5] = json!(0.5);
            }
            "role" => {
                f["m"][2]["role"] = json!("button");
            }
            "parent" => {
                f["m"][2]["pv"] = json!(2);
            }
            "duplicate" => {
                f["m"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({"id":6,"nm":"root/inside","role":"text","pv":1}));
                f["e"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!([6, 95, 30, 20, 10, 1, 0, 0]));
            }
            "impossible-zero-origin" => {
                f["e"][2][8] = json!(-10);
                f["e"][2][10] = json!(0);
            }
            _ => {
                f["e"][2][8] = json!(10);
            }
        }
        let proof = enrich_visibility(&mut t, &trace(&f)).unwrap();
        assert_eq!(proof.matched, 4, "{mode}");
        let out = output(t, "viewport-overflow");
        assert!(
            out.findings
                .iter()
                .any(|f| f.key.as_deref() == Some("inside") && f.verdict == Verdict::Indeterminate),
            "{mode}"
        );
    }
}
#[test]
fn trace_wrong_frame_is_explicit_unknown_not_fallback_pass() {
    let mut t = tree();
    let mut f = frame();
    f["t"] = json!(999);
    assert!(enrich_visibility(&mut t, &trace(&f)).is_err());
    let out = output(t, "viewport-overflow");
    assert!(
        out.findings
            .iter()
            .any(|f| f.key.as_deref() == Some("inside") && f.verdict == Verdict::Indeterminate)
    );
}

#[test]
fn trace_child_cannot_inherit_visibility_from_mismatched_root() {
    let mut t = tree();
    let mut f = frame();
    f["e"][0][3] = json!(99);
    let proof = enrich_visibility(&mut t, &trace(&f)).unwrap();
    assert_eq!(proof.matched, 0);
    assert!(t.elements.iter().all(|e| e.visible_rect.is_none()));
}

#[test]
fn trace_child_cannot_inherit_visibility_from_impossible_root_clip() {
    let mut t = tree();
    let mut f = frame();
    f["e"][0] = json!([1, 0, 0, 100, 100, 1, 0, 8, -10, 0, 0, 100]);
    let proof = enrich_visibility(&mut t, &trace(&f)).unwrap();
    assert_eq!(proof.matched, 0);
    assert!(t.elements.iter().all(|e| e.visible_rect.is_none()));
}

#[test]
fn invalid_whole_trace_clears_previous_verified_geometry() {
    let mut h = header();
    h["scale"] = json!(2);
    let bad_header = format!("{h}\n{}\n", frame());
    let duplicated = format!("{}\n{}\n{}\n", header(), frame(), frame());
    let malformed = format!("{}{{", trace(&frame()));
    for invalid in [bad_header, duplicated, malformed] {
        let mut t = tree();
        assert_eq!(
            enrich_visibility(&mut t, &trace(&frame())).unwrap().matched,
            5
        );
        assert!(enrich_visibility(&mut t, &invalid).is_err());
        assert!(t.visibility_requested);
        assert!(t.elements.iter().all(|e| e.visible_rect.is_none()));
    }
}

#[test]
fn visibility_deltas_change_remove_and_reappear_without_stale_rows() {
    let mut f = frame();
    f["t"] = json!(0);
    let changed = json!({"t":500,"e":[[3,95,30,20,10,1,0,8,95,30,3,10]]});
    let gone = json!({"t":1000,"g":[3]});
    let returned = json!({"t":1500,"m":[{"id":3,"nm":"root/inside","role":"text","pv":1}],"e":[[3,95,30,20,10,1,0,8,95,30,5,10]]});
    let raw = format!("{}\n{f}\n{changed}\n{gone}\n{returned}\n", header());
    for (time, expected) in [
        (0.5, Some([95., 30., 3., 10.])),
        (1., None),
        (1.5, Some([95., 30., 5., 10.])),
    ] {
        let mut t = tree();
        t.snapshot_t = Some(time);
        enrich_visibility(&mut t, &raw).unwrap();
        assert_eq!(
            t.elements
                .iter()
                .find(|e| e.key.as_deref() == Some("inside"))
                .unwrap()
                .visible_rect,
            expected
        );
    }
}
