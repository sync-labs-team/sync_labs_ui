//! One run of the matrix: captures with a cache, the report and its artifacts under `target/ui-check/`.

use crate::app::{AppArgs, Fatal, RunRequest, check_rev, library_source, load_config};
use crate::matrix::{
    CaptureSpec, Matrix, derived_specs, effective_matrix, is_tab_reference, normal_specs,
    safe_name, write_atomic,
};
use crate::process::{Captured, cargo_build, is_no_adapter, list_scenes, run_captured};
use sha2::{Digest, Sha256};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use sync_labs_ui_check::{
    AppInfo, AppliedException, Capture, CheckerInfo, Config, Context, HostInfo, Limits, Meta, Pass,
    ProcessOutcome, Report, Theme, Tree, Warning, crop_bounds, decode_png, enrich_visibility,
    glob_match, judge_with_exception_scope, parse_tree, summary_text,
};

pub const CAPTURE_TIMEOUT: Duration = Duration::from_secs(60);
const TAB_SCRIPT: &str = r#"[{"t":0.1,"type":"key","name":"Tab"}]"#;

pub trait Capturer {
    fn capture(&self, spec: &CaptureSpec) -> Capture;
    /// The dark normal reference includes the optional motion-gate output.
    fn capture_with_motion(&self, spec: &CaptureSpec) -> Capture {
        self.capture(spec)
    }
    /// The adapter line the app printed, when any capture (or a cache entry) had it.
    fn gpu(&self) -> Option<String> {
        None
    }
}

pub struct ProcessCapturer {
    pub exe: PathBuf,
    pub exe_hash: String,
    pub out_dir: PathBuf,
    pub timeout: Duration,
    /// Extra variables for the app (tests drive the fake app with them); part of the cache key.
    pub extra_env: Vec<(String, String)>,
    visibility_trace: bool,
    gpu: Mutex<Option<String>>,
}

fn read_trace(path: &Path) -> io::Result<String> {
    let max = sync_labs_ui_check::visibility::MAX_TRACE_BYTES;
    let mut text = String::new();
    std::fs::File::open(path)?
        .take(max as u64 + 1)
        .read_to_string(&mut text)?;
    if text.len() > max {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "trace exceeds byte limit",
        ));
    }
    Ok(text)
}

fn remove_if_present(path: &Path) -> io::Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

fn trace_inputs(png: &[u8], tree: &[u8], trace: &str) -> serde_json::Value {
    let hash = |bytes: &[u8]| hex(&Sha256::digest(bytes));
    serde_json::json!({"png_sha256":hash(png), "tree_sha256":hash(tree), "trace_sha256":hash(trace.as_bytes())})
}

