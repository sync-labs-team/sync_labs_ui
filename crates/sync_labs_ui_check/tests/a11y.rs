mod common;

use common::{SCENES, a11y, edit, fixture, judge_one, judge_with, visit};
use serde_json::json;
use sync_labs_ui_check::{Finding, Limits, Report, Verdict};

fn all(r: &Report) -> impl Iterator<Item = &Finding> {
    r.failures
        .iter()
        .chain(&r.indeterminate)
        .chain(&r.observing)
}

fn count(r: &Report, rule: &str) -> usize {
    all(r).filter(|f| f.rule == rule).count()
}

fn on_key<'a>(r: &'a Report, rule: &str, key: &str) -> Vec<&'a Finding> {
    all(r)
        .filter(|f| f.rule == rule && f.key.as_deref() == Some(key))
        .collect()
}

fn options_as_plain(scene: &str) -> sync_labs_ui_check::Tree {
    edit(scene, |v| {
        visit(&mut v["accessibility"], &mut |n| {
            if n["role"] == "list-box-option" {
                n["role"] = json!("option");
            }
        })
    })
}

#[test]
fn vitrine_fixtures_pass_the_a11y_rules() {
    let scenes = SCENES.iter().map(|s| (*s, fixture(s))).collect();
    let r = judge_with(scenes, &Limits::default());
    for rule in [
        "target-size",
        "missing-state",
        "hidden-control",
        "duplicate-key",
        "unfocusable-control",
    ] {
        assert_eq!(count(&r, rule), 0, "{rule}: {:#?}", r.failures);
    }
    let unnamed: Vec<_> = all(&r).filter(|f| f.rule == "unnamed-control").collect();
    assert_eq!(unnamed.len(), 1, "{unnamed:#?}");
    assert_eq!(unnamed[0].scene, "kit");
    assert_eq!(unnamed[0].key.as_deref(), Some("kit-checkbox"));
    assert!(r.indeterminate.is_empty(), "{:#?}", r.indeterminate);
}

#[test]
fn palette_options_fail_without_the_listbox_exclusion() {
    let r = judge_with(
        vec![
            ("painel-paleta", options_as_plain("painel-paleta")),
            (
                "painel-paleta-revisao",
                options_as_plain("painel-paleta-revisao"),
            ),
        ],
        &Limits::default(),
    );
    let n = |scene: &str| {
        r.observing
            .iter()
            .filter(|f| f.rule == "unfocusable-control" && f.scene == scene)
            .count()
    };
    assert_eq!((n("painel-paleta"), n("painel-paleta-revisao")), (15, 4));
}

fn touching() -> Report {
    let tree = edit("painel", |v| {
        a11y(v, "pn-chk-0")["bounds"] = json!([1204.0, 24.0, 20.0, 20.0]);
    });
    judge_one("painel", tree)
}

#[test]
fn small_target_touching_another_fails() {
    let r = touching();
    let fails: Vec<_> = r
        .failures
        .iter()
        .filter(|f| f.rule == "target-size")
        .collect();
    assert_eq!(fails.len(), 1, "{fails:#?}");
    assert_eq!(fails[0].key.as_deref(), Some("pn-chk-0"));
    assert_eq!(fails[0].measured["touches"], "pn-sheet-close");
    assert_eq!(fails[0].measured["w"], 20.0);
    assert_eq!(fails[0].limit, "24x24, or a free 24 circle");
    assert_eq!(
        fails[0].hint,
        "Make the hit area of pn-chk-0 at least 24x24 or move pn-sheet-close away."
    );
}

#[test]
fn small_target_with_free_circle_passes() {
    let r = judge_one("painel", fixture("painel"));
    assert_eq!(count(&r, "target-size"), 0, "{:#?}", r.failures);
}

#[test]
fn raised_limit_applies() {
    // A neighbour 14 pt from pn-sheet-close (32x32): free at 24, too close for a 44 limit.
    // An isolated 32x32 would still pass at 44 through the free-circle exception.
    let near = || {
        edit("painel", |v| {
            a11y(v, "pn-chk-0")["bounds"] = json!([1190.0, 24.0, 20.0, 20.0]);
        })
    };
    let r = judge_one("painel", near());
    assert_eq!(count(&r, "target-size"), 0, "{:#?}", r.failures);
    let r = judge_with(vec![("painel", near())], &Limits { target_size: 44.0 });
    assert_eq!(on_key(&r, "target-size", "pn-sheet-close").len(), 1);
}

#[test]
fn missing_bounds_is_indeterminate() {
    let tree = edit("painel", |v| {
        a11y(v, "pn-chk-0")
            .as_object_mut()
            .unwrap()
            .remove("bounds");
    });
    let r = judge_one("painel", tree);
    assert_eq!(r.indeterminate.len(), 1, "{:#?}", r.indeterminate);
    assert_eq!(r.indeterminate[0].verdict, Verdict::Indeterminate);
    assert_eq!(r.indeterminate[0].rule, "target-size");
    assert!(r.failures.iter().all(|f| f.rule != "target-size"));
}

