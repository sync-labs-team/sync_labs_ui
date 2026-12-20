//! Stdio MCP for an app selected by the local caller at startup. Tool arguments only narrow its matrix.

use crate::app::{AppArgs, Fatal, RunRequest, ViewRequest};
use crate::matrix::{CaptureSpec, Matrix, Width, effective_matrix};
use crate::run::{CAPTURE_TIMEOUT, Capturer, ProcessCapturer, prepare, run_matrix};
use base64::{Engine, prelude::BASE64_STANDARD};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock};
use rmcp::{Json, ServiceExt, schemars, tool, tool_router};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use sync_labs_ui_check::{Pass, Report, Theme, outline, summary_text};

pub const CALL_BUDGET: Duration = Duration::from_secs(240);

pub enum CallOutcome<T = Report> {
    Done(Box<T>),
    /// A result from another call, with its age at the start of this call.
    Resumed(Box<T>, Duration),
    InProgress {
        done: usize,
        total: usize,
    },
    Failed(Fatal),
}

struct Progress<T> {
    done: usize,
    total: usize,
    result: Option<Result<T, Fatal>>,
}

impl<T> Default for Progress<T> {
    fn default() -> Self {
        Self {
            done: 0,
            total: 0,
            result: None,
        }
    }
}

struct Job<K, V> {
    req: K,
    started: Instant,
    progress: Mutex<Progress<V>>,
    changed: Condvar,
}

type ActiveJob<K, V> = Option<Arc<Job<K, V>>>;

// shortcut: retain the four latest uncollected results; use explicit persisted job IDs if clients need more.
const RETAINED_RESULTS: usize = 4;

struct Jobs<K, V> {
    active: ActiveJob<K, V>,
    retained: VecDeque<Arc<Job<K, V>>>,
}

/// One worker, with a bounded FIFO of completed results awaiting a retry. Delivery consumes a result.
#[derive(Clone)]
pub struct JobSlot<K = RunRequest, V = Report> {
    current: Arc<Mutex<Jobs<K, V>>>,
}

impl<K, V> Default for JobSlot<K, V> {
    fn default() -> Self {
        Self {
            current: Arc::new(Mutex::new(Jobs {
                active: None,
                retained: VecDeque::new(),
            })),
        }
    }
}

impl<K, V> JobSlot<K, V>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    V: Clone + Send + 'static,
{
    pub fn call(
        &self,
        req: K,
        budget: Duration,
        start: impl FnOnce(&dyn Fn(usize, usize)) -> Result<V, Fatal> + Send + 'static,
    ) -> CallOutcome<V> {
        let began = Instant::now();
        let (job, launch) = {
            let mut current = self.current.lock().unwrap();
            if let Some(job) = current.retained.iter().find(|job| job.req == req) {
                (Arc::clone(job), false)
            } else {
                match current.active.as_ref() {
                    Some(job)
                        if job.req == req || job.progress.lock().unwrap().result.is_none() =>
                    {
                        (Arc::clone(job), false)
                    }
                    _ => {
                        if let Some(previous) = current.active.take() {
                            if current.retained.len() == RETAINED_RESULTS {
                                current.retained.pop_front();
                            }
                            current.retained.push_back(previous);
                        }
                        let job = Arc::new(Job {
                            req: req.clone(),
                            started: Instant::now(),
                            progress: Mutex::new(Progress::default()),
                            changed: Condvar::new(),
                        });
                        current.active = Some(Arc::clone(&job));
                        (job, true)
                    }
                }
            }
        };
        if launch {
            let worker = Arc::clone(&job);
            let spawned = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                std::thread::spawn(move || {
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        start(&|done, total| {
                            let mut progress = worker.progress.lock().unwrap();
                            progress.done = done;
                            progress.total = total;
                        })
                    }))
                    .unwrap_or_else(|_| {
                        Err(Fatal::Io("UI check worker stopped unexpectedly".into()))
                    });
                    worker.progress.lock().unwrap().result = Some(result);
                    worker.changed.notify_all();
                })
            }));
            if spawned.is_err() {
                job.progress.lock().unwrap().result =
                    Some(Err(Fatal::Io("could not start UI check worker".into())));
                job.changed.notify_all();
            }
        }
        let now = job.progress.lock().unwrap();
        let (state, _) = job
            .changed
            .wait_timeout_while(now, budget.saturating_sub(began.elapsed()), |s| {
                s.result.is_none()
            })
            .unwrap();
        let result = if job.req == req {
            state.result.clone()
        } else {
            None
        };
        let (done, total) = (state.done, state.total);
        drop(state);
        if let Some(result) = result {
            let mut current = self.current.lock().unwrap();
            if current
                .active
                .as_ref()
                .is_some_and(|j| Arc::ptr_eq(j, &job))
            {
                current.active = None;
            }
            // It may have been moved to retained while this caller was reading the result.
            current.retained.retain(|j| !Arc::ptr_eq(j, &job));
            match result {
                Ok(r) if launch => CallOutcome::Done(Box::new(r)),
                Ok(r) => {
                    CallOutcome::Resumed(Box::new(r), began.saturating_duration_since(job.started))
                }
                Err(e) => CallOutcome::Failed(e),
            }
        } else {
            CallOutcome::InProgress { done, total }
        }
    }
}

