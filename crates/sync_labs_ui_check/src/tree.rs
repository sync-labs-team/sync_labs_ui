//! Tolerant reader of the `--tree` JSON: field by field, never `deny_unknown_fields`.
//! A missing or malformed field becomes `None` (the rules turn that into `indeterminate`).

use crate::color::parse_hex;
use serde_json::{Map, Value};
use sync_labs_ui_tokens::Rgba;

#[derive(Debug, PartialEq)]
pub enum TreeError {
    NotJson(String),
    NotAnObject,
}

impl std::fmt::Display for TreeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotJson(e) => write!(f, "tree is not valid JSON: {e}"),
            Self::NotAnObject => write!(f, "tree top level is not a JSON object"),
        }
    }
}

impl std::error::Error for TreeError {}

#[derive(Debug, Default)]
pub struct Tree {
    pub elements: Vec<Element>,
    /// Accessibility nodes flattened in pre-order.
    pub a11y: Vec<A11yNode>,
    pub warnings: Vec<String>,
    pub viewport: Option<[f32; 2]>,
    pub scale: Option<f32>,
    /// Virtual snapshot time in seconds, used only for same-frame trace pairing.
    pub snapshot_t: Option<f64>,
    /// True only when the caller explicitly requests trace-based visibility.
    pub visibility_requested: bool,
}

#[derive(Debug, Default)]
pub struct Element {
    pub path: String,
    pub key: Option<String>,
    pub role: Option<String>,
    pub rect: Option<[f32; 4]>,
    /// Verified effective visible area from a same-frame trace, not from arbitrary tree input.
    pub visible_rect: Option<[f32; 4]>,
    pub target: Option<[f32; 4]>,
    pub fill: Option<Rgba>,
    pub color: Option<Rgba>,
    pub border_color: Option<Rgba>,
    pub opacity: Option<f32>,
    pub layer_opacity: Option<f32>,
    pub backdrop_blur: Option<f32>,
    pub focusable: Option<bool>,
    pub focused: Option<bool>,
    pub focus_visible: Option<bool>,
    pub inert: Option<bool>,
    pub clips: Option<bool>,
    pub moving: bool,
    pub loop_phase: Option<f64>,
    pub text: Option<String>,
}

impl Element {
    /// D-15: an element with `target`, `moving` or a `loopPhase` is still in motion.
    pub fn is_unstable(&self) -> bool {
        self.target.is_some() || self.moving || self.loop_phase.is_some()
    }
}

#[derive(Debug, Default)]
pub struct A11yNode {
    /// Roles with sibling index, e.g. `window/group[2]/button[0]`; the root has no index.
    pub path: String,
    pub role: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub key: Option<String>,
    pub bounds: Option<[f32; 4]>,
    pub actions: Vec<String>,
    /// Rune resolves this key only when the active descendant is mounted.
    pub active_descendant: Option<String>,
    pub states: Vec<String>,
    /// Names of the fields present in the node (including unknown ones).
    pub fields: Vec<String>,
}

pub fn parse_tree(json: &str) -> Result<Tree, TreeError> {
    let value: Value = serde_json::from_str(json).map_err(|e| TreeError::NotJson(e.to_string()))?;
    let top = value.as_object().ok_or(TreeError::NotAnObject)?;
    let mut tree = Tree {
        viewport: top.get("viewport").and_then(floats::<2>),
        scale: top.get("scale").and_then(num),
        snapshot_t: top.get("t").and_then(Value::as_f64),
        ..Tree::default()
    };
    if let Some(list) = top.get("elements").and_then(Value::as_array) {
        tree.elements = list
            .iter()
            .filter_map(Value::as_object)
            .map(element)
            .collect();
    }
    if let Some(list) = top.get("warnings").and_then(Value::as_array) {
        tree.warnings = list
            .iter()
            .filter_map(|w| w.as_str().map(String::from))
            .collect();
    }
    match top.get("accessibility") {
        Some(Value::Object(root)) => flatten(root, "", None, &mut tree.a11y),
        // shortcut: an array of roots is a guess (the real tree has one object), confirm when Rune changes the shape.
        Some(Value::Array(roots)) => {
            for (i, root) in roots.iter().filter_map(Value::as_object).enumerate() {
                flatten(root, "", Some(i), &mut tree.a11y);
            }
        }
        _ => {}
    }
    Ok(tree)
}

fn num(v: &Value) -> Option<f32> {
    v.as_f64().map(|n| n as f32)
}

fn floats<const N: usize>(v: &Value) -> Option<[f32; N]> {
    let list = v.as_array().filter(|l| l.len() == N)?;
    let mut out = [0.0; N];
    for (slot, item) in out.iter_mut().zip(list) {
        *slot = num(item)?;
    }
    Some(out)
}

fn string(m: &Map<String, Value>, k: &str) -> Option<String> {
    m.get(k)?.as_str().map(String::from)
}

fn color(m: &Map<String, Value>, k: &str) -> Option<Rgba> {
    parse_hex(m.get(k)?.as_str()?)
}

fn flag(m: &Map<String, Value>, k: &str) -> Option<bool> {
    m.get(k)?.as_bool()
}

fn element(m: &Map<String, Value>) -> Element {
    let f32_of = |k: &str| m.get(k).and_then(num);
    Element {
        path: string(m, "path").unwrap_or_default(),
        key: string(m, "key"),
        role: string(m, "role"),
        rect: m.get("rect").and_then(floats::<4>),
        visible_rect: None,
        target: m.get("target").and_then(floats::<4>),
        fill: color(m, "fill"),
        color: color(m, "color"),
        border_color: color(m, "borderColor"),
        opacity: f32_of("opacity"),
        layer_opacity: f32_of("layerOpacity"),
        backdrop_blur: f32_of("backdropBlur"),
        focusable: flag(m, "focusable"),
        focused: flag(m, "focused"),
        focus_visible: flag(m, "focusVisible"),
        inert: flag(m, "inert"),
        clips: flag(m, "clips"),
        moving: flag(m, "moving").unwrap_or(false),
        loop_phase: m.get("loopPhase").and_then(Value::as_f64),
        text: string(m, "text"),
    }
}

fn strings(m: &Map<String, Value>, k: &str) -> Vec<String> {
    let list = m.get(k).and_then(Value::as_array);
    list.into_iter()
        .flatten()
        .filter_map(|s| s.as_str().map(String::from))
        .collect()
}

fn flatten(m: &Map<String, Value>, parent: &str, index: Option<usize>, out: &mut Vec<A11yNode>) {
    let role = string(m, "role");
    let name = role.as_deref().unwrap_or("node");
    let segment = index.map_or_else(|| name.to_string(), |i| format!("{name}[{i}]"));
    let path = if parent.is_empty() {
        segment
    } else {
        format!("{parent}/{segment}")
    };
    out.push(A11yNode {
        path: path.clone(),
        role,
        name: string(m, "name"),
        description: string(m, "description"),
        key: string(m, "key"),
        bounds: m.get("bounds").and_then(floats::<4>),
        actions: strings(m, "actions"),
        active_descendant: string(m, "activeDescendant"),
        states: strings(m, "states"),
        fields: m.keys().cloned().collect(),
    });
    if let Some(children) = m.get("children").and_then(Value::as_array) {
        for (i, child) in children.iter().filter_map(Value::as_object).enumerate() {
            flatten(child, &path, Some(i), out);
        }
    }
}
