//! Child processes of the judge: the only place that spawns one. Builds the app through the sync_gate queue.

use crate::app::{AppArgs, Fatal};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub struct Captured {
    pub code: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub timed_out: bool,
}

fn drain(mut pipe: impl Read + Send + 'static) -> mpsc::Receiver<Vec<u8>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = pipe.read_to_end(&mut buf);
        let _ = tx.send(buf);
    });
    rx
}

/// Longest gap between two polls that still counts as running time. A longer one means this
/// process was frozen with its child (a job manager suspends the whole process tree), so it
/// must not count toward the capture's timeout.
const FROZEN_GAP: Duration = Duration::from_secs(2);

/// Running time after one more poll `gap` apart.
fn running_time(spent: Duration, gap: Duration) -> Duration {
    if gap > FROZEN_GAP { spent } else { spent + gap }
}

/// Runs `cmd` with null stdin and both outputs drained while it runs (a full pipe would stall it).
pub fn run_captured(cmd: &mut Command, timeout: Option<Duration>) -> io::Result<Captured> {
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let out = drain(child.stdout.take().expect("piped"));
    let err = drain(child.stderr.take().expect("piped"));
    let (mut spent, mut last) = (Duration::ZERO, Instant::now());
    let (mut code, mut timed_out) = (None, false);
    loop {
        if let Some(status) = child.try_wait()? {
            code = status.code();
            break;
        }
        let now = Instant::now();
        spent = running_time(spent, now - last);
        last = now;
        if timeout.is_some_and(|t| spent >= t) {
            let _ = child.kill();
            let _ = child.wait();
            timed_out = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    // shortcut: a grandchild (rustc) can keep the pipes open after the kill on Windows; give up on the
    // output after 2 s and leave the reader threads behind, upgrade if partial output matters.
    let grace = Duration::from_secs(2);
    Ok(Captured {
        code,
        stdout: out.recv_timeout(grace).unwrap_or_default(),
        stderr: err.recv_timeout(grace).unwrap_or_default(),
        timed_out,
    })
}

pub fn parse_ticket(output: &str) -> Option<u64> {
    output.lines().find_map(|l| {
        l.trim()
            .strip_prefix("queued: ticket ")?
            .trim()
            .parse()
            .ok()
    })
}

/// `inherited` is the judge's own `CARGO_BUILD_JOBS`; the caller passes it so a test can pass `None`.
fn with_jobs(cmd: &mut Command, inherited: Option<std::ffi::OsString>) -> &mut Command {
    if inherited.is_none() {
        cmd.env("CARGO_BUILD_JOBS", "1");
    }
    cmd
}

fn build_command(app: &AppArgs, jobs: Option<std::ffi::OsString>) -> Command {
    let mut cmd = Command::new("cargo");
    cmd.arg("build");
    if let Some(b) = &app.bin {
        cmd.args(["--bin", b]);
    }
    if let Some(e) = &app.example {
        cmd.args(["--example", e]);
    }
    if let Some(p) = &app.package {
        cmd.args(["-p", p]);
    }
    if app.locked {
        cmd.arg("--locked");
    }
    cmd.arg("--message-format=json-render-diagnostics")
        .current_dir(&app.app);
    with_jobs(&mut cmd, jobs);
    cmd
}

fn executable(app: &AppArgs, stdout: &str) -> Option<PathBuf> {
    let wanted = app.bin.as_ref().or(app.example.as_ref());
    let mut found = None;
    for v in stdout
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
    {
        if v["reason"] != "compiler-artifact" {
            continue;
        }
        let Some(exe) = v["executable"].as_str() else {
            continue;
        };
        if wanted.is_none_or(|w| v["target"]["name"] == w.as_str()) {
            found = Some(PathBuf::from(exe));
        }
    }
    found
}

fn tail(stderr: &[u8]) -> String {
    let text = String::from_utf8_lossy(stderr);
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(40)..].join("\n")
}

fn build_failure(msg: &str) -> Fatal {
    Fatal::Build {
        stderr_tail: msg.into(),
    }
}

/// Builds the app. Exit 75 means the sync_gate queued the build: wait for the ticket, never rerun it.
pub fn cargo_build(
    app: &AppArgs,
    deadline: Option<Instant>,
    exec: &mut dyn FnMut(&mut Command) -> io::Result<Captured>,
) -> Result<PathBuf, Fatal> {
    build_with_jobs(app, deadline, std::env::var_os("CARGO_BUILD_JOBS"), exec)
}

fn build_with_jobs(
    app: &AppArgs,
    deadline: Option<Instant>,
    jobs: Option<std::ffi::OsString>,
    exec: &mut dyn FnMut(&mut Command) -> io::Result<Captured>,
) -> Result<PathBuf, Fatal> {
    let mut waiting: Option<u64> = None;
    loop {
        if deadline.is_some_and(|d| Instant::now() >= d) {
            return Err(build_failure(
                "the build did not finish before the deadline",
            ));
        }
        let mut cmd = match waiting {
            Some(n) => {
                let mut c = Command::new("sync_gate");
                c.args(["wait", &n.to_string()]);
                with_jobs(&mut c, jobs.clone());
                c
            }
            None => build_command(app, jobs.clone()),
        };
        let out = exec(&mut cmd)
            .map_err(|e| Fatal::Io(format!("cannot run {:?}: {e}", cmd.get_program())))?;
        if out.timed_out {
            return Err(build_failure("the build timed out"));
        }
        match out.code {
            Some(0) => {
                let stdout = String::from_utf8_lossy(&out.stdout);
                return executable(app, &stdout)
                    .ok_or_else(|| build_failure("cargo built but reported no executable"));
            }
            Some(75) => {
                // the ticket is on stderr; with json output stdout is cargo's, so look there second
                waiting = parse_ticket(&String::from_utf8_lossy(&out.stderr))
                    .or_else(|| parse_ticket(&String::from_utf8_lossy(&out.stdout)));
            }
            _ => {
                return Err(Fatal::Build {
                    stderr_tail: tail(&out.stderr),
                });
            }
        }
    }
}

pub fn list_scenes(exe: &Path) -> Result<Vec<String>, Fatal> {
    let mut cmd = Command::new(exe);
    cmd.arg("--list-scenes");
    let out = run_captured(&mut cmd, Some(Duration::from_secs(30)))
        .map_err(|e| Fatal::Io(format!("cannot run {}: {e}", exe.display())))?;
    if out.code != Some(0) {
        return Err(Fatal::Io(format!(
            "--list-scenes failed: {}",
            tail(&out.stderr)
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| l.trim_end_matches('\r').trim().to_string())
        .filter(|l| !l.is_empty())
        .collect())
}

/// The stable prefix of the wgpu "no adapter" failure (F0 laudo); the rest of the line comes from wgpu.
pub fn is_no_adapter(stderr: &str) -> bool {
    stderr.lines().any(|l| l.starts_with("no GPU adapter:"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[test]
    fn a_frozen_gap_does_not_count_toward_the_timeout() {
        let spent = Duration::from_secs(10);
        assert_eq!(running_time(spent, Duration::from_secs(99)), spent);
    }

    #[test]
    fn normal_poll_steps_count_toward_the_timeout() {
        let spent = Duration::from_secs(10);
        let step = Duration::from_millis(20);
        assert_eq!(running_time(spent, step), spent + step);
        assert_eq!(running_time(spent, FROZEN_GAP), spent + FROZEN_GAP);
    }

    #[test]
    fn a_freeze_mid_capture_does_not_time_out_but_a_real_hang_still_does() {
        let step = Duration::from_millis(20);
        let spent = std::iter::repeat_n(step, 1500)
            .chain([Duration::from_secs(99)])
            .chain(std::iter::repeat_n(step, 1450))
            .fold(Duration::ZERO, running_time);
        assert!(spent < crate::run::CAPTURE_TIMEOUT);
        let spent = std::iter::repeat_n(step, 50).fold(spent, running_time);
        assert!(spent >= crate::run::CAPTURE_TIMEOUT);
    }

    const NO_ADAPTER: &str = "no GPU adapter: No suitable graphics adapter found; noop support not compiled in, vulkan drivers/libraries could not be loaded, metal support not compiled in, dx12 support not compiled in, gl support not compiled in, webgpu support not compiled in";

    const ARTIFACT: &str = r#"{"reason":"compiler-artifact","target":{"name":"x","kind":["bin"]},"executable":"/p/x"}"#;

    type Seen = Vec<(String, Vec<String>, Vec<(String, String)>)>;

    fn app_args() -> AppArgs {
        AppArgs {
            app: ".".into(),
            bin: None,
            example: None,
            package: None,
            config: None,
            locked: true,
        }
    }

    fn done(code: i32, stdout: &str, stderr: &str) -> io::Result<Captured> {
        Ok(Captured {
            code: Some(code),
            stdout: stdout.as_bytes().to_vec(),
            stderr: stderr.as_bytes().to_vec(),
            timed_out: false,
        })
    }

    fn describe(cmd: &Command) -> (String, Vec<String>, Vec<(String, String)>) {
        let s = |o: &std::ffi::OsStr| o.to_string_lossy().into_owned();
        let envs = cmd
            .get_envs()
            .filter_map(|(k, v)| v.map(|v| (s(k), s(v))))
            .collect();
        (s(cmd.get_program()), cmd.get_args().map(s).collect(), envs)
    }

    /// Runs `cargo_build` against a scripted exec and records every command.
    fn scripted(replies: Vec<io::Result<Captured>>) -> (Result<PathBuf, Fatal>, Seen) {
        let mut replies = replies.into_iter();
        let mut seen = Vec::new();
        let r = build_with_jobs(&app_args(), None, None, &mut |c| {
            seen.push(describe(c));
            replies.next().expect("unexpected extra command")
        });
        (r, seen)
    }

    #[test]
    fn parse_ticket_reads_the_queue_line() {
        assert_eq!(parse_ticket("x\nqueued: ticket 42\n"), Some(42));
        assert_eq!(parse_ticket("ok"), None);
    }

    #[test]
    fn queue_then_wait_then_build() {
        let (r, seen) = scripted(vec![
            done(75, "", "queued: ticket 7\n"),
            done(0, &format!("{ARTIFACT}\n"), ""),
        ]);
        assert_eq!(r.unwrap(), PathBuf::from("/p/x"));
        assert_eq!(seen.len(), 2);
        assert_eq!(seen[0].0, "cargo");
        assert_eq!(seen[1].0, "sync_gate");
        assert_eq!(seen[1].1, ["wait", "7"]);
    }

    #[test]
    fn cargo_build_sets_jobs_1() {
        // `scripted` passes no inherited CARGO_BUILD_JOBS, whatever this test's environment has
        let (_, seen) = scripted(vec![
            done(75, "", "queued: ticket 7\n"),
            done(0, &format!("{ARTIFACT}\n"), ""),
        ]);
        assert_eq!(seen.len(), 2);
        for s in &seen {
            assert!(
                s.2.contains(&("CARGO_BUILD_JOBS".into(), "1".into())),
                "{s:?}"
            );
        }
    }

    #[test]
    fn build_error_is_fatal_with_stderr_tail() {
        let long: String = (1..=100).map(|i| format!("line {i}\n")).collect();
        let (r, _) = scripted(vec![done(101, "", &long)]);
        match r {
            Err(Fatal::Build { stderr_tail }) => {
                assert!(stderr_tail.contains("line 100"));
                assert!(!stderr_tail.contains("line 50\n"));
                assert_eq!(stderr_tail.lines().count(), 40);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn exit_75_without_ticket_reruns_the_build() {
        let (r, seen) = scripted(vec![
            done(75, "", "busy\n"),
            done(0, &format!("{ARTIFACT}\n"), ""),
        ]);
        assert!(r.is_ok());
        assert_eq!(seen[1].0, "cargo");
    }

    struct Fake(PathBuf);
    impl Drop for Fake {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Copies tests/fake_app to a temp dir and builds it with the real cargo, `--locked`.
    fn fake_app() -> (Fake, PathBuf) {
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "sync_labs_ui_check-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fake_app");
        std::fs::create_dir_all(dir.join("src")).unwrap();
        for f in ["Cargo.toml", "Cargo.lock", "src/main.rs"] {
            std::fs::copy(src.join(f), dir.join(f)).unwrap();
        }
        let guard = Fake(dir.clone());
        let args = AppArgs {
            app: dir,
            ..app_args()
        };
        let exe = cargo_build(&args, None, &mut |c| run_captured(c, None)).unwrap();
        (guard, exe)
    }

    #[test]
    fn list_scenes_strips_crlf_and_blank_lines() {
        let (_g, exe) = fake_app();
        // the fake app prints "alpha\r\n\r\nbeta\r\n" by default
        assert_eq!(list_scenes(&exe).unwrap(), ["alpha", "beta"]);
    }

    #[test]
    fn run_captured_kills_on_timeout() {
        let (_g, exe) = fake_app();
        let mut cmd = Command::new(&exe);
        cmd.args(["--scene", "slow"]).env("FAKE_HANG_SCENE", "slow");
        let t = Instant::now();
        let out = run_captured(&mut cmd, Some(Duration::from_secs(2))).unwrap();
        assert!(out.timed_out);
        assert!(t.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn run_captured_drains_large_output() {
        let (_g, exe) = fake_app();
        let mut cmd = Command::new(&exe);
        cmd.env("FAKE_FLOOD", "1");
        let t = Instant::now();
        let out = run_captured(&mut cmd, Some(Duration::from_secs(20))).unwrap();
        assert_eq!(out.code, Some(0));
        assert!(t.elapsed() < Duration::from_secs(5));
        assert!(out.stdout.len() >= 1 << 20 && out.stderr.len() >= 1 << 20);
    }

    #[test]
    fn no_adapter_line_is_recognised() {
        assert!(is_no_adapter(&format!("rune: x\n{NO_ADAPTER}\n")));
        assert!(!is_no_adapter("rune: GPU \"X\" (wgpu; Vulkan, ...)"));
    }

    #[test]
    fn children_only_spawn_through_run_captured() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.file_name().unwrap() == "process.rs" {
                continue;
            }
            let text = std::fs::read_to_string(&p).unwrap();
            for pat in [".spawn(", ".output(", ".status("] {
                assert!(!text.contains(pat), "{} uses {pat}", p.display());
            }
        }
    }
}
