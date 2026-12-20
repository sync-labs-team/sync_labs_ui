//! Whole-matrix runs against the fake app (tests/fake_app), copied to folders with a space in the name.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;
use sync_labs_ui_check::{
    Capture, Config, Context, Limits, ProcessOutcome, Report, Theme, parse_tree,
};
use sync_labs_ui_check_cli::app::{AppArgs, RunRequest, exit_code};
use sync_labs_ui_check_cli::matrix::CaptureSpec;
use sync_labs_ui_check_cli::process::{cargo_build, run_captured};
use sync_labs_ui_check_cli::run::{Capturer, Prepared, ProcessCapturer, run_matrix};

const OK_TREE: &str = r#"{"viewport":[1280,800],"scale":1,"elements":[],
 "accessibility":{"role":"window","bounds":[0,0,1280,800],"children":[
  {"role":"button","name":"Go","key":"go","bounds":[100,100,40,40],"actions":["click"]}]}}"#;

// "tiny" is 20x20 and touches "go" (40x40): one target-size failure with a rect.
const TOUCH_TREE: &str = r#"{"viewport":[1280,800],"scale":1,"elements":[],
 "accessibility":{"role":"window","bounds":[0,0,1280,800],"children":[
  {"role":"button","name":"Go","key":"go","bounds":[100,100,40,40],"actions":["click"]},
  {"role":"button","name":"Tiny","key":"tiny","bounds":[80,100,20,20],"actions":["click"]}]}}"#;

fn base() -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join("run tests")
}

fn write_png(path: &Path) {
    let file = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(file, 1280, 800);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .unwrap()
        .write_image_data(&vec![200u8; 1280 * 800 * 4])
        .unwrap();
}

fn plain_args(app: PathBuf) -> AppArgs {
    AppArgs {
        app,
        bin: None,
        example: None,
        package: None,
        config: None,
        locked: true,
    }
}

