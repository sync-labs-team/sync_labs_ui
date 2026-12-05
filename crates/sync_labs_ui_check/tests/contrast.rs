mod common;

use common::{capture, fixtures, meta};
use serde_json::{Value, json};
use sync_labs_ui_check::{
    Background, Config, Image, Limits, Report, RuleStatus, Verdict, background, blend, contrast,
    decode_png, judge, parse_tree, rule,
};

fn flat(w: u32, h: u32, rgb: [u8; 3]) -> Image {
    Image {
        width: w,
        height: h,
        rgba: (0..w * h)
            .flat_map(|_| [rgb[0], rgb[1], rgb[2], 255])
            .collect(),
    }
}

fn text(color: &str, opacity: f32, layer: f32, rect: [f32; 4]) -> Value {
    json!({"path": "r/t", "key": "t", "role": "text", "text": "Aa", "color": color,
           "fill": "#00000000", "opacity": opacity, "layerOpacity": layer, "inert": false,
           "rect": rect})
}

fn run(el: Value, a11y: Option<Value>, img: Image) -> Report {
    let mut tree = json!({"scale": 1.0, "viewport": [40, 20], "elements": [el]});
    if let Some(a) = a11y {
        tree["accessibility"] = a;
    }
    let mut c = capture("synthetic", parse_tree(&tree.to_string()).unwrap());
    c.image = Some(img);
    judge(&[c], &Config::default(), &Limits::default(), meta())
}

fn found(r: &Report) -> Vec<&sync_labs_ui_check::Finding> {
    r.observing
        .iter()
        .filter(|f| f.rule == "text-contrast")
        .collect()
}

fn icon_out(
    path: &str,
    color: &str,
    opacity: f32,
    inert: bool,
    named: bool,
) -> sync_labs_ui_check::RuleOutput {
    let mut icon = json!({"path":path,"key":"glyph","role":"icon","color":color,
        "rect":[4,4,8,8],"opacity":opacity,"layerOpacity":1,"inert":inert});
    if named {
        icon["key"] = json!("named-icon");
    }
    let tree = json!({"scale":1,"viewport":[40,20],"elements":[
        {"path":"r/button","key":"button","role":"button","rect":[0,0,20,20]}, icon
    ],"accessibility":{"role":"window","children":[
        {"role":"button","key":"button","name":"Go","actions":["click"]},
        {"role":"image","key":"named-icon","name":"Status"}
    ]}});
    let mut cap = capture("synthetic", parse_tree(&tree.to_string()).unwrap());
    cap.image = Some(flat(40, 20, [20, 23, 28]));
    (rule("icon-contrast").unwrap().check)(
        &sync_labs_ui_check::Group {
            normal: &cap,
            reduced_transparency: None,
            tab: None,
        },
        &Limits::default(),
    )
}

#[test]
fn decorative_icon_is_not_judged() {
    let out = icon_out("r/button2/icon", "#1a1e24ff", 1.0, false, false);
    assert_eq!(out.measured, 0);
    assert!(out.findings.is_empty());
}

#[test]
fn icon_in_control_below_3_fails() {
    let out = icon_out("r/button/icon", "#1a1e24ff", 1.0, false, false);
    assert_eq!(out.measured, 1);
    assert_eq!(out.findings.len(), 1);
    let f = &out.findings[0];
    assert_eq!(f.verdict, Verdict::Fail);
    assert_eq!(f.limit, "3:1");
    assert!(f.measured["ratio"].as_f64().unwrap() < 3.0);
}

#[test]
fn named_icon_with_contrast_passes() {
    let out = icon_out("r/standalone", "#ffffffff", 1.0, false, true);
    assert_eq!(out.measured, 1);
    assert!(out.findings.is_empty());
}

#[test]
fn invisible_icon_is_not_judged() {
    for (opacity, inert) in [(0.0, false), (1.0, true)] {
        let out = icon_out("r/button/icon", "#1a1e24ff", opacity, inert, false);
        assert_eq!(out.measured, 0);
        assert!(out.findings.is_empty());
    }
}

#[test]
fn icon_contrast_is_observing() {
    assert_eq!(rule("icon-contrast").unwrap().status, RuleStatus::Observing);
}

