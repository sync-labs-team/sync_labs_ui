mod common;

use common::*;
use sync_labs_ui_check::{Capture, Config, Limits, Report, glob_match, judge, summary_text};

fn cfg(text: &str) -> Config {
    toml::from_str(text).unwrap()
}

fn all_scenes(config: &Config, meta_scenes_declared: bool) -> Report {
    let captures: Vec<Capture> = SCENES.iter().map(|s| capture(s, fixture(s))).collect();
    let mut m = meta();
    m.scenes_declared = meta_scenes_declared;
    judge(&captures, config, &Limits::default(), m)
}

const KIT: &str = r#"
[[exception]]
rule = "off-token-color"
scene = "kit"
key = "*"
reason = "the kit scene shows raw rune_kit colours on purpose"

[[exception]]
rule = "unnamed-control"
scene = "kit"
key = "kit-checkbox"
reason = "raw rune_kit checkbox shown on purpose"
"#;

#[test]
fn kit_exceptions_clear_off_token_and_unnamed_checkbox() {
    let r = all_scenes(&cfg(KIT), true);
    let rest: Vec<_> = r
        .failures
        .iter()
        .filter(|f| !old_epoch_color(f, &common::fixtures()))
        .collect();
    assert!(!rest.iter().any(|f| f.blocking));
    assert!(rest.is_empty(), "{rest:?}");
    assert_eq!(r.exceptions[0].matched, 5);
    assert!(r.exceptions[0].wildcard);
    assert_eq!(r.exceptions[1].matched, 1);
    assert!(!r.exceptions[1].wildcard);
    assert_eq!(r.summary.exceptions_applied, 6);
    assert!(summary_text(&r).starts_with("WILDCARD off-token-color in kit"));
}

#[test]
fn without_exceptions_the_kit_fails() {
    let r = all_scenes(&Config::default(), true);
    let rest: Vec<_> = r
        .failures
        .iter()
        .filter(|f| !old_epoch_color(f, &common::fixtures()))
        .collect();
    assert_eq!(rest.len(), 6);
    assert!(
        rest.iter()
            .any(|f| { f.blocking && f.scene == "kit" && f.rule == "off-token-color" })
    );
    assert!(rest.iter().any(|f| {
        f.blocking
            && f.scene == "kit"
            && f.rule == "unnamed-control"
            && f.key.as_deref() == Some("kit-checkbox")
    }));
    assert!(rest.iter().any(|f| f.blocking));
    assert!(r.summary.blocking);
}

#[test]
fn exception_without_reason_is_a_config_error() {
    let c = cfg(
        "[[exception]]\nrule = \"unnamed-control\"\nscene = \"kit\"\nkey = \"a\"\nreason = \"  \"\n",
    );
    assert!(c.validate().is_err());
}

#[test]
fn enabled_false_is_a_config_error() {
    assert!(toml::from_str::<Config>("[thresholds]\nenabled = false\n").is_err());
    let unknown = "[[exception]]\nrule = \"a\"\nscene = \"k\"\nkey = \"a\"\nreason = \"r\"\nenabled = false\n";
    assert!(toml::from_str::<Config>(unknown).is_err());
}

#[test]
fn threshold_below_floor_is_a_config_error() {
    assert!(cfg("[thresholds]\ntarget_size = 20\n").validate().is_err());
}

#[test]
fn threshold_can_rise() {
    let l = cfg("[thresholds]\ntarget_size = 44\n").validate().unwrap();
    assert_eq!(l, Limits { target_size: 44.0 });
    assert_eq!(Config::default().validate().unwrap(), Limits::default());
}

#[test]
fn key_and_path_together_is_a_config_error() {
    let both = "[[exception]]\nrule = \"unnamed-control\"\nscene = \"kit\"\nkey = \"a\"\npath = \"b\"\nreason = \"r\"\n";
    assert!(cfg(both).validate().is_err());
    let none = "[[exception]]\nrule = \"unnamed-control\"\nscene = \"kit\"\nreason = \"r\"\n";
    assert!(cfg(none).validate().is_err());
}

#[test]
fn unknown_rule_and_bad_width_are_config_errors() {
    let rule = "[[exception]]\nrule = \"nope\"\nscene = \"kit\"\nkey = \"a\"\nreason = \"r\"\n";
    assert!(cfg(rule).validate().is_err());
    assert!(cfg("[matrix]\nwidths = [\"wide\"]\n").validate().is_err());
    assert!(
        cfg("[matrix]\nwidths = [\"1280x800\"]\n")
            .validate()
            .is_ok()
    );
}

#[test]
fn dead_exception_becomes_warning() {
    let text = "[[exception]]\nrule = \"unnamed-control\"\nscene = \"nao-existe\"\nkey = \"a\"\nreason = \"r\"\n";
    let r = all_scenes(&cfg(text), true);
    assert!(r.warnings.iter().any(|w| w.kind == "dead-exception"));
    assert_eq!(r.exceptions[0].matched, 0);
}

#[test]
fn glob_rules() {
    assert!(glob_match("painel*", "painel-paleta"));
    assert!(!glob_match("*", "kit-root/kit"));
    assert!(glob_match("kit-root/kit/**", "kit-root/kit/a/b"));
    assert!(!glob_match("painel", "painel-erro"));
}

#[test]
fn coverage_warnings() {
    let r = all_scenes(&Config::default(), false);
    assert!(
        r.matrix
            .coverage_warning
            .unwrap()
            .starts_with("coverage: 1 state")
    );
    // a button without bounds: target-size is only indeterminate in this scene
    let t = edit("campos", |v| {
        let mut n = 0;
        visit(&mut v["accessibility"], &mut |a| {
            if a["actions"].to_string().contains("click") {
                a.as_object_mut().unwrap().remove("bounds");
                n += 1;
            }
        });
        assert!(n > 0);
    });
    let r = judge_one("campos", t);
    assert!(
        r.matrix
            .coverage_warning
            .unwrap()
            .contains("low coverage: campos")
    );
    assert!(
        all_scenes(&Config::default(), true)
            .matrix
            .coverage_warning
            .is_none()
    );
}

#[test]
fn non_finite_threshold_is_a_config_error() {
    for v in ["nan", "inf", "-inf", "0", "-5"] {
        let c = cfg(&format!("[thresholds]\ntarget_size = {v}\n"));
        assert!(c.validate().is_err(), "target_size = {v}");
    }
}

#[test]
fn degenerate_widths_are_config_errors() {
    for w in ["0x0", "0x800", "1280x0", "+5x+5", "-5x5", "1280x", "x800"] {
        let c = cfg(&format!("[matrix]\nwidths = [\"{w}\"]\n"));
        assert!(c.validate().is_err(), "width {w}");
    }
}

#[test]
fn wildcard_path_matches_every_path() {
    let text = "[[exception]]\nrule = \"unnamed-control\"\nscene = \"kit\"\npath = \"*\"\nreason = \"r\"\n";
    let r = all_scenes(&cfg(text), true);
    assert_eq!(r.exceptions[0].matched, 1);
    assert!(r.exceptions[0].wildcard);
    assert!(r.warnings.iter().all(|w| w.kind != "dead-exception"));
}

#[test]
fn overlapping_exceptions_do_not_count_twice() {
    let text = format!(
        "{KIT}\n[[exception]]\nrule = \"unnamed-control\"\nscene = \"kit\"\nkey = \"kit-*\"\nreason = \"r\"\n"
    );
    let r = all_scenes(&cfg(&text), true);
    assert_eq!(r.summary.exceptions_applied, 6);
    assert_eq!(r.exceptions[2].matched, 0);
}