#[test]
fn visibility_sidecar_is_opt_in_pair_verified_and_never_stale() {
    use sync_labs_ui_check::Pass;
    use sync_labs_ui_check_cli::matrix::Width;
    let tree = r#"{"t":1,"viewport":[1280,800],"scale":1,"elements":[{"path":"root","role":"group","rect":[0,0,1280,800],"opacity":1}]}"#;
    let rig = Rig::new("trace-cache", tree, &[]);
    let trace = rig.assets.join("trace.jsonl");
    let raw = concat!(
        "{\"type\":\"header\",\"launch\":\"rune\",\"clock\":\"virtual\",\"units\":\"pt\",\"width\":1280,\"height\":800,\"scale\":1}\n",
        "{\"t\":1000,\"m\":[{\"id\":1,\"nm\":\"root\",\"role\":\"group\"}],\"e\":[[1,0,0,1280,800,1,0,0]]}\n"
    );
    std::fs::write(&trace, raw).unwrap();
    let spec = CaptureSpec {
        scene: Some("alpha".into()),
        theme: Theme::Dark,
        width: Width::Size(1280, 800),
        scale: 1,
        pass: Pass::Normal,
    };
    let mut c = rig.capturer(Duration::from_secs(10));
    c.extra_env
        .push(("FAKE_TRACE".into(), trace.display().to_string()));
    assert!(!c.capture(&spec).tree.unwrap().visibility_requested);
    assert_eq!(rig.log_lines().len(), 1);
    assert!(!rig.log_lines()[0].contains("--trace"));
    c = c.with_visibility_trace(true);
    let first = c.capture(&spec).tree.unwrap();
    assert!(first.visibility_requested);
    assert_eq!(first.elements[0].visible_rect, first.elements[0].rect);
    assert_eq!(rig.log_lines().len(), 2);
    assert!(rig.log_lines()[1].contains("--trace-all"));
    assert!(
        rig.out()
            .join("alpha-dark-1280x800.visibility.json")
            .is_file()
    );
    assert_eq!(
        c.capture(&spec).tree.unwrap().elements[0].visible_rect,
        first.elements[0].rect
    );
    assert_eq!(rig.log_lines().len(), 2); // valid triple cache hit
    let proof: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(rig.out().join("alpha-dark-1280x800.visibility.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(proof["inputs"]["png_sha256"].as_str().unwrap().len(), 64);
    c = c.with_visibility_trace(false);
    assert!(!c.capture(&spec).tree.unwrap().visibility_requested);
    assert_eq!(rig.log_lines().len(), 2);
    assert!(!rig.out().join("alpha-dark-1280x800.trace.jsonl").exists());
    assert!(
        !rig.out()
            .join("alpha-dark-1280x800.visibility.json")
            .exists()
    );
    c = c.with_visibility_trace(true);
    let cached_trace = std::fs::read_dir(rig.out().join("cache"))
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path().join("trace.jsonl"))
        .find(|p| p.is_file())
        .unwrap();
    // A valid PNG with different pixels is not the paired image from the capture.
    let cache_png = cached_trace.with_file_name("capture.png");
    let original_png = std::fs::read(&cache_png).unwrap();
    let mut encoder = png::Encoder::new(std::fs::File::create(&cache_png).unwrap(), 1280, 800);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&vec![199u8; 1280 * 800 * 4])
        .unwrap();
    assert_eq!(
        c.capture(&spec).tree.unwrap().elements[0].visible_rect,
        first.elements[0].rect
    );
    assert_eq!(rig.log_lines().len(), 3); // valid image but wrong digest is a miss
    assert_eq!(std::fs::read(&cache_png).unwrap(), original_png);
    std::fs::write(&cached_trace, raw.replace("1000", "999")).unwrap();
    assert_eq!(
        c.capture(&spec).tree.unwrap().elements[0].visible_rect,
        first.elements[0].rect
    );
    assert_eq!(rig.log_lines().len(), 4); // wrong-frame cache is a miss
    std::fs::remove_file(cached_trace).unwrap();
    std::fs::remove_file(&trace).unwrap(); // old app succeeds but omits the opt-in sidecar
    let missing = c.capture(&spec).tree.unwrap();
    assert!(missing.visibility_requested);
    assert_eq!(missing.elements[0].visible_rect, None);
    assert_eq!(rig.log_lines().len(), 5);
    assert!(!rig.out().join("alpha-dark-1280x800.trace.jsonl").exists());
    let proof: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(rig.out().join("alpha-dark-1280x800.visibility.json")).unwrap(),
    )
    .unwrap();
    assert!(proof["error"].is_string());

    // Even a valid pair must not grant N/A if the auditable result cannot be stored.
    std::fs::write(&trace, raw).unwrap();
    let proof_path = rig.out().join("alpha-dark-1280x800.visibility.json");
    c.extra_env
        .push(("FAKE_PROOF_BLOCK".into(), proof_path.display().to_string()));
    let blocked = c.capture(&spec).tree.unwrap();
    assert!(blocked.visibility_requested);
    assert_eq!(blocked.elements[0].visible_rect, None);
    assert!(proof_path.is_dir());
    assert_eq!(rig.log_lines().len(), 6);
}

#[test]
fn visibility_cleanup_failure_cannot_leave_old_proof_or_launch_with_stale_inputs() {
    use sync_labs_ui_check::Pass;
    use sync_labs_ui_check_cli::matrix::Width;
    let tree = r#"{"t":1,"viewport":[1280,800],"scale":1,"elements":[{"path":"root","role":"group","rect":[0,0,1280,800],"opacity":1}]}"#;
    let spec = CaptureSpec {
        scene: Some("alpha".into()),
        theme: Theme::Dark,
        width: Width::Size(1280, 800),
        scale: 1,
        pass: Pass::Normal,
    };
    for blocked in ["trace.jsonl", "png", "json"] {
        let rig = Rig::new(&format!("trace-cleanup-{blocked}"), tree, &[]);
        let out = rig.out();
        std::fs::create_dir_all(&out).unwrap();
        let old_proof = out.join("alpha-dark-1280x800.visibility.json");
        std::fs::write(&old_proof, b"{\"matched\":1}").unwrap();
        let obstructed = out.join(format!("alpha-dark-1280x800.{blocked}"));
        std::fs::create_dir(&obstructed).unwrap();
        let c = rig
            .capturer(Duration::from_secs(10))
            .with_visibility_trace(true);
        let capture = c.capture(&spec);
        assert!(
            !old_proof.exists(),
            "{blocked}: stale proof must be discarded"
        );
        assert_ne!(capture.outcome.code, Some(0), "{blocked}: cleanup failed");
        assert!(
            rig.log_lines().is_empty(),
            "{blocked}: process must not run after cleanup failure"
        );
    }
}