#[test]
fn fazendo_passes_at_8_97() {
    let dir = fixtures();
    let tree = parse_tree(&std::fs::read_to_string(dir.join("painel-dark.json")).unwrap()).unwrap();
    let img = decode_png(&std::fs::read(dir.join("painel-dark.png")).unwrap()).unwrap();
    let e = tree
        .elements
        .iter()
        .find(|e| e.key.as_deref() == Some("pn-status-label-2"))
        .unwrap();
    let fills: Vec<[u8; 3]> = tree
        .elements
        .iter()
        .filter_map(|e| e.fill)
        .filter(|c| c.3 == 255)
        .map(|c| [c.0, c.1, c.2])
        .collect();
    let Some(Background::Flat { rgb, .. }) = background(&img, e.rect.unwrap(), 2.0, &fills) else {
        panic!("background is not flat");
    };
    assert_eq!(rgb, [0xf5, 0xa7, 0x42]);
    let c = e.color.unwrap();
    let ratio = contrast(blend(c, 1.0, rgb), rgb);
    assert!((8.92..=9.02).contains(&ratio), "{ratio}");

    let mut cap = capture("painel", tree);
    cap.image = Some(img);
    let r = judge(&[cap], &Config::default(), &Limits::default(), meta());
    assert!(
        found(&r).iter().all(|f| f.verdict != Verdict::Fail),
        "{:#?}",
        found(&r)
    );
}

#[test]
fn invisible_or_inert_text_is_not_judged() {
    let dir = fixtures();
    let tree = parse_tree(&std::fs::read_to_string(dir.join("painel-dark.json")).unwrap()).unwrap();
    let img = decode_png(&std::fs::read(dir.join("painel-dark.png")).unwrap()).unwrap();
    let mut cap = capture("painel", tree);
    cap.image = Some(img);
    let r = judge(&[cap], &Config::default(), &Limits::default(), meta());
    let f = found(&r);
    assert!(
        f.iter().all(|f| f.key.as_deref() != Some("pn-bar-title")),
        "{f:#?}"
    );
    assert!(f.iter().all(|f| f.verdict != Verdict::Fail), "{f:#?}");
    let g = sync_labs_ui_check::Group {
        normal: &judge_capture(),
        reduced_transparency: None,
        tab: None,
    };
    let out = (rule("text-contrast").unwrap().check)(&g, &Limits::default());
    // 70 stable texts, 35 inert: 35 judged, the 4 without colour are indeterminate ("colour missing")
    assert_eq!(out.measured + out.findings.len(), 35, "{:#?}", out.findings);
}

fn judge_capture() -> sync_labs_ui_check::Capture {
    let dir = fixtures();
    let tree = parse_tree(&std::fs::read_to_string(dir.join("painel-dark.json")).unwrap()).unwrap();
    let mut cap = capture("painel", tree);
    cap.image = Some(decode_png(&std::fs::read(dir.join("painel-dark.png")).unwrap()).unwrap());
    cap
}

#[test]
fn effective_opacity_is_not_recomposed() {
    let bg = [0x14, 0x17, 0x1c];
    let el = text("#ffffffff", 0.5, 0.5, [0.0, 0.0, 40.0, 20.0]);
    let r = run(el, None, flat(40, 20, bg));
    let f = found(&r);
    assert_eq!(f.len(), 1, "{f:#?}");
    let ratio = f[0].measured["ratio"].as_f64().unwrap();
    let one_level = contrast(
        blend(sync_labs_ui_check::Rgba(255, 255, 255, 255), 0.25, bg),
        bg,
    );
    let recomposed = contrast(
        blend(sync_labs_ui_check::Rgba(255, 255, 255, 255), 0.0625, bg),
        bg,
    );
    assert!(
        (ratio - f64::from(one_level)).abs() < 0.01,
        "{ratio} vs {one_level}"
    );
    assert!((ratio - f64::from(recomposed)).abs() > 0.1);
}