#[test]
fn unnamed_control_fails() {
    let tree = edit("painel", |v| {
        a11y(v, "pn-sheet-close")
            .as_object_mut()
            .unwrap()
            .remove("name");
    });
    let r = judge_one("painel", tree);
    let f: Vec<_> = r
        .failures
        .iter()
        .filter(|f| f.rule == "unnamed-control")
        .collect();
    assert_eq!(f.len(), 1, "{f:#?}");
    assert_eq!(f[0].key.as_deref(), Some("pn-sheet-close"));
}

#[test]
fn checkbox_without_state_fails() {
    let tree = edit("painel", |v| {
        a11y(v, "pn-chk-0")
            .as_object_mut()
            .unwrap()
            .remove("states");
    });
    let r = judge_one("painel", tree);
    assert_eq!(on_key(&r, "missing-state", "pn-chk-0").len(), 1);
    assert_eq!(count(&r, "missing-state"), 1);
}

#[test]
fn progress_requires_range_or_explicit_indeterminate_description() {
    for (description, range, expected) in [
        (None, false, 1),
        (Some("Carregando"), false, 1),
        (Some("Progresso indeterminado"), false, 0),
        (None, true, 0),
    ] {
        let tree = edit("painel", |v| {
            let node = a11y(v, "pn-chk-0");
            node["role"] = json!("progress-indicator");
            if let Some(description) = description {
                node["description"] = json!(description);
            }
            if range {
                node["range"] = json!([10, 0, 100, null]);
            }
        });
        let report = judge_one("painel", tree);
        assert_eq!(
            on_key(&report, "missing-state", "pn-chk-0").len(),
            expected,
            "{description:?}, range={range}"
        );
    }
}

#[test]
fn hidden_focusable_fails() {
    // pn-chk-0 is a leaf: dropping it leaves its element focusable but absent from the a11y tree.
    let tree = edit("painel", |v| {
        visit(&mut v["accessibility"], &mut |n| {
            if let Some(c) = n.get_mut("children").and_then(|c| c.as_array_mut()) {
                c.retain(|x| x["key"] != "pn-chk-0");
            }
        });
    });
    let r = judge_one("painel", tree);
    assert_eq!(
        on_key(&r, "hidden-control", "pn-chk-0").len(),
        1,
        "{:#?}",
        r.failures
    );
    assert_eq!(count(&r, "hidden-control"), 1);
}

#[test]
fn duplicate_key_warning_fails() {
    let tree = edit("painel", |v| v["warnings"] = json!(["duplicate key \"x\""]));
    let r = judge_one("painel", tree);
    let f: Vec<_> = r
        .failures
        .iter()
        .filter(|f| f.rule == "duplicate-key")
        .collect();
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].key.as_deref(), Some("warning-1"));
}

#[test]
fn report_ids_and_routing() {
    let r = touching();
    let f = r.failures.iter().find(|f| f.rule == "target-size").unwrap();
    assert_eq!(f.id, "target-size:painel:dark:1280x800:normal:pn-chk-0");
    assert!(f.blocking);
    assert_eq!(r.summary.blocking, !r.failures.is_empty());
    assert_eq!(r.summary.failures, r.failures.len());

    // unfocusable-control is Observing: its fail never reaches `failures`.
    let r = judge_one("painel-paleta", options_as_plain("painel-paleta"));
    assert!(r.failures.iter().all(|f| f.rule != "unfocusable-control"));
    assert!(r.observing.iter().any(|f| f.rule == "unfocusable-control"));
    assert_eq!(r.summary.blocking, !r.failures.is_empty());

    let a = serde_json::to_string(&touching()).unwrap();
    let b = serde_json::to_string(&touching()).unwrap();
    assert_eq!(a, b);
}

#[test]
fn ids_are_unique() {
    let tree = edit("painel", |v| {
        for key in ["pn-chk-0", "pn-chk-1"] {
            let n = a11y(v, key);
            n["key"] = json!("x");
            n.as_object_mut().unwrap().remove("name");
        }
    });
    let r = judge_one("painel", tree);
    let ids: Vec<_> = r
        .failures
        .iter()
        .filter(|f| f.rule == "unnamed-control")
        .map(|f| f.id.clone())
        .collect();
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1]);

    let scenes = SCENES.iter().map(|s| (*s, fixture(s))).collect();
    let r = judge_with(scenes, &Limits::default());
    let mut seen = std::collections::HashSet::new();
    for f in all(&r) {
        assert!(seen.insert(f.id.clone()), "duplicate id {}", f.id);
    }
}

// ---- review round 1 (I1, M1, M4, M7, M10) ----

use sync_labs_ui_check::{Capture, Config, Exception, judge, summary_text};

fn failing_rules(r: &Report) -> Vec<&str> {
    r.failures.iter().map(|f| f.rule.as_str()).collect()
}

fn assert_no_fixture_failures(r: &Report) {
    assert!(
        r.failures
            .iter()
            .all(|f| common::old_epoch_color(f, &common::fixtures())),
        "{:#?}",
        r.failures
    );
}