/// The fake app, built once per test binary (folder with a space in its name).
fn fake_exe() -> &'static PathBuf {
    static EXE: OnceLock<PathBuf> = OnceLock::new();
    EXE.get_or_init(|| {
        let dir = base().join("fake app build");
        let _ = std::fs::remove_dir_all(&dir);
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fake_app");
        std::fs::create_dir_all(dir.join("src")).unwrap();
        for f in ["Cargo.toml", "Cargo.lock", "src/main.rs"] {
            std::fs::copy(src.join(f), dir.join(f)).unwrap();
        }
        cargo_build(&plain_args(dir), None, &mut |c| run_captured(c, None)).unwrap()
    })
}

struct Rig {
    app: PathBuf,
    assets: PathBuf,
    env: Vec<(String, String)>,
}

impl Rig {
    fn new(name: &str, tree: &str, extra: &[(&str, &str)]) -> Rig {
        let app = base().join(format!("app {name}"));
        let assets = base().join(format!("assets {name}"));
        for d in [&app, &assets] {
            let _ = std::fs::remove_dir_all(d);
            std::fs::create_dir_all(d).unwrap();
        }
        std::fs::write(assets.join("tree.json"), tree).unwrap();
        write_png(&assets.join("shot.png"));
        let path = |f: &str| assets.join(f).display().to_string();
        let mut env = vec![
            ("FAKE_TREE".to_string(), path("tree.json")),
            ("FAKE_PNG".to_string(), path("shot.png")),
            ("FAKE_LOG".to_string(), path("log.txt")),
        ];
        env.extend(extra.iter().map(|(k, v)| (k.to_string(), v.to_string())));
        Rig { app, assets, env }
    }

    fn out(&self) -> PathBuf {
        self.app.join("target/ui-check")
    }

    fn log_lines(&self) -> Vec<String> {
        std::fs::read_to_string(self.assets.join("log.txt"))
            .unwrap_or_default()
            .lines()
            .map(String::from)
            .collect()
    }

    fn prepared(&self, scenes: &[&str]) -> Prepared {
        Prepared {
            app: plain_args(self.app.clone()),
            exe: fake_exe().clone(),
            scenes: scenes.iter().map(|s| s.to_string()).collect(),
            config: Config::default(),
            limits: Limits::default(),
            library_rev: None,
            warnings: vec![],
        }
    }

    fn capturer(&self, timeout: Duration) -> ProcessCapturer {
        let mut c = ProcessCapturer::new(fake_exe(), &self.out(), timeout).unwrap();
        c.extra_env = self.env.clone();
        c
    }

    fn run_with(&self, scenes: &[&str], req: &RunRequest, timeout: Duration) -> Report {
        let c = self.capturer(timeout);
        run_matrix(&self.prepared(scenes), req, &c, &|_, _| {}).unwrap()
    }

    fn run(&self, scenes: &[&str], req: &RunRequest) -> Report {
        self.run_with(scenes, req, Duration::from_secs(60))
    }
}

fn read_report(rig: &Rig) -> Report {
    serde_json::from_slice(&std::fs::read(rig.out().join("report.json")).unwrap()).unwrap()
}

fn dark() -> RunRequest {
    RunRequest {
        themes: Some(vec![Theme::Dark]),
        ..Default::default()
    }
}

#[test]
fn fake_app_runs_the_whole_matrix() {
    let rig = Rig::new("whole", OK_TREE, &[]);
    let report = rig.run(&["alpha", "beta"], &RunRequest::default());
    assert_eq!(report.matrix.captures, 6);
    assert_eq!(report.matrix.scenes, 2);
    assert_eq!(read_report(&rig), report);
    let log = rig.log_lines();
    assert_eq!(log.len(), 6);
    assert!(
        log.iter().all(|l| l.contains("RUNE_SYSTEM_FONTS=off")),
        "{log:?}"
    );
    assert!(rig.out().join("alpha-light-default.png").is_file());
    assert!(rig.out().join("beta-dark-default.json").is_file());
    assert!(rig.out().join("beta-dark-default-tab.json").is_file());
    assert_eq!(
        log.iter().filter(|line| line.contains("--script")).count(),
        2
    );
    assert_eq!(
        std::fs::read_to_string(rig.out().join("tab.json")).unwrap(),
        r#"[{"t":0.1,"type":"key","name":"Tab"}]"#
    );
    assert!(rig.out().join("summary.txt").is_file());
}