#[test]
fn low_contrast_text_fails() {
    let r = run(
        text("#1f5fccff", 1.0, 1.0, [0.0, 0.0, 40.0, 20.0]),
        None,
        flat(40, 20, [0x14, 0x17, 0x1c]),
    );
    let f = found(&r);
    assert_eq!(f.len(), 1, "{f:#?}");
    assert_eq!(f[0].verdict, Verdict::Fail);
    assert!(
        (f[0].measured["ratio"].as_f64().unwrap() - 3.05).abs() < 0.05,
        "{:?}",
        f[0].measured
    );
    assert_eq!(f[0].limit, "4.5:1");
    assert_eq!(f[0].measured["background"], "#14171c");
    assert_eq!(
        f[0].hint,
        "Raise the contrast of t against its background to 4.5:1."
    );
}

#[test]
fn gradient_is_indeterminate() {
    let mut img = flat(40, 20, [0, 0, 0]);
    for (i, px) in img.rgba.chunks_mut(4).enumerate() {
        let v = ((i as u32 % 40) * 6) as u8;
        px[..3].copy_from_slice(&[v, v, v]);
    }
    let r = run(
        text("#ffffffff", 1.0, 1.0, [0.0, 0.0, 40.0, 20.0]),
        None,
        img,
    );
    let f = found(&r);
    assert_eq!(f.len(), 1, "{f:#?}");
    assert_eq!(f[0].verdict, Verdict::Indeterminate);
    assert!(
        f[0].reason
            .as_deref()
            .unwrap()
            .starts_with("background not flat"),
        "{:?}",
        f[0].reason
    );
}

#[test]
fn disabled_text_is_exempt() {
    let a11y = json!({"role": "window", "children": [{"role": "text", "key": "t", "states": ["disabled"]}]});
    let r = run(
        text("#1f5fccff", 1.0, 1.0, [0.0, 0.0, 40.0, 20.0]),
        Some(a11y),
        flat(40, 20, [0x14, 0x17, 0x1c]),
    );
    assert!(found(&r).is_empty(), "{:#?}", found(&r));
}

#[test]
fn rect_outside_image_is_indeterminate() {
    let r = run(
        text("#ffffffff", 1.0, 1.0, [-100.0, -50.0, 40.0, 20.0]),
        None,
        flat(40, 20, [0, 0, 0]),
    );
    let f = found(&r);
    assert_eq!(f.len(), 1, "{f:#?}");
    assert_eq!(f[0].verdict, Verdict::Indeterminate);
}

#[test]
fn text_contrast_starts_observing() {
    assert_eq!(rule("text-contrast").unwrap().status, RuleStatus::Observing);
}

fn judged(el: Value, img: Option<Image>, from_app: bool) -> Vec<sync_labs_ui_check::Finding> {
    let tree = json!({"scale": 1.0, "viewport": [40, 20], "elements": [el]});
    let mut c = capture("synthetic", parse_tree(&tree.to_string()).unwrap());
    c.image = img;
    if from_app {
        c.tree_path = Some("t.json".into());
    }
    let r = judge(&[c], &Config::default(), &Limits::default(), meta());
    found(&r).into_iter().cloned().collect()
}

#[test]
fn missing_image_of_an_app_capture_is_indeterminate() {
    let f = judged(
        text("#1f5fccff", 1.0, 1.0, [0.0, 0.0, 40.0, 20.0]),
        None,
        true,
    );
    assert_eq!(f.len(), 1, "{f:#?}");
    assert_eq!(f[0].verdict, Verdict::Indeterminate);
    assert_eq!(f[0].reason.as_deref(), Some("no capture image"));
    // a tree-only fixture has no PNG to expect
    assert!(
        judged(
            text("#1f5fccff", 1.0, 1.0, [0.0, 0.0, 40.0, 20.0]),
            None,
            false
        )
        .is_empty()
    );
}