fn trace_image_matches(tree: &Tree, image: &sync_labs_ui_check::Image) -> bool {
    let (Some([w, h]), Some(scale)) = (tree.viewport, tree.scale) else {
        return false;
    };
    [w, h, scale].iter().all(|v| v.is_finite() && *v > 0.0)
        && (f64::from(w) * f64::from(scale)).round() == f64::from(image.width)
        && (f64::from(h) * f64::from(scale)).round() == f64::from(image.height)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// `rune: GPU "<name>" (wgpu; <backend>` on stderr.
fn gpu_name(stderr: &str) -> Option<String> {
    let line = stderr.lines().find(|l| l.starts_with("rune: GPU \""))?;
    let rest = &line["rune: GPU \"".len()..];
    Some(rest[..rest.find('"')?].to_string())
}

fn tail(stderr: &str) -> String {
    let lines: Vec<&str> = stderr.lines().collect();
    lines[lines.len().saturating_sub(40)..].join("\n")
}

impl ProcessCapturer {
    pub fn new(exe: &Path, out_dir: &Path, timeout: Duration) -> io::Result<Self> {
        Ok(Self {
            exe: exe.to_path_buf(),
            exe_hash: hex(&Sha256::digest(std::fs::read(exe)?)),
            out_dir: out_dir.to_path_buf(),
            timeout,
            extra_env: Vec::new(),
            visibility_trace: false,
            gpu: Mutex::new(None),
        })
    }

    pub fn with_visibility_trace(mut self, enabled: bool) -> Self {
        self.visibility_trace = enabled;
        self
    }

    fn note_gpu(&self, gpu: Option<String>) {
        let mut slot = self.gpu.lock().unwrap();
        if slot.is_none() {
            *slot = gpu;
        }
    }

    /// Hash of the executable, the args without the output paths, and the environment.
    fn cache_dir(&self, spec: &CaptureSpec, with_motion: bool) -> PathBuf {
        let mut h = Sha256::new();
        h.update(self.exe_hash.as_bytes());
        for a in spec.args(Path::new(""), Path::new(""), None) {
            h.update(a.to_string_lossy().as_bytes());
            h.update([0]);
        }
        if spec.pass == Pass::Tab {
            // The fixed script content belongs in the key; the artifact location does not.
            h.update(b"--script\0");
            h.update(TAB_SCRIPT.as_bytes());
        }
        let mut env: Vec<(String, String)> = spec
            .env()
            .into_iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .chain(self.extra_env.iter().cloned())
            .filter(|(k, _)| k != "RUNE_MOTION_GATE")
            .collect();
        env.sort();
        for (k, v) in env {
            h.update(format!("{k}={v}\0"));
        }
        if with_motion {
            h.update(b"RUNE_MOTION_GATE=enabled\0");
        }
        if self.visibility_trace {
            h.update(b"visibility_trace=v2\0");
        }
        self.out_dir.join("cache").join(&hex(&h.finalize())[..16])
    }

    fn capture_inner(&self, spec: &CaptureSpec, with_motion: bool) -> Capture {
        let stem = spec.stem();
        let (png, json) = (
            self.out_dir.join(format!("{stem}.png")),
            self.out_dir.join(format!("{stem}.json")),
        );
        let motion_file = self.out_dir.join(format!("{stem}.motion.txt"));
        let trace_file = self.out_dir.join(format!("{stem}.trace.jsonl"));
        let visibility_file = self.out_dir.join(format!("{stem}.visibility.json"));
        let _ = std::fs::remove_file(&motion_file);
        let context = Context {
            scene: spec.scene_label().to_string(),
            theme: spec.theme,
            width: spec.width.label(),
            pass: spec.pass,
        };
        let _ = std::fs::create_dir_all(&self.out_dir);
        let cache = self.cache_dir(spec, with_motion);
        let (cpng, cjson) = (cache.join("capture.png"), cache.join("capture.json"));
        let cmotion = cache.join("motion.txt");
        let ctrace = cache.join("trace.jsonl");
        let cinputs = cache.join("visibility-inputs.json");
        // Even a later legacy capture must not leave a previous proof alongside its output.
        // Try every cleanup independently, beginning with the previous derived proof.
        let proof_ready = remove_if_present(&visibility_file);
        let trace_ready = remove_if_present(&trace_file);
        let mut sidecar_ready = proof_ready.and(trace_ready);
        if self.visibility_trace {
            let png_ready = remove_if_present(&png);
            let tree_ready = remove_if_present(&json);
            sidecar_ready = sidecar_ready.and(png_ready).and(tree_ready);
        }
        let cleanup_ok = sidecar_ready.is_ok();
        let valid_cached_trace = || {
            let Ok(text) = std::fs::read_to_string(&cjson) else {
                return false;
            };
            let Ok(mut tree) = parse_tree(&text) else {
                return false;
            };
            let Ok(raw) = read_trace(&ctrace) else {
                return false;
            };
            let Ok(pixels) = std::fs::read(&cpng) else {
                return false;
            };
            if !decode_png(&pixels).is_ok_and(|image| trace_image_matches(&tree, &image)) {
                return false;
            }
            let Ok(expected) = std::fs::read(&cinputs).and_then(|b| {
                serde_json::from_slice::<serde_json::Value>(&b).map_err(io::Error::other)
            }) else {
                return false;
            };
            if expected != trace_inputs(&pixels, text.as_bytes(), &raw) {
                return false;
            }
            enrich_visibility(&mut tree, &raw).is_ok()
        };
        // a truncated or corrupt entry is a miss: the app runs again and rewrites it
        let hit = cpng.is_file()
            && cjson.is_file()
            && std::fs::read(&cpng).is_ok_and(|b| decode_png(&b).is_ok())
            && std::fs::read_to_string(&cjson).is_ok_and(|t| parse_tree(&t).is_ok())
            && (!with_motion || std::fs::read_to_string(&cmotion).is_ok())
            && sidecar_ready.is_ok()
            && (!self.visibility_trace || valid_cached_trace());
        let (outcome, gpu) = if hit {
            let mut copied = std::fs::copy(&cpng, &png).and_then(|_| std::fs::copy(&cjson, &json));
            if with_motion {
                copied = copied.and_then(|_| std::fs::copy(&cmotion, &motion_file));
            }
            if self.visibility_trace {
                copied = copied.and_then(|_| std::fs::copy(&ctrace, &trace_file));
            }
            let gpu = std::fs::read_to_string(cache.join("gpu.txt")).ok();
            (
                ProcessOutcome {
                    code: copied.is_ok().then_some(0),
                    timed_out: false,
                    stderr_tail: copied.err().map(|e| e.to_string()).unwrap_or_default(),
                },
                gpu,
            )
        } else {
            // a stale file from an earlier run must not pass for this capture
            if !self.visibility_trace {
                let _ = std::fs::remove_file(&png);
                let _ = std::fs::remove_file(&json);
            }
            let mut cmd = Command::new(&self.exe);
            let script = (spec.pass == Pass::Tab).then(|| self.out_dir.join("tab.json"));
            cmd.args(spec.args(&png, &json, script.as_deref()));
            if self.visibility_trace {
                cmd.arg("--trace").arg(&trace_file).arg("--trace-all");
            }
            cmd.envs(spec.env());
            cmd.envs(self.extra_env.iter().map(|(k, v)| (k, v)));
            cmd.env_remove("RUNE_MOTION_GATE");
            if with_motion {
                cmd.env("RUNE_MOTION_GATE", &motion_file);
            }
            let prepared = sidecar_ready.and_then(|_| {
                script
                    .as_ref()
                    .map_or(Ok(()), |p| write_atomic(p, TAB_SCRIPT.as_bytes()))
            });
            match prepared.and_then(|()| run_captured(&mut cmd, Some(self.timeout))) {
                Ok(Captured {
                    code,
                    stderr,
                    timed_out,
                    ..
                }) => {
                    let stderr = String::from_utf8_lossy(&stderr);
                    (
                        ProcessOutcome {
                            code,
                            timed_out,
                            stderr_tail: tail(&stderr),
                        },
                        gpu_name(&stderr),
                    )
                }
                Err(e) => (
                    ProcessOutcome {
                        code: None,
                        timed_out: false,
                        stderr_tail: format!("cannot run {}: {e}", self.exe.display()),
                    },
                    None,
                ),
            }
        };
        self.note_gpu(gpu.clone());
        let json_bytes = (!self.visibility_trace || cleanup_ok)
            .then(|| std::fs::read(&json).ok())
            .flatten();
        let png_bytes = (!self.visibility_trace || cleanup_ok)
            .then(|| std::fs::read(&png).ok())
            .flatten();
        let mut tree = json_bytes
            .as_deref()
            .and_then(|b| parse_tree(&String::from_utf8_lossy(b)).ok());
        let image = png_bytes.as_deref().and_then(|b| decode_png(b).ok());
        let motion = if with_motion {
            std::fs::read_to_string(&motion_file).ok()
        } else {
            None
        };
        let clean = outcome.code == Some(0) && !outcome.timed_out;
        let mut raw_trace = None;
        let mut inputs = None;
        if self.visibility_trace {
            if let Some(t) = &mut tree {
                t.visibility_requested = true;
            }
            let proof = if clean
                && tree
                    .as_ref()
                    .zip(image.as_ref())
                    .is_some_and(|(t, i)| trace_image_matches(t, i))
                && json_bytes
                    .as_deref()
                    .is_some_and(|b| std::str::from_utf8(b).is_ok())
            {
                match (tree.as_mut(), read_trace(&trace_file)) {
                    (Some(t), Ok(raw)) => match enrich_visibility(t, &raw) {
                        Ok(proof) => {
                            let digests = trace_inputs(
                                png_bytes.as_deref().unwrap_or_default(),
                                json_bytes.as_deref().unwrap_or_default(),
                                &raw,
                            );
                            let result = serde_json::to_value(proof).ok().map(|mut v| {
                                v["inputs"] = digests.clone();
                                v
                            });
                            inputs = Some(digests);
                            raw_trace = Some(raw);
                            result
                        }
                        Err(e) => Some(serde_json::json!({"error":e})),
                    },
                    _ => Some(
                        serde_json::json!({"error":"missing or unreadable same-frame trace/tree"}),
                    ),
                }
            } else {
                Some(
                    serde_json::json!({"error":"capture did not complete with valid PNG and UTF-8 tree"}),
                )
            };
            let persisted = cleanup_ok
                && proof.as_ref().is_some_and(|proof| {
                    serde_json::to_vec_pretty(proof)
                        .is_ok_and(|bytes| write_atomic(&visibility_file, &bytes).is_ok())
                });
            if !persisted {
                // N/A decisions must have an auditable proof. If this artifact cannot be
                // persisted, do not keep an in-memory success that the report cannot trace.
                if let Some(tree) = &mut tree {
                    for e in &mut tree.elements {
                        e.visible_rect = None;
                    }
                }
                raw_trace = None;
                inputs = None;
            }
        }
        if !hit
            && clean
            && tree.is_some()
            && image.is_some()
            && (!with_motion || motion.is_some())
            && (!self.visibility_trace || raw_trace.is_some())
        {
            // json last: a half-written entry has no json and is a miss
            let _ = std::fs::create_dir_all(&cache);
            // Do not retain an old completion marker if a replacement is interrupted.
            let cache_ready = remove_if_present(&cjson).is_ok();
            if let Some(g) = &gpu {
                let _ = write_atomic(&cache.join("gpu.txt"), g.as_bytes());
            }
            let motion_ok = motion
                .as_ref()
                .is_none_or(|s| write_atomic(&cmotion, s.as_bytes()).is_ok());
            let trace_ok = raw_trace
                .as_ref()
                .is_none_or(|s| write_atomic(&ctrace, s.as_bytes()).is_ok());
            let inputs_ok = inputs.as_ref().is_none_or(|v| {
                serde_json::to_vec(v).is_ok_and(|bytes| write_atomic(&cinputs, &bytes).is_ok())
            });
            if cache_ready
                && trace_ok
                && inputs_ok
                && motion_ok
                && write_atomic(&cpng, png_bytes.as_deref().unwrap_or_default()).is_ok()
            {
                let _ = write_atomic(&cjson, json_bytes.as_deref().unwrap_or_default());
            }
        }
        Capture {
            context,
            png_path: png_bytes.is_some().then(|| png.display().to_string()),
            tree_path: json_bytes.is_some().then(|| json.display().to_string()),
            tree,
            image,
            outcome,
            motion,
        }
    }
}

impl Capturer for ProcessCapturer {
    fn capture(&self, spec: &CaptureSpec) -> Capture {
        self.capture_inner(spec, false)
    }
    fn capture_with_motion(&self, spec: &CaptureSpec) -> Capture {
        self.capture_inner(spec, true)
    }
    fn gpu(&self) -> Option<String> {
        self.gpu.lock().unwrap().clone()
    }
}

pub struct Prepared {
    pub app: AppArgs,
    pub exe: PathBuf,
    pub scenes: Vec<String>,
    pub config: Config,
    pub limits: Limits,
    pub library_rev: Option<String>,
    pub warnings: Vec<String>,
}

/// Config, rev check, build and scene list.
pub fn prepare(app: &AppArgs, deadline: Option<Instant>) -> Result<Prepared, Fatal> {
    let config_path = app
        .config
        .clone()
        .unwrap_or_else(|| app.app.join("ui_check.toml"));
    let (config, limits) = load_config(&config_path)?;
    let lock_path = app.app.join("Cargo.lock");
    let lock = std::fs::read_to_string(&lock_path)
        .map_err(|e| Fatal::Config(format!("{}: {e}", lock_path.display())))?;
    let source = library_source(&lock);
    let own = Some(env!("SYNC_LABS_UI_CHECK_REV")).filter(|r| !r.is_empty());
    let warnings: Vec<String> = check_rev(own, &source)?.into_iter().collect();
    let library_rev = match source {
        crate::app::LibrarySource::Git(r) => Some(r),
        _ => None,
    };
    let exe = cargo_build(app, deadline, &mut |c| run_captured(c, None))?;
    let scenes = list_scenes(&exe)?;
    Ok(Prepared {
        app: app.clone(),
        exe,
        scenes,
        config,
        limits,
        library_rev,
        warnings,
    })
}

/// Path relative to the app folder, with `/`; the report never carries machine paths.
fn rel(base: &Path, p: &Path) -> String {
    p.strip_prefix(base)
        .unwrap_or(p)
        .display()
        .to_string()
        .replace('\\', "/")
}

/// One line per warning of the report: the CLI prints them on stderr and `summary.txt` keeps them.
pub fn warning_lines(report: &Report) -> String {
    report
        .warnings
        .iter()
        .map(|w| {
            format!(
                "warning: {}
",
                w.message.as_deref().unwrap_or(&w.kind)
            )
        })
        .collect()
}

fn io_err(e: io::Error) -> Fatal {
    Fatal::Io(e.to_string())
}

// An unmatched exception may still be live on an omitted matrix slice.
fn exception_assessed(exception: &AppliedException, matrix: &Matrix, declared: &Matrix) -> bool {
    if !matrix.themes.contains(&Theme::Dark)
        && matches!(exception.rule.as_str(), "focus-visible" | "motion")
    {
        return false;
    }
    let dimensions_complete = declared.themes.iter().all(|t| matrix.themes.contains(t))
        && declared.widths.iter().all(|w| matrix.widths.contains(w));
    if !dimensions_complete {
        return false;
    }
    let scenes_complete = declared.scenes.iter().all(|s| matrix.scenes.contains(s));
    if scenes_complete {
        return true;
    }
    let matching: Vec<_> = declared
        .scenes
        .iter()
        .filter(|scene| glob_match(&exception.scene, scene.as_deref().unwrap_or("initial")))
        .collect();
    !matching.is_empty() && matching.iter().all(|scene| matrix.scenes.contains(scene))
}

fn qualify_matrix_coverage(report: &mut Report, matrix: &Matrix) {
    if !matrix.themes.contains(&Theme::Dark) {
        let warning = report
            .matrix
            .coverage_warning
            .get_or_insert_with(String::new);
        if !warning.is_empty() {
            warning.push_str("; ");
        }
        warning.push_str("no dark capture: focus-visible Tab and motion-gate passes omitted");
    }
}

pub fn run_matrix(
    p: &Prepared,
    req: &RunRequest,
    capturer: &dyn Capturer,
    progress: &dyn Fn(usize, usize),
) -> Result<Report, Fatal> {
    let start = Instant::now();
    let matrix = effective_matrix(p.scenes.clone(), &p.config, req)?;
    let declared = effective_matrix(p.scenes.clone(), &p.config, &RunRequest::default())?;
    let mut specs = normal_specs(&matrix);
    let mut caps: Vec<Capture> = Vec::new();
    let mut total = specs.len();
    for spec in &specs {
        caps.push(if is_tab_reference(&matrix, spec) {
            capturer.capture_with_motion(spec)
        } else {
            capturer.capture(spec)
        });
        progress(caps.len(), total);
    }
    // the derived passes read the normal trees; lend them out and put them back
    let pairs: Vec<(CaptureSpec, Option<Tree>)> = specs
        .iter()
        .cloned()
        .zip(caps.iter_mut().map(|c| c.tree.take()))
        .collect();
    let derived = derived_specs(&matrix, &pairs);
    for (c, (_, tree)) in caps.iter_mut().zip(pairs) {
        c.tree = tree;
    }
    total += derived.len();
    for spec in derived {
        caps.push(capturer.capture(&spec));
        specs.push(spec);
        progress(caps.len(), total);
    }
    if let Some(c) = caps.iter().find(|c| is_no_adapter(&c.outcome.stderr_tail)) {
        return Err(Fatal::NoAdapter {
            hint: format!(
                "no GPU adapter ({}): run on a host with a GPU or install a software Vulkan driver such as lavapipe",
                c.outcome.stderr_tail.lines().next().unwrap_or("")
            ),
        });
    }
    let base = &p.app.app;
    let out_dir = base.join("target/ui-check");
    for c in &mut caps {
        c.png_path = c.png_path.take().map(|x| rel(base, Path::new(&x)));
        c.tree_path = c.tree_path.take().map(|x| rel(base, Path::new(&x)));
    }
    let meta = Meta {
        checker: CheckerInfo {
            rev: Some(env!("SYNC_LABS_UI_CHECK_REV").to_string()).filter(|r| !r.is_empty()),
            rune_rev: Some(env!("SYNC_LABS_UI_RUNE_REV").to_string()).filter(|r| !r.is_empty()),
        },
        app: AppInfo {
            path: base.display().to_string(),
            library_rev: p.library_rev.clone(),
            exe: rel(base, &p.exe),
        },
        host: HostInfo {
            os: std::env::consts::OS.into(),
            gpu: capturer.gpu(),
        },
        seconds: start.elapsed().as_secs(),
        status: "done".into(),
        scenes_declared: !p.scenes.is_empty(),
    };
    let mut report = judge_with_exception_scope(&caps, &p.config, &p.limits, meta, |exception| {
        exception_assessed(exception, &matrix, &declared)
    });
    qualify_matrix_coverage(&mut report, &matrix);
    for message in &p.warnings {
        report.warnings.push(Warning {
            kind: "config".into(),
            scene: None,
            theme: None,
            width: None,
            count: None,
            message: Some(message.clone()),
        });
    }
    report.summary.warnings = report.warnings.len();
    std::fs::create_dir_all(&out_dir).map_err(io_err)?;
    for f in &mut report.failures {
        let Some(rect) = f.rect else { continue };
        let found = specs.iter().zip(&caps).find(|(_, c)| {
            c.context.scene == f.scene
                && c.context.theme == f.theme
                && c.context.width == f.width
                && c.context.pass == f.pass
        });
        let Some((spec, cap)) = found else { continue };
        let Some(img) = &cap.image else { continue };
        let Some(r) = crop_bounds(img, rect, f32::from(spec.scale), 8.0, 512) else {
            continue;
        };
        // the id is unique in the report (`make_ids_unique`), the key is not: repeated keys must not share a crop
        let who = &f.id[f.make_id("").len()..];
        let dir = out_dir.join(spec.stem());
        std::fs::create_dir_all(&dir).map_err(io_err)?;
        let file = dir.join(format!("{}-{}.png", safe_name(&f.rule), safe_name(who)));
        write_atomic(&file, &img.crop_png(r)).map_err(io_err)?;
        f.crop = Some(rel(base, &file));
    }
    let json = serde_json::to_vec_pretty(&report).map_err(|e| Fatal::Io(e.to_string()))?;
    write_atomic(&out_dir.join("report.json"), &json).map_err(io_err)?;
    let summary = format!("{}{}\n", warning_lines(&report), summary_text(&report));
    write_atomic(&out_dir.join("summary.txt"), summary.as_bytes()).map_err(io_err)?;
    Ok(report)
}