#[test]
fn second_run_hits_the_cache() {
    let rig = Rig::new("cache", OK_TREE, &[]);
    rig.run(&["alpha", "beta"], &RunRequest::default());
    assert_eq!(rig.log_lines().len(), 6);
    let again = rig.run(&["alpha", "beta"], &RunRequest::default());
    assert_eq!(rig.log_lines().len(), 6);
    assert_eq!(again.matrix.captures, 6);
    assert!(rig.out().join("alpha-dark-default.png").is_file());
}

#[test]
fn crashed_scene_is_app_crashed() {
    let rig = Rig::new("crash", OK_TREE, &[("FAKE_CRASH_SCENE", "beta")]);
    let report = rig.run(&["alpha", "beta"], &RunRequest::default());
    let crashed: Vec<_> = report
        .failures
        .iter()
        .filter(|f| f.rule == "app-crashed")
        .collect();
    assert_eq!(crashed.len(), 2, "{:#?}", report.failures);
    assert!(crashed.iter().all(|f| f.scene == "beta" && f.blocking));
    assert_eq!(exit_code(&Ok(report)), 1);
    assert!(rig.out().join("alpha-dark-default.png").is_file());
}

#[test]
fn hung_scene_times_out_and_the_rest_runs() {
    let rig = Rig::new("hang", OK_TREE, &[("FAKE_HANG_SCENE", "beta")]);
    let report = rig.run_with(&["alpha", "beta"], &dark(), Duration::from_secs(2));
    let hung: Vec<_> = report
        .failures
        .iter()
        .filter(|f| f.rule == "app-crashed")
        .collect();
    assert_eq!(hung.len(), 1, "{:#?}", report.failures);
    assert_eq!(hung[0].scene, "beta");
    assert_eq!(hung[0].measured["timed_out"], true);
    assert!(rig.out().join("alpha-dark-default.png").is_file());
}

#[test]
fn no_scenes_warns_coverage() {
    let rig = Rig::new("noscenes", OK_TREE, &[]);
    let report = rig.run(&[], &RunRequest::default());
    assert_eq!(report.matrix.captures, 3);
    let warning = report.matrix.coverage_warning.as_deref().unwrap();
    assert!(warning.contains("coverage: 1 state"), "{warning}");
    assert!(rig.out().join("initial-dark-default.png").is_file());
    assert!(!rig.log_lines().iter().any(|l| l.contains("--scene")));
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            files(&p, out);
        }
        out.push(p);
    }
}

#[test]
fn artifacts_stay_under_target_ui_check() {
    let rig = Rig::new("artifacts", TOUCH_TREE, &[]);
    let (mut before, mut after) = (vec![], vec![]);
    files(&rig.app, &mut before);
    rig.run(&["alpha"], &RunRequest::default());
    files(&rig.app, &mut after);
    let new: Vec<_> = after.iter().filter(|p| !before.contains(p)).collect();
    assert!(!new.is_empty());
    let allowed = rig.out();
    assert!(
        new.iter()
            .all(|p| p.starts_with(&allowed) || *p == &rig.app.join("target")),
        "{new:?}"
    );
    assert!(new.iter().any(|p| p.ends_with("report.json")));
}

#[test]
fn cache_ignores_failed_captures() {
    let rig = Rig::new(
        "nocache",
        OK_TREE,
        &[("FAKE_CRASH_SCENE", "beta"), ("FAKE_HANG_SCENE", "gamma")],
    );
    for _ in 0..2 {
        rig.run_with(&["alpha", "beta", "gamma"], &dark(), Duration::from_secs(2));
    }
    // run 1: alpha normal+Tab, beta and gamma fail; run 2: alpha from the cache, beta and gamma again
    assert_eq!(rig.log_lines().len(), 6, "{:?}", rig.log_lines());
    let entries = std::fs::read_dir(rig.out().join("cache")).unwrap().count();
    assert_eq!(entries, 2);
}

struct Fixed;
impl Capturer for Fixed {
    fn capture(&self, spec: &CaptureSpec) -> Capture {
        Capture {
            context: Context {
                scene: spec.scene_label().into(),
                theme: spec.theme,
                width: spec.width.label(),
                pass: spec.pass,
            },
            tree: Some(parse_tree(OK_TREE).unwrap()),
            image: None,
            outcome: ProcessOutcome {
                code: Some(0),
                timed_out: false,
                stderr_tail: String::new(),
            },
            png_path: None,
            tree_path: None,
            motion: None,
        }
    }
}