#[derive(Clone, Serialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct MatrixOut {
    scenes: Vec<String>,
    themes: Vec<String>,
    widths: Vec<String>,
}

impl From<Matrix> for MatrixOut {
    fn from(m: Matrix) -> Self {
        Self {
            scenes: m
                .scenes
                .into_iter()
                .map(|s| s.unwrap_or_else(|| "initial".into()))
                .collect(),
            themes: m.themes.iter().map(|t| t.as_str().to_owned()).collect(),
            widths: m.widths.iter().map(Width::label).collect(),
        }
    }
}

#[derive(Clone, Serialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct ScenesOut {
    scenes: Vec<String>,
    matrix: MatrixOut,
    rev: Option<String>,
    warnings: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    resumed: Option<ResumeInfo>,
}

#[derive(Clone, Serialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct ResumeInfo {
    started_seconds_before_call: u64,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
struct CheckArgs {
    scenes: Option<Vec<String>>,
    themes: Option<Vec<String>>,
    widths: Option<Vec<String>>,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
struct ViewArgs {
    scene: String,
    theme: Option<String>,
    width: Option<String>,
    scale: Option<u8>,
    image: Option<bool>,
}

fn theme(text: &str) -> Result<Theme, Fatal> {
    match text {
        "light" => Ok(Theme::Light),
        "dark" => Ok(Theme::Dark),
        _ => Err(Fatal::NotInMatrix {
            asked: text.into(),
            valid: vec!["light".into(), "dark".into()],
        }),
    }
}

impl TryFrom<CheckArgs> for RunRequest {
    type Error = Fatal;

    fn try_from(args: CheckArgs) -> Result<Self, Fatal> {
        Ok(Self {
            scenes: args.scenes,
            themes: args
                .themes
                .map(|ts| ts.iter().map(|t| theme(t)).collect())
                .transpose()?,
            widths: args.widths,
        })
    }
}

#[derive(Clone)]
pub struct ViewOut {
    pub outline: String,
    pub png_path: String,
    png: Option<Vec<u8>>,
}

/// Capture one allowed normal scene; both CLI and MCP use the same path, validation and cache.
pub fn view(app: &AppArgs, req: &ViewRequest, image: bool) -> Result<ViewOut, Fatal> {
    if !matches!(req.scale, 1 | 2) {
        return Err(Fatal::Usage("scale must be 1 or 2".into()));
    }
    let p = prepare(app, None)?;
    let matrix = effective_matrix(
        p.scenes,
        &p.config,
        &RunRequest {
            scenes: Some(vec![req.scene.clone()]),
            themes: req.theme.map(|t| vec![t]),
            widths: req.width.clone().map(|w| vec![w]),
        },
    )?;
    let spec = CaptureSpec {
        scene: matrix.scenes[0].clone(),
        theme: matrix.themes[0],
        width: matrix.widths[0].clone(),
        scale: req.scale,
        pass: Pass::Normal,
    };
    let out = app.app.join("target/ui-check");
    let capturer = ProcessCapturer::new(&p.exe, &out, CAPTURE_TIMEOUT)
        .map_err(|e| Fatal::Io(e.to_string()))?
        .with_visibility_trace(p.config.visibility_trace);
    let capture = capturer.capture(&spec);
    if capture.outcome.code != Some(0) || capture.outcome.timed_out {
        return Err(Fatal::Io(format!(
            "scene capture failed: {}",
            capture.outcome.stderr_tail
        )));
    }
    let tree = capture
        .tree
        .ok_or_else(|| Fatal::Io("scene did not produce a valid tree".into()))?;
    if capture.image.is_none() {
        return Err(Fatal::Io("scene did not produce a valid PNG".into()));
    }
    let png_file = out.join(format!("{}.png", spec.stem()));
    let png = image
        .then(|| std::fs::read(&png_file))
        .transpose()
        .map_err(|e| Fatal::Io(e.to_string()))?;
    Ok(ViewOut {
        outline: outline(&tree),
        png_path: png_file
            .strip_prefix(&app.app)
            .unwrap_or(&png_file)
            .display()
            .to_string()
            .replace('\\', "/"),
        png,
    })
}

fn error(e: impl std::fmt::Display) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(e.to_string())])
}