#[test]
fn i1_missing_accessibility_is_not_a_hidden_control_fail() {
    let tree = edit("painel", |v| {
        v.as_object_mut().unwrap().remove("accessibility");
    });
    let r = judge_one("painel", tree);
    assert_no_fixture_failures(&r);
    assert!(
        r.indeterminate.iter().any(|f| f.rule == "hidden-control"),
        "{:#?}",
        r.indeterminate
    );
}

#[test]
fn i1_empty_tree_is_not_green() {
    let r = judge_one("painel", edit("painel", |v| *v = json!({})));
    assert!(r.failures.is_empty());
    assert!(
        r.matrix.coverage_warning.is_some() || !r.indeterminate.is_empty(),
        "an empty tree measured nothing and said nothing"
    );
}

#[test]
fn i1_renamed_name_is_indeterminate_not_a_fail_per_control() {
    let tree = edit("painel", |v| {
        visit(&mut v["accessibility"], &mut |n| {
            if let Some(name) = n.as_object_mut().unwrap().remove("name") {
                n["label"] = name;
            }
        });
    });
    let r = judge_one("painel", tree);
    assert!(
        !failing_rules(&r).contains(&"unnamed-control"),
        "{:#?}",
        r.failures
    );
    assert!(r.indeterminate.iter().any(|f| f.rule == "unnamed-control"));
}

#[test]
fn i1_renamed_actions_do_not_pass_silently() {
    let tree = edit("painel", |v| {
        visit(&mut v["accessibility"], &mut |n| {
            if let Some(a) = n.as_object_mut().unwrap().remove("actions") {
                n["acts"] = a;
            }
        });
    });
    let r = judge_one("painel", tree);
    assert_no_fixture_failures(&r);
    assert!(r.indeterminate.iter().any(|f| f.rule == "target-size"));
}

#[test]
fn m1_measured_has_no_f32_noise() {
    let tree = edit("painel", |v| {
        a11y(v, "pn-chk-0")["bounds"] = json!([1204.0, 24.0, 20.1, 20.0]);
    });
    let r = judge_one("painel", tree);
    let f = r.failures.iter().find(|f| f.rule == "target-size").unwrap();
    assert_eq!(f.measured["w"], json!(20.1));
    assert!(!serde_json::to_string(&r).unwrap().contains("20.1000"));
    assert!(!summary_text(&r).contains("20.1000"));
}

#[test]
fn m4_capture_without_tree_is_not_green() {
    let mut c = common::capture("painel", fixture("painel"));
    c.tree = None;
    c.outcome.code = Some(1);
    c.outcome.stderr_tail = "boom".into();
    let r = judge(&[c], &Config::default(), &Limits::default(), common::meta());
    assert!(r.summary.blocking);
    assert_eq!(r.failures.len(), 1);
    assert_eq!(r.failures[0].rule, "app-crashed");
    assert!(r.failures[0].measured.to_string().contains("boom"));
}

fn path_exception(path: &str) -> Exception {
    Exception {
        rule: String::new(),
        scene: "painel".into(),
        key: None,
        path: Some(path.into()),
        reason: "test".into(),
    }
}

#[test]
fn m7_path_exception_matches_both_path_dialects() {
    let tree = || {
        edit("painel", |v| {
            a11y(v, "pn-sheet-close")
                .as_object_mut()
                .unwrap()
                .remove("name");
            visit(&mut v["accessibility"], &mut |n| {
                if let Some(c) = n.get_mut("children").and_then(|c| c.as_array_mut()) {
                    c.retain(|x| x["key"] != "pn-chk-0");
                }
            });
        })
    };
    let r = judge_one("painel", tree());
    let by = |rule: &str| r.failures.iter().find(|f| f.rule == rule).unwrap();
    let (a11y_path, element_path) = (
        by("unnamed-control").path.clone().unwrap(),
        by("hidden-control").path.clone().unwrap(),
    );
    assert_ne!(a11y_path, element_path);
    let mut config = Config::default();
    for (rule, p) in [
        ("unnamed-control", &a11y_path),
        ("hidden-control", &element_path),
    ] {
        let mut e = path_exception(p);
        e.rule = rule.into();
        config.exceptions.push(e);
    }
    let caps: Vec<Capture> = vec![common::capture("painel", tree())];
    let r = judge(&caps, &config, &Limits::default(), common::meta());
    assert_no_fixture_failures(&r);
    assert!(r.exceptions.iter().all(|e| e.matched == 1));
}

#[test]
fn m10_unstable_neighbour_does_not_block_the_free_circle() {
    let tree = edit("painel", |v| {
        a11y(v, "pn-chk-0")["bounds"] = json!([1204.0, 24.0, 20.0, 20.0]);
        for e in v["elements"].as_array_mut().unwrap() {
            if e["key"] == "pn-sheet-close" {
                e["moving"] = json!(true);
            }
        }
    });
    let r = judge_one("painel", tree);
    assert_eq!(count(&r, "target-size"), 0, "{:#?}", r.failures);
}