#[test]
fn prepared_warnings_reach_the_report() {
    let rig = Rig::new("warn", OK_TREE, &[]);
    let mut p = rig.prepared(&["alpha"]);
    p.warnings = vec!["rev not checked: local path dependency".into()];
    let report = run_matrix(&p, &RunRequest::default(), &Fixed, &|_, _| {}).unwrap();
    let cfg: Vec<_> = report
        .warnings
        .iter()
        .filter(|w| w.kind == "config")
        .collect();
    assert_eq!(cfg.len(), 1);
    assert_eq!(
        cfg[0].message.as_deref(),
        Some("rev not checked: local path dependency")
    );
    let summary = std::fs::read_to_string(rig.out().join("summary.txt")).unwrap();
    assert!(
        summary.contains("rev not checked: local path dependency"),
        "{summary}"
    );
    assert_eq!(report.summary.warnings, report.warnings.len());
}

#[test]
fn partial_matrix_does_not_call_unmeasured_exceptions_dead() {
    let rig = Rig::new("partial exceptions", OK_TREE, &[]);
    let mut p = rig.prepared(&["alpha", "beta"]);
    p.config = toml::from_str(
        r#"
        [matrix]
        widths = ["1280x800", "390x844"]
        [[exception]]
        rule = "unnamed-control"
        scene = "alpha"
        key = "unused"
        reason = "selected scene"
        [[exception]]
        rule = "unnamed-control"
        scene = "beta"
        key = "unused"
        reason = "unselected scene"
        [[exception]]
        rule = "unnamed-control"
        scene = "*"
        key = "unused"
        reason = "both scenes"
        [[exception]]
        rule = "unnamed-control"
        scene = "removed"
        key = "unused"
        reason = "removed scene"
    "#,
    )
    .unwrap();
    let dead = |report: &Report| {
        report
            .warnings
            .iter()
            .filter(|w| w.kind == "dead-exception")
            .map(|w| w.scene.clone().unwrap())
            .collect::<Vec<_>>()
    };
    let selected = RunRequest {
        scenes: Some(vec!["alpha".into()]),
        ..Default::default()
    };
    let report = run_matrix(&p, &selected, &Fixed, &|_, _| {}).unwrap();
    assert_eq!(dead(&report), ["alpha"]);
    assert_eq!(report.exceptions.len(), 4);
    assert_eq!(read_report(&rig), report);
    let report = run_matrix(&p, &dark(), &Fixed, &|_, _| {}).unwrap();
    assert!(dead(&report).is_empty());
    let width = RunRequest {
        widths: Some(vec!["390x844".into()]),
        ..Default::default()
    };
    let report = run_matrix(&p, &width, &Fixed, &|_, _| {}).unwrap();
    assert!(dead(&report).is_empty());
    let report = run_matrix(&p, &RunRequest::default(), &Fixed, &|_, _| {}).unwrap();
    assert_eq!(dead(&report), ["alpha", "beta", "*", "removed"]);
}

#[test]
fn light_only_matrix_discloses_missing_focus_and_motion_passes() {
    let rig = Rig::new("light coverage", OK_TREE, &[]);
    let report = rig.run(
        &["alpha"],
        &RunRequest {
            themes: Some(vec![Theme::Light]),
            ..Default::default()
        },
    );
    let coverage = report
        .matrix
        .coverage_warning
        .as_deref()
        .unwrap_or_default();
    assert!(
        coverage.contains("focus-visible") && coverage.contains("motion"),
        "{coverage}"
    );
    assert_eq!(report.matrix.captures, 1);
    assert_eq!(read_report(&rig), report);
    let report = rig.run(&["alpha"], &dark());
    assert!(
        !report
            .matrix
            .coverage_warning
            .as_deref()
            .unwrap_or_default()
            .contains("no dark")
    );
}

