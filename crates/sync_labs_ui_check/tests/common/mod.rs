#![allow(dead_code)]

use serde_json::Value;
use std::path::{Path, PathBuf};
use sync_labs_ui_check::{
    AppInfo, Capture, CheckerInfo, Config, Context, HostInfo, Limits, Meta, Pass, ProcessOutcome,
    Report, Theme, Tree, judge, parse_tree,
};

pub const SCENES: [&str; 23] = [
    "campos",
    "controles",
    "forma",
    "hoje-aviso",
    "hoje",
    "icones",
    "identidade",
    "kit",
    "molas",
    "moldura-grupos",
    "moldura",
    "painel-erro",
    "painel-notificacao",
    "painel-paleta-revisao",
    "painel-paleta",
    "painel",
    "paleta",
    "quadro-arraste",
    "quadro-menu",
    "quadro",
    "tema-sync-labs",
    "tema",
    "tipografia",
];

pub fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/vitrine-7cb91cc")
}

pub fn fixture(scene: &str) -> Tree {
    let text = std::fs::read_to_string(fixtures().join(format!("main-{scene}.json"))).unwrap();
    parse_tree(&text).unwrap()
}

/// Loads the real tree of `scene`, lets `f` mutate the JSON, and parses it again.
pub fn edit(scene: &str, f: impl FnOnce(&mut Value)) -> Tree {
    let text = std::fs::read_to_string(fixtures().join(format!("main-{scene}.json"))).unwrap();
    let mut value: Value = serde_json::from_str(&text).unwrap();
    f(&mut value);
    parse_tree(&value.to_string()).unwrap()
}

/// Calls `f` on every accessibility node (pre-order).
pub fn visit(node: &mut Value, f: &mut dyn FnMut(&mut Value)) {
    f(node);
    if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
        for child in children {
            visit(child, f);
        }
    }
}

/// The accessibility node with `key`.
pub fn a11y<'a>(node: &'a mut Value, key: &str) -> &'a mut Value {
    find(&mut node["accessibility"], key).unwrap_or_else(|| panic!("no a11y node {key}"))
}

fn find<'a>(node: &'a mut Value, key: &str) -> Option<&'a mut Value> {
    if node["key"] == key {
        return Some(node);
    }
    node.get_mut("children")?
        .as_array_mut()?
        .iter_mut()
        .find_map(|c| find(c, key))
}

pub fn capture(scene: &str, tree: Tree) -> Capture {
    Capture {
        context: Context {
            scene: scene.into(),
            theme: Theme::Dark,
            width: "1280x800".into(),
            pass: Pass::Normal,
        },
        tree: Some(tree),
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

pub fn meta() -> Meta {
    Meta {
        checker: CheckerInfo {
            rev: None,
            rune_rev: None,
        },
        app: AppInfo {
            path: "app".into(),
            library_rev: None,
            exe: "app.exe".into(),
        },
        host: HostInfo {
            os: "windows".into(),
            gpu: None,
        },
        seconds: 0,
        status: "done".into(),
        scenes_declared: true,
    }
}

pub fn judge_with(scenes: Vec<(&str, Tree)>, limits: &Limits) -> Report {
    let captures: Vec<Capture> = scenes.into_iter().map(|(s, t)| capture(s, t)).collect();
    judge(&captures, &Config::default(), limits, meta())
}

pub fn judge_one(scene: &str, tree: Tree) -> Report {
    judge_with(vec![(scene, tree)], &Limits::default())
}

/// Fixtures from 7cb91cc carry colours the v2 theme replaced (tile #20252D, brand swatch #302322),
/// so `off-token-color` on those values says nothing about the rule under test.
pub fn old_epoch_color(f: &sync_labs_ui_check::Finding, fixture_dir: &Path) -> bool {
    fixture_dir.file_name().and_then(|name| name.to_str()) == Some("vitrine-7cb91cc")
        && f.rule == "off-token-color"
        && matches!(
            f.measured["value"].as_str(),
            Some("#20252dff" | "#302322ff")
        )
}