#[test]
fn missing_colour_is_indeterminate_but_transparent_ink_is_skipped() {
    let img = || Some(flat(40, 20, [0x14, 0x17, 0x1c]));
    let mut el = text("#1f5fccff", 1.0, 1.0, [0.0, 0.0, 40.0, 20.0]);
    el.as_object_mut().unwrap().remove("color");
    let f = judged(el, img(), false);
    assert_eq!(f.len(), 1, "{f:#?}");
    assert_eq!(f[0].verdict, Verdict::Indeterminate);
    assert_eq!(f[0].reason.as_deref(), Some("colour missing"));
    assert!(
        judged(
            text("#1f5fcc00", 1.0, 1.0, [0.0, 0.0, 40.0, 20.0]),
            img(),
            false
        )
        .is_empty()
    );
}
fn button_label_out(elements: Vec<Value>, a11y: Vec<Value>) -> sync_labs_ui_check::RuleOutput {
    let tree = json!({"scale":1,"viewport":[40,20],"elements":elements,
        "accessibility":{"role":"window","children":a11y}});
    let mut cap = capture("disabled-label", parse_tree(&tree.to_string()).unwrap());
    cap.image = Some(flat(40, 20, [20, 23, 28]));
    (rule("text-contrast").unwrap().check)(
        &sync_labs_ui_check::Group {
            normal: &cap,
            reduced_transparency: None,
            tab: None,
        },
        &Limits::default(),
    )
}

fn anonymous_label(path: &str) -> Value {
    let mut label = text("#1a1e24ff", 1., 1., [4., 4., 10., 8.]);
    label["path"] = json!(path);
    label["focusable"] = json!(false);
    label.as_object_mut().unwrap().remove("key");
    label
}

#[test]
fn disabled_button_anonymous_label_is_exempt_but_enabled_twin_fails() {
    let owner = json!({"path":"r/button","key":"button","role":"button","focusable":false});
    let label = anonymous_label("r/button/#0");
    let disabled = json!({"role":"button","key":"button","name":"Apply","states":["disabled"]});
    let enabled = json!({"role":"button","key":"button","name":"Apply","actions":["click"]});
    let out = button_label_out(vec![owner.clone(), label.clone()], vec![disabled]);
    assert_eq!(out.measured, 0);
    assert!(out.findings.is_empty());
    let out = button_label_out(vec![owner, label], vec![enabled]);
    assert_eq!(out.measured, 1);
    assert_eq!(out.findings.len(), 1);
    assert_eq!(out.findings[0].verdict, Verdict::Fail);
}

#[test]
fn disabled_button_label_ownership_must_not_be_guessed() {
    let owner = json!({"path":"r/button","key":"button","role":"button","focusable":false});
    let disabled = json!({"role":"button","key":"button","states":["disabled"]});
    let enabled = json!({"role":"button","key":"button","actions":["click"]});
    let mut keyed = anonymous_label("r/button/#0");
    keyed["key"] = json!("own-label");
    for (elements, ax) in [
        // Prefix is not ancestry; a sibling remains eligible.
        (
            vec![owner.clone(), anonymous_label("r/button2/#0")],
            vec![disabled.clone()],
        ),
        // Missing AX state, or contradictory actionable state, is not proof of disability.
        (vec![owner.clone(), anonymous_label("r/button/#0")], vec![]),
        (
            vec![owner.clone(), anonymous_label("r/button/#0")],
            vec![json!({"role":"button","key":"button","states":["disabled"],"actions":["click"]})],
        ),
        // Ambiguous duplicate semantic or visual identity cannot suppress text.
        (
            vec![owner.clone(), anonymous_label("r/button/#0")],
            vec![disabled.clone(), enabled.clone()],
        ),
        (
            vec![
                owner.clone(),
                json!({"path":"r/other","key":"button","role":"button"}),
                anonymous_label("r/button/#0"),
            ],
            vec![disabled.clone()],
        ),
        // Explicit leaf semantics and nested active controls are not the anonymous disabled label.
        (
            vec![owner.clone(), keyed],
            vec![
                disabled.clone(),
                json!({"role":"text","key":"own-label","name":"Visible label"}),
            ],
        ),
        (
            vec![
                owner.clone(),
                json!({"path":"r/button/active","key":"active","role":"button"}),
                anonymous_label("r/button/active/#0"),
            ],
            vec![
                disabled.clone(),
                json!({"role":"button","key":"active","actions":["click"]}),
            ],
        ),
        // A nonbutton semantic owner with a coincidental disabled key is insufficient.
        (
            vec![
                json!({"path":"r/button","key":"button","role":"group"}),
                anonymous_label("r/button/#0"),
            ],
            vec![disabled],
        ),
    ] {
        let out = button_label_out(elements, ax);
        assert_eq!(out.measured, 1);
        assert_eq!(out.findings.len(), 1);
        assert_eq!(out.findings[0].verdict, Verdict::Fail);
    }
}