#[test]
fn declared_light_matrix_keeps_focus_and_motion_exceptions_unassessed() {
    let rig = Rig::new("declared light exceptions", OK_TREE, &[]);
    let mut p = rig.prepared(&["alpha"]);
    p.config = toml::from_str(
        r#"
        [matrix]
        themes = ["light"]
        [[exception]]
        rule = "focus-visible"
        scene = "alpha"
        key = "unused"
        reason = "focus"
        [[exception]]
        rule = "motion"
        scene = "alpha"
        key = "unused"
        reason = "motion"
        [[exception]]
        rule = "unnamed-control"
        scene = "alpha"
        key = "unused"
        reason = "normal capture"
    "#,
    )
    .unwrap();
    let report = run_matrix(&p, &RunRequest::default(), &Fixed, &|_, _| {}).unwrap();
    let dead: Vec<_> = report
        .warnings
        .iter()
        .filter(|w| w.kind == "dead-exception")
        .collect();
    assert_eq!(dead.len(), 1);
    assert!(
        dead[0]
            .message
            .as_deref()
            .unwrap()
            .contains("unnamed-control")
    );
    assert_eq!(report.exceptions.len(), 3);
    let coverage = report.matrix.coverage_warning.unwrap();
    assert!(coverage.contains("focus-visible") && coverage.contains("motion"));
}

#[test]
fn cache_hit_keeps_gpu() {
    let rig = Rig::new("gpu", OK_TREE, &[("FAKE_GPU", "X")]);
    let first = rig.run(&["alpha"], &RunRequest::default());
    assert_eq!(first.host.gpu.as_deref(), Some("X"));
    let n = rig.log_lines().len();
    let again = rig.run(&["alpha"], &RunRequest::default());
    assert_eq!(rig.log_lines().len(), n);
    assert_eq!(again.host.gpu.as_deref(), Some("X"));
}

const GATE_OUTPUT: &str = "jump             row-3/bubble                                 @12   moved 40 pt in one frame\n";

#[test]
fn gate_env_only_on_tab_reference_capture() {
    let rig = Rig::new("motion matrix", OK_TREE, &[("FAKE_MOTION", GATE_OUTPUT)]);
    let mut prepared = rig.prepared(&["alpha", "beta"]);
    prepared.config = toml::from_str("[matrix]\nwidths = [\"1280x800\", \"390x844\"]").unwrap();
    let report = run_matrix(
        &prepared,
        &RunRequest::default(),
        &rig.capturer(Duration::from_secs(60)),
        &|_, _| {},
    )
    .unwrap();
    assert_eq!(report.matrix.captures, 10);
    let log = rig.log_lines();
    let gate: Vec<_> = log
        .iter()
        .filter(|l| l.contains("RUNE_MOTION_GATE="))
        .collect();
    assert_eq!(gate.len(), 2, "{log:#?}");
    assert!(
        gate.iter()
            .all(|l| l.contains("--theme dark --size 1280x800") && !l.contains("--script")),
        "{gate:#?}"
    );
}

#[test]
fn motion_survives_cache_hit() {
    let rig = Rig::new("motion cache", OK_TREE, &[("FAKE_MOTION", GATE_OUTPUT)]);
    let first = rig.run(&["alpha"], &dark());
    let first_motion: Vec<_> = first
        .observing
        .iter()
        .filter(|f| f.rule == "motion")
        .collect();
    assert_eq!(first_motion.len(), 1, "{:#?}", first.observing);
    assert_eq!(first_motion[0].measured["frame"], 12);
    let log = rig.log_lines();
    let again = rig.run(&["alpha"], &dark());
    assert_eq!(rig.log_lines(), log);
    let cached_motion: Vec<_> = again
        .observing
        .iter()
        .filter(|f| f.rule == "motion")
        .collect();
    assert_eq!(cached_motion, first_motion);
    let motion_file = std::fs::read_dir(rig.out().join("cache"))
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path().join("motion.txt"))
        .find(|p| p.is_file())
        .expect("motion cached");
    assert_eq!(std::fs::read_to_string(&motion_file).unwrap(), GATE_OUTPUT);
    std::fs::remove_file(&motion_file).unwrap();
    let regenerated = rig.run(&["alpha"], &dark());
    assert_eq!(rig.log_lines().len(), log.len() + 1);
    assert_eq!(
        regenerated
            .observing
            .iter()
            .filter(|f| f.rule == "motion")
            .collect::<Vec<_>>(),
        first_motion
    );
}

#[test]
fn failure_crop_is_written_under_target() {
    let rig = Rig::new("crop", TOUCH_TREE, &[]);
    let report = rig.run(&["alpha"], &dark());
    let fail: Vec<_> = report
        .failures
        .iter()
        .filter(|f| f.rule == "target-size")
        .collect();
    assert_eq!(fail.len(), 1, "{:#?}", report.failures);
    let crop = fail[0].crop.clone().expect("crop path");
    assert_eq!(
        crop,
        "target/ui-check/alpha-dark-default/target-size-tiny.png"
    );
    let bytes = std::fs::read(rig.app.join(&crop)).unwrap();
    let img = sync_labs_ui_check::decode_png(&bytes).unwrap();
    assert!(img.width <= 512 && img.height <= 512);
    assert_eq!(
        fail[0].capture.as_deref(),
        Some("target/ui-check/alpha-dark-default.png")
    );
    assert_eq!(read_report(&rig), report);
}

