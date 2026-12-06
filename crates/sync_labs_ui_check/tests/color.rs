mod common;

use common::{SCENES, edit, fixture, judge_one, judge_with};
use serde_json::json;
use sync_labs_ui_check::{Finding, Limits, Report};

fn all23() -> Report {
    let scenes = SCENES.iter().map(|s| (*s, fixture(s))).collect();
    judge_with(scenes, &Limits::default())
}

fn off_token(r: &Report) -> Vec<&Finding> {
    r.failures
        .iter()
        .filter(|f| f.rule == "off-token-color")
        .filter(|f| !common::old_epoch_color(f, &common::fixtures()))
        .collect()
}

#[test]
fn old_epoch_color_rejects_other_fixtures() {
    let r = all23();
    let finding = r
        .failures
        .iter()
        .find(|f| common::old_epoch_color(f, &common::fixtures()))
        .expect("old epoch color in vitrine-7cb91cc");
    assert!(!common::old_epoch_color(
        finding,
        std::path::Path::new("tests/fixtures/outra")
    ));
}

#[test]
fn off_token_colors_are_only_in_kit() {
    let r = all23();
    let f = off_token(&r);
    assert_eq!(f.len(), 5, "{f:#?}");
    assert!(f.iter().all(|f| f.scene == "kit"), "{f:#?}");
    assert!(f.iter().all(|f| f.blocking));
}

/// Walks every element object in the tree JSON.
fn elements(v: &mut serde_json::Value, f: &mut dyn FnMut(&mut serde_json::Value)) {
    if let Some(a) = v.as_array_mut() {
        for x in a {
            elements(x, f);
        }
    } else if v.is_object() {
        if v.get("fill").is_some() || v.get("color").is_some() || v.get("borderColor").is_some() {
            f(v);
        }
        if let Some(o) = v.as_object_mut() {
            for (k, x) in o.iter_mut() {
                if k != "accessibility" {
                    elements(x, f);
                }
            }
        }
    }
}

#[test]
fn alpha_zero_and_unstable_are_ignored() {
    let tree = edit("controles", |v| {
        let mut first = true;
        elements(v, &mut |e| {
            if first {
                first = false;
                e["fill"] = json!("#12345600");
                e["moving"] = json!(false);
            } else if e.get("fill").is_some() {
                e["fill"] = json!("#12345680");
                e["moving"] = json!(true);
            }
        });
    });
    let r = judge_one("controles", tree);
    assert!(off_token(&r).is_empty(), "{:#?}", off_token(&r));
}

#[test]
fn unstable_warning_counts_molas() {
    let r = all23();
    let w: Vec<_> = r.warnings.iter().filter(|w| w.kind == "unstable").collect();
    let molas = w.iter().find(|w| w.scene.as_deref() == Some("molas"));
    assert_eq!(molas.and_then(|w| w.count), Some(19), "{w:#?}");
    assert_eq!(r.summary.warnings, r.warnings.len());
}

#[test]
fn off_token_ids_are_unique() {
    let r = all23();
    let f = off_token(&r);
    let ids: std::collections::BTreeSet<_> = f.iter().map(|f| f.id.as_str()).collect();
    assert_eq!(ids.len(), 5, "{ids:#?}");
    for id in ids {
        assert!(
            id.ends_with(":fill") || id.ends_with(":color") || id.ends_with(":border-color"),
            "{id}"
        );
    }
}

#[test]
fn stable_off_token_fill_fails() {
    let tree = edit("controles", |v| {
        let mut done = false;
        elements(v, &mut |e| {
            if !done && e.get("fill").is_some() {
                done = true;
                e["fill"] = json!("#12345680");
                e["moving"] = json!(false);
                e["target"] = json!(null);
            }
        });
    });
    let r = judge_one("controles", tree);
    assert_eq!(off_token(&r).len(), 1, "{:#?}", off_token(&r));
}

/// First element with a fill is painted `#0969da` (a preset blue, in no own palette).
fn preset_blue_fill() -> sync_labs_ui_check::Tree {
    edit("controles", |v| {
        let mut done = false;
        elements(v, &mut |e| {
            if !done && e.get("fill").is_some() {
                done = true;
                e["fill"] = json!("#0969daff");
                e["moving"] = json!(false);
                e["target"] = json!(null);
            }
        });
    })
}

#[test]
fn preset_color_fails_outside_theme_scenes_and_passes_in_them() {
    assert_eq!(
        off_token(&judge_one("controles", preset_blue_fill())).len(),
        1
    );
    for scene in ["v2-theme-preset-default", "v2-theme-icons"] {
        let r = judge_one(scene, preset_blue_fill());
        assert!(off_token(&r).is_empty(), "{scene}: {:#?}", off_token(&r));
    }
}
