//! Self-test of the judge against the real shell (slow: builds Rune examples, needs a GPU adapter).
//! Run with: CARGO_BUILD_JOBS=1 cargo test -p sync_labs_ui_check_cli --locked --test self_test -- --ignored --test-threads=1

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

/// Runs the judge on the workspace; returns exit code and parsed `report.json`.
fn judge(test: &str, extra: &[&str]) -> (i32, Value) {
    let ws = workspace();
    // A leftover report from an earlier run must never be mistaken for this one.
    let path = ws.join("target/ui-check/report.json");
    let _ = std::fs::remove_file(&path);
    let out = Command::new(env!("CARGO_BIN_EXE_sync_labs_ui_check"))
        .arg("run")
        .arg("--app")
        .arg(&ws)
        .args(extra)
        .arg("--locked")
        .output()
        .unwrap();
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "no report at {}: {e}\n{}",
            path.display(),
            String::from_utf8_lossy(&out.stderr)
        )
    });
    if let Ok(dir) = std::env::var("UI_CHECK_REPORT_DIR") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(Path::new(&dir).join(format!("{test}.json")), &text).unwrap();
    }
    (
        out.status.code().unwrap_or(-1),
        serde_json::from_str(&text).unwrap(),
    )
}

fn ids(report: &Value, list: &str) -> Vec<String> {
    report[list]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["id"].as_str().unwrap().to_string())
        .collect()
}

#[test]
#[ignore]
fn bad_example_fails_exactly_on_planted_defects() {
    let config = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/ui_check_bad.toml");
    let (code, report) = judge(
        "bad_example_fails_exactly_on_planted_defects",
        &[
            "--example",
            "ui_check_bad",
            "-p",
            "sync_labs_ui_rune",
            "--config",
            config.to_str().unwrap(),
        ],
    );
    let failures = ids(&report, "failures");
    let observing = ids(&report, "observing");
    let blocking = [
        "target-size:ruim:dark:1280x800:normal:bad-small",
        "unnamed-control:ruim:dark:1280x800:normal:bad-unnamed",
        "glass-opaque:ruim:dark:1280x800:reduced-transparency:bad-glass",
    ];
    let watched = ["text-contrast:ruim:dark:1280x800:normal:bad-text"];
    for id in blocking {
        assert_eq!(
            failures.iter().filter(|f| *f == id).count(),
            1,
            "{id} in {failures:?}"
        );
    }
    for id in watched {
        assert_eq!(
            observing.iter().filter(|f| *f == id).count(),
            1,
            "{id} in {observing:?}"
        );
    }
    assert_eq!(
        failures.len(),
        blocking.len(),
        "unexpected failures: {failures:?}"
    );
    assert_eq!(code, 1);
}

#[test]
#[ignore]
fn vitrine_passes_with_zero_blocking() {
    let (code, report) = judge(
        "vitrine_passes_with_zero_blocking",
        &["--example", "vitrine", "-p", "sync_labs_ui_rune"],
    );
    let failures = ids(&report, "failures");
    assert!(failures.is_empty(), "failures: {failures:?}");
    // Dead exceptions hide progress on the backlog.
    let dead_exceptions: Vec<_> = report["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|w| w["kind"] == "dead-exception")
        .map(|w| w["message"].as_str().unwrap())
        .collect();
    assert!(
        dead_exceptions.is_empty(),
        "dead exceptions: {dead_exceptions:?}"
    );
    assert_eq!(code, 0);
}