#[derive(Clone)]
struct JudgeServer {
    app: AppArgs,
    // All tools share one worker because they may build the same app and write the same captures.
    slot: JobSlot<ToolRequest, ToolOutput>,
}

#[derive(Clone, PartialEq)]
enum ToolRequest {
    Scenes,
    Check(RunRequest),
    View(ViewRequest, bool),
}

#[derive(Clone)]
enum ToolOutput {
    Scenes(ScenesOut),
    Check(Box<Report>),
    View(ViewOut),
}

impl JudgeServer {
    async fn execute(&self, req: ToolRequest) -> Result<CallOutcome<ToolOutput>, String> {
        let app = self.app.clone();
        let slot = self.slot.clone();
        tokio::task::spawn_blocking(move || {
            let work = req.clone();
            slot.call(req, CALL_BUDGET, move |progress| match work {
                ToolRequest::Scenes => {
                    let p = prepare(&app, None)?;
                    let matrix: MatrixOut =
                        effective_matrix(p.scenes, &p.config, &RunRequest::default())?.into();
                    Ok(ToolOutput::Scenes(ScenesOut {
                        scenes: matrix.scenes.clone(),
                        matrix,
                        rev: p.library_rev,
                        warnings: p.warnings,
                        resumed: None,
                    }))
                }
                ToolRequest::Check(req) => {
                    let p = prepare(&app, None)?;
                    let capturer = ProcessCapturer::new(
                        &p.exe,
                        &app.app.join("target/ui-check"),
                        CAPTURE_TIMEOUT,
                    )
                    .map_err(|e| Fatal::Io(e.to_string()))?
                    .with_visibility_trace(p.config.visibility_trace);
                    run_matrix(&p, &req, &capturer, progress)
                        .map(|r| ToolOutput::Check(Box::new(r)))
                }
                ToolRequest::View(req, image) => view(&app, &req, image).map(ToolOutput::View),
            })
        })
        .await
        .map_err(|e| e.to_string())
    }
}

fn check_result(report: &Report, resumed: Option<Duration>) -> CallToolResult {
    let mut value = match serde_json::to_value(report) {
        Ok(value) => value,
        Err(e) => return error(e),
    };
    let mut text = summary_text(report);
    if let Some(age) = resumed {
        let seconds = age.as_secs();
        value["resumed"] = json!({"started_seconds_before_call": seconds});
        text = format!(
            "resumed: this report comes from a run that started {seconds} s before this call; changes made since are not in it; if the code changed since, call check again for a fresh run\n{text}"
        );
    }
    let mut result = CallToolResult::structured(value);
    result.content = vec![ContentBlock::text(text)];
    result
}

fn view_result(out: ViewOut, resumed: Option<Duration>) -> CallToolResult {
    let mut text = format!("{}\nPNG: {}", out.outline, out.png_path);
    if let Some(age) = resumed {
        let seconds = age.as_secs();
        text = format!(
            "resumed: this render comes from a run that started {seconds} s before this call; changes made since are not in it; if the code changed since, call view again for a fresh render\n{text}"
        );
    }
    let mut content = vec![ContentBlock::text(text)];
    if let Some(png) = out.png {
        content.push(ContentBlock::image(
            BASE64_STANDARD.encode(png),
            "image/png",
        ));
    }
    CallToolResult::success(content)
}

fn progress_text(tool: &str, done: usize, total: usize) -> String {
    format!(
        "status: in_progress; {done}/{total} captures; the active UI check is still running; call {tool} again"
    )
}