#[test]
fn empty_scene_theme_or_width_lists_are_refused_not_green() {
    let rig = Rig::new("empty", OK_TREE, &[]);
    let p = rig.prepared(&["alpha", "beta"]);
    let c = rig.capturer(Duration::from_secs(60));
    for req in [
        RunRequest {
            scenes: Some(vec![]),
            ..Default::default()
        },
        RunRequest {
            themes: Some(vec![]),
            ..Default::default()
        },
        RunRequest {
            widths: Some(vec![]),
            ..Default::default()
        },
    ] {
        let r = run_matrix(&p, &req, &c, &|_, _| {});
        assert!(
            matches!(r, Err(sync_labs_ui_check_cli::app::Fatal::Usage(_))),
            "{req:?}: {r:?}"
        );
        assert_eq!(exit_code(&r), 2);
    }
    // `themes = []` in ui_check.toml is a configuration error, not zero captures
    let mut p = rig.prepared(&["alpha"]);
    p.config = serde_json::from_str(r#"{"matrix":{"themes":[]}}"#).unwrap();
    let r = run_matrix(&p, &RunRequest::default(), &c, &|_, _| {});
    assert!(
        matches!(r, Err(sync_labs_ui_check_cli::app::Fatal::Config(_))),
        "{r:?}"
    );
    assert!(rig.log_lines().is_empty(), "nothing may be captured");
}

#[test]
fn repeated_keys_get_their_own_crop_files() {
    let tree = r#"{"viewport":[1280,800],"scale":1,"elements":[],
 "accessibility":{"role":"window","bounds":[0,0,1280,800],"children":[
  {"role":"button","name":"Go","key":"go","bounds":[100,100,40,40],"actions":["click"]},
  {"role":"button","name":"A","key":"dup","bounds":[80,100,20,20],"actions":["click"]},
  {"role":"button","name":"B","key":"dup","bounds":[140,100,20,20],"actions":["click"]}]}}"#;
    let rig = Rig::new("dupcrop", tree, &[]);
    let report = rig.run(&["alpha"], &dark());
    let crops: Vec<_> = report
        .failures
        .iter()
        .filter(|f| f.rule == "target-size")
        .map(|f| f.crop.clone().expect("crop"))
        .collect();
    assert_eq!(crops.len(), 2, "{:#?}", report.failures);
    assert_ne!(crops[0], crops[1]);
    for c in &crops {
        assert!(rig.app.join(c).is_file(), "{c}");
    }
}

#[test]
fn corrupt_cache_entry_is_a_miss_not_a_hit() {
    let rig = Rig::new("badcache", OK_TREE, &[]);
    rig.run(&["alpha"], &dark());
    assert_eq!(rig.log_lines().len(), 2);
    let entry = std::fs::read_dir(rig.out().join("cache"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    std::fs::write(entry.join("capture.json"), b"{ truncated").unwrap();
    let again = rig.run(&["alpha"], &dark());
    assert_eq!(rig.log_lines().len(), 3, "the app must run again");
    assert!(
        again.failures.iter().all(|f| f.rule != "app-crashed"),
        "{:#?}",
        again.failures
    );
    std::fs::write(entry.join("capture.png"), b"not a png").unwrap();
    rig.run(&["alpha"], &dark());
    assert_eq!(rig.log_lines().len(), 4);
}

#[test]
fn warning_lines_cover_every_warning_of_the_report() {
    let rig = Rig::new("warnlines", OK_TREE, &[]);
    let mut p = rig.prepared(&["alpha"]);
    p.warnings = vec!["rev not checked: local path dependency".into()];
    let report = run_matrix(&p, &dark(), &Fixed, &|_, _| {}).unwrap();
    let lines = sync_labs_ui_check_cli::run::warning_lines(&report);
    assert!(
        lines.contains("warning: rev not checked: local path dependency"),
        "{lines}"
    );
    assert_eq!(lines.lines().count(), report.warnings.len());
}
