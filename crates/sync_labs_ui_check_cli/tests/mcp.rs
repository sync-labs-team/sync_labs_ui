//! Exercise the public stdio protocol with an owned, synthetic app.
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

struct Rig {
    app: PathBuf,
    tree: PathBuf,
    png: PathBuf,
}

impl Rig {
    fn new(name: &str) -> Self {
        let app = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("mcp {name}"));
        std::fs::create_dir_all(app.join("src")).unwrap();
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fake_app");
        // The rev check accepts a local path dependency; this tiny fake package has that name.
        for f in ["Cargo.toml", "Cargo.lock"] {
            let text = std::fs::read_to_string(src.join(f)).unwrap();
            std::fs::write(app.join(f), text.replace("fake_app", "sync_labs_ui")).unwrap();
        }
        std::fs::copy(src.join("src/main.rs"), app.join("src/main.rs")).unwrap();
        let tree = app.join("fixture.json");
        let png = app.join("fixture.png");
        std::fs::write(&tree, r#"{"viewport":[16,16],"scale":1,"elements":[],"accessibility":{"role":"window","children":[{"role":"button","name":"Go","key":"go","states":["disabled"]}]}}"#).unwrap();
        let mut enc = png::Encoder::new(std::fs::File::create(&png).unwrap(), 16, 16);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()
            .unwrap()
            .write_image_data(&[255; 16 * 16 * 4])
            .unwrap();
        Self { app, tree, png }
    }

    fn command(&self, mode: &str) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_sync_labs_ui_check"));
        cmd.arg(mode)
            .arg("--app")
            .arg(&self.app)
            .arg("--locked")
            .env("FAKE_TREE", &self.tree)
            .env("FAKE_PNG", &self.png)
            .env("FAKE_STDOUT_NOISE", "1");
        cmd
    }

    fn mcp(&self) -> Wire {
        let mut w = Wire::start(self.command("mcp"));
        let init = w.send(json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"test","version":"0"}}}));
        assert!(init["result"].is_object(), "{init}");
        w.write(json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
        w
    }
}

struct Wire {
    child: Child,
    input: Option<ChildStdin>,
    lines: Receiver<String>,
    next_id: u64,
}

impl Wire {
    fn start(mut cmd: Command) -> Self {
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let input = child.stdin.take();
        let stdout = child.stdout.take().unwrap();
        let (tx, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                if tx.send(line.unwrap()).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            input,
            lines,
            next_id: 2,
        }
    }

    fn write(&mut self, value: Value) {
        let input = self.input.as_mut().unwrap();
        writeln!(input, "{value}").unwrap();
        input.flush().unwrap();
    }

    fn send(&mut self, value: Value) -> Value {
        let id = value["id"].clone();
        self.write(value);
        loop {
            let line = self
                .lines
                .recv_timeout(Duration::from_secs(260))
                .expect("MCP response");
            let response: Value =
                serde_json::from_str(&line).unwrap_or_else(|_| panic!("non-JSON stdout: {line}"));
            assert_eq!(response["jsonrpc"], "2.0", "{line}");
            if response["id"] == id {
                return response;
            }
        }
    }

    fn call(&mut self, name: &str, args: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        let resp = self.send(json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":args}}));
        assert!(resp["result"].is_object(), "{resp}");
        resp["result"].clone()
    }
}

impl Drop for Wire {
    fn drop(&mut self) {
        drop(self.input.take());
        // Only the child started by this test, never a shared server.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn stdout_carries_only_json_rpc() {
    let rig = Rig::new("stdout");
    let mut w = rig.mcp();
    let scenes = w.call("scenes", json!({}));
    assert_eq!(
        scenes["structuredContent"]["scenes"],
        json!(["alpha", "beta"])
    );
    let check = w.call("check", json!({}));
    // Two scenes, two normal themes, and one dark Tab pass per scene (F4).
    assert_eq!(
        check["structuredContent"]["matrix"]["captures"], 6,
        "{check}"
    );
}

#[test]
fn check_matches_run() {
    let rig = Rig::new("matches");
    let out = rig.command("run").output().unwrap();
    assert!(
        matches!(out.status.code(), Some(0 | 1)),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut expected: Value = serde_json::from_slice(
        &std::fs::read(rig.app.join("target/ui-check/report.json")).unwrap(),
    )
    .unwrap();
    let mut w = rig.mcp();
    let mut actual = w.call("check", json!({}))["structuredContent"].clone();
    expected["matrix"]["seconds"] = json!(0);
    actual["matrix"]["seconds"] = json!(0);
    assert_eq!(actual, expected);
}

#[test]
fn scene_outside_list_is_refused() {
    let rig = Rig::new("invalid");
    let mut w = rig.mcp();
    let err = w.call("check", json!({"scenes": ["nao-existe"]}));
    assert_eq!(err["isError"], true, "{err}");
    let text = err["content"].to_string();
    assert!(
        text.contains("alpha") && text.contains("beta") && text.contains("nao-existe"),
        "{text}"
    );
}

#[test]
fn view_has_image_and_path_but_no_structured_content() {
    let rig = Rig::new("view");
    let mut w = rig.mcp();
    let view = w.call("view", json!({"scene":"alpha", "theme":"dark"}));
    assert!(view.get("structuredContent").is_none(), "{view}");
    let content = view["content"].as_array().unwrap();
    assert!(content.iter().any(|c| c["type"] == "image"
        && c["mimeType"] == "image/png"
        && c["data"].as_str().unwrap_or_default().starts_with("iVBOR")));
    assert!(content.iter().any(|c| {
        c["type"] == "text"
            && c["text"]
                .as_str()
                .unwrap_or_default()
                .contains("target/ui-check/alpha-dark-default.png")
    }));
    let text_only = w.call("view", json!({"scene":"alpha", "image":false}));
    assert!(
        text_only["content"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["type"] == "text")
    );
}