fn scenes_result(outcome: CallOutcome<ToolOutput>) -> Result<Json<ScenesOut>, String> {
    let (out, resumed) = match outcome {
        CallOutcome::Done(out) => (out, None),
        CallOutcome::Resumed(out, age) => (out, Some(age)),
        CallOutcome::InProgress { done, total } => {
            return Err(progress_text("scenes", done, total));
        }
        CallOutcome::Failed(e) => return Err(e.to_string()),
    };
    let ToolOutput::Scenes(mut scenes) = *out else {
        return Err("unexpected tool response".into());
    };
    if let Some(age) = resumed {
        let seconds = age.as_secs();
        scenes.resumed = Some(ResumeInfo {
            started_seconds_before_call: seconds,
        });
        scenes.warnings.push(format!(
            "resumed: this scene list comes from a run that started {seconds} s before this call; changes made since are not in it; if the code changed since, call scenes again for a fresh list"
        ));
    }
    Ok(Json(scenes))
}

#[tool_router(server_handler)]
impl JudgeServer {
    #[tool(
        description = "List the app's declared scenes, effective matrix, pinned rev and configuration warnings"
    )]
    async fn scenes(&self) -> Result<Json<ScenesOut>, String> {
        scenes_result(self.execute(ToolRequest::Scenes).await?)
    }

    #[tool(
        description = "Check the declared matrix or an allowed subset; repeat a check that reports in_progress"
    )]
    async fn check(&self, Parameters(args): Parameters<CheckArgs>) -> CallToolResult {
        let req: RunRequest = match args.try_into() {
            Ok(req) => req,
            Err(e) => return error(e),
        };
        let result = self.execute(ToolRequest::Check(req)).await;
        match result {
            Ok(CallOutcome::Done(out)) => match *out {
                ToolOutput::Check(report) => check_result(&report, None),
                _ => error("unexpected tool response"),
            },
            Ok(CallOutcome::Resumed(out, age)) => match *out {
                ToolOutput::Check(report) => check_result(&report, Some(age)),
                _ => error("unexpected tool response"),
            },
            Ok(CallOutcome::InProgress { done, total }) => CallToolResult::structured(json!({
                "status": "in_progress", "done": done, "total": total, "message": "call check again"
            })),
            Ok(CallOutcome::Failed(e)) => error(e),
            Err(e) => error(e),
        }
    }

    #[tool(
        description = "View one declared scene as accessibility outline and PNG; optionally omit the image block"
    )]
    async fn view(&self, Parameters(args): Parameters<ViewArgs>) -> CallToolResult {
        let theme = match args.theme.as_deref().map(theme).transpose() {
            Ok(t) => t,
            Err(e) => return error(e),
        };
        let req = ViewRequest {
            scene: args.scene,
            theme,
            width: args.width,
            scale: args.scale.unwrap_or(1),
        };
        let image = args.image.unwrap_or(true);
        let result = self.execute(ToolRequest::View(req, image)).await;
        match result {
            Ok(CallOutcome::Done(out)) => match *out {
                ToolOutput::View(out) => view_result(out, None),
                _ => error("unexpected tool response"),
            },
            Ok(CallOutcome::Resumed(out, age)) => match *out {
                ToolOutput::View(out) => view_result(out, Some(age)),
                _ => error("unexpected tool response"),
            },
            Ok(CallOutcome::InProgress { done, total }) => {
                CallToolResult::success(vec![ContentBlock::text(progress_text(
                    "view", done, total,
                ))])
            }
            Ok(CallOutcome::Failed(e)) => error(e),
            Err(e) => error(e),
        }
    }
}

pub fn serve(app: AppArgs) -> Result<(), Fatal> {
    let runtime = tokio::runtime::Runtime::new().map_err(|e| Fatal::Io(e.to_string()))?;
    runtime.block_on(async move {
        let server = JudgeServer {
            app,
            slot: JobSlot::default(),
        };
        let running = server
            .serve(rmcp::transport::stdio())
            .await
            .map_err(|e| Fatal::Io(e.to_string()))?;
        running
            .waiting()
            .await
            .map_err(|e| Fatal::Io(e.to_string()))?;
        Ok(())
    })
}

#[cfg(test)]
mod budget_tests {
    use super::*;
    use std::sync::mpsc;
    use sync_labs_ui_check::{AppInfo, CheckerInfo, Config, HostInfo, Meta, judge};

    fn report(seconds: u64) -> Report {
        let cfg = Config::default();
        judge(
            &[],
            &cfg,
            &cfg.validate().unwrap(),
            Meta {
                checker: CheckerInfo {
                    rev: None,
                    rune_rev: None,
                },
                app: AppInfo {
                    path: ".".into(),
                    library_rev: None,
                    exe: "synthetic".into(),
                },
                host: HostInfo {
                    os: "test".into(),
                    gpu: None,
                },
                seconds,
                status: "done".into(),
                scenes_declared: true,
            },
        )
    }

    #[test]
    fn check_result_marks_resumed_reports_only() {
        let report = report(7);
        let resumed = check_result(&report, Some(Duration::from_secs(5)));
        assert_eq!(
            resumed.structured_content.as_ref().unwrap()["resumed"]["started_seconds_before_call"],
            json!(5)
        );
        let content = serde_json::to_value(&resumed.content).unwrap();
        let text = content[0]["text"].as_str().unwrap();
        assert!(text.starts_with("resumed:"));
        assert!(text.contains("if the code changed since"));
        let fresh = check_result(&report, None);
        assert!(
            fresh
                .structured_content
                .as_ref()
                .unwrap()
                .get("resumed")
                .is_none()
        );
    }

    #[test]
    fn view_resume_guidance_is_conditional() {
        let result = view_result(
            ViewOut {
                outline: "outline".into(),
                png_path: "tree.png".into(),
                png: None,
            },
            Some(Duration::from_secs(5)),
        );
        let content = serde_json::to_value(result.content).unwrap();
        let text = content[0]["text"].as_str().unwrap();
        assert!(text.contains("if the code changed since"));
    }

    #[test]
    fn scenes_and_view_wait_within_one_budget_and_resume_without_duplicate_work() {
        let slot: JobSlot<ToolRequest, ToolOutput> = JobSlot::default();
        let (release, blocked) = mpsc::channel();
        let budget = Duration::from_millis(40);
        let scene = ToolRequest::Scenes;
        let view = ToolRequest::View(
            ViewRequest {
                scene: "alpha".into(),
                theme: None,
                width: None,
                scale: 1,
            },
            true,
        );
        let start = Instant::now();
        assert!(matches!(
            slot.call(scene.clone(), budget, move |_| {
                blocked.recv().unwrap();
                Ok(ToolOutput::Scenes(ScenesOut {
                    scenes: vec![],
                    matrix: MatrixOut {
                        scenes: vec![],
                        themes: vec![],
                        widths: vec![],
                    },
                    rev: None,
                    warnings: vec![],
                    resumed: None,
                }))
            }),
            CallOutcome::InProgress { .. }
        ));
        assert!(start.elapsed() < Duration::from_secs(2));
        let start = Instant::now();
        assert!(matches!(
            slot.call(view, budget, |_| panic!("view duplicated active work")),
            CallOutcome::InProgress { .. }
        ));
        assert!(start.elapsed() < Duration::from_secs(2));
        release.send(()).unwrap();
        let outcome = slot.call(scene, Duration::from_secs(2), |_| {
            panic!("scenes restarted rather than resuming")
        });
        assert!(matches!(&outcome, CallOutcome::Resumed(_, _)));
        let Json(result) = scenes_result(outcome).unwrap();
        let value = serde_json::to_value(result).unwrap();
        assert!(value["resumed"]["started_seconds_before_call"].is_u64());
        assert!(
            value["warnings"][0]
                .as_str()
                .unwrap()
                .contains("if the code changed since")
        );
        let fresh = slot.call(ToolRequest::Scenes, Duration::from_secs(2), |_| {
            Ok(ToolOutput::Scenes(ScenesOut {
                scenes: vec![],
                matrix: MatrixOut {
                    scenes: vec![],
                    themes: vec![],
                    widths: vec![],
                },
                rev: None,
                warnings: vec![],
                resumed: None,
            }))
        });
        let Json(result) = scenes_result(fresh).unwrap();
        let value = serde_json::to_value(result).unwrap();
        assert!(value.get("resumed").is_none());
        assert_eq!(value["warnings"], json!([]));
    }
}
