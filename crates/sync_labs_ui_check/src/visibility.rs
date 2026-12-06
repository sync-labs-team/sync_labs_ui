//! Optional same-frame pairing of the pinned Rune JSONL geometry trace with a snapshot tree.
//! Missing or ambiguous information is not interpreted as visibility.
use crate::Tree;
use serde::Serialize;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

pub const MAX_TRACE_BYTES: usize = 32 * 1024 * 1024;
const CLIPPED: u64 = 8;

#[derive(Debug, Serialize)]
pub struct VisibilityProof {
    pub snapshot_ms: f64,
    pub matched: usize,
    pub zero_area: usize,
    pub fully_clipped: usize,
    /// Exact paths, original and effective visible geometry for auditable N/A decisions.
    pub elements: Vec<VisibleElement>,
}

#[derive(Debug, Serialize)]
pub struct VisibleElement {
    pub path: String,
    pub rect: [f32; 4],
    pub visible: [f32; 4],
    pub clipped: bool,
}

#[derive(Clone)]
struct Meta {
    path: String,
    role: String,
    parent: Option<u64>,
}

#[derive(Clone, Copy)]
struct Row {
    rect: [f32; 4],
    opacity: f32,
    visible: [f32; 4],
    clipped: bool,
}

fn visible_bounds_valid(row: &Row) -> bool {
    // Intersected edges start at max(original, clip); empty intersections may
    // start beyond the original right/bottom but never before left/top.
    let valid_axis = |a: usize| {
        row.visible[a] >= row.rect[a]
            && (row.visible[a + 2] == 0.0
                || row.visible[a] + row.visible[a + 2] <= row.rect[a] + row.rect[a + 2])
    };
    valid_axis(0) && valid_axis(1)
}

type TraceResult<T> = Result<T, &'static str>;

fn numeric(v: &Value) -> TraceResult<f32> {
    let n = v.as_f64().ok_or("non-numeric geometry")? as f32;
    n.is_finite().then_some(n).ok_or("nonfinite geometry")
}

fn rect(v: &[Value]) -> TraceResult<[f32; 4]> {
    let a = [
        numeric(&v[0])?,
        numeric(&v[1])?,
        numeric(&v[2])?,
        numeric(&v[3])?,
    ];
    (a[2] >= 0.0 && a[3] >= 0.0 && (a[0] + a[2]).is_finite() && (a[1] + a[3]).is_finite())
        .then_some(a)
        .ok_or("invalid dimensions")
}

fn list<'a>(v: &'a Value, field: &str) -> TraceResult<&'a [Value]> {
    match v.get(field) {
        None => Ok(&[]),
        Some(x) => x
            .as_array()
            .map(Vec::as_slice)
            .ok_or("invalid frame deltas"),
    }
}

fn id(v: &Value) -> TraceResult<u64> {
    v.as_u64().filter(|i| *i > 0).ok_or("invalid element id")
}

fn json_line(s: &str) -> TraceResult<Value> {
    let v: Value = serde_json::from_str(s).map_err(|_| "invalid trace JSON")?;
    v.is_object().then_some(v).ok_or("invalid trace object")
}

/// Request visibility and clear any previous association before parsing. A wholly invalid
/// trace leaves all elements unknown; an unmatched row never grants a visible rectangle.
pub fn enrich_visibility(tree: &mut Tree, trace: &str) -> TraceResult<VisibilityProof> {
    tree.visibility_requested = true;
    for element in &mut tree.elements {
        element.visible_rect = None;
    }
    if trace.len() > MAX_TRACE_BYTES {
        return Err("trace exceeds byte limit");
    }
    let target = tree
        .snapshot_t
        .filter(|t| t.is_finite() && *t >= 0.0)
        .ok_or("missing snapshot time")?
        * 1000.0;
    let [width, height] = tree.viewport.ok_or("missing snapshot viewport")?;
    let scale = tree.scale.ok_or("missing snapshot scale")?;
    let mut lines = trace.lines();
    let header = json_line(lines.next().ok_or("missing trace header")?)?;
    if header["type"] != "header"
        || header["launch"] != "rune"
        || header["clock"] != "virtual"
        || header["units"] != "pt"
        || width <= 0.0
        || height <= 0.0
        || scale <= 0.0
        || numeric(&header["width"])? != width
        || numeric(&header["height"])? != height
        || numeric(&header["scale"])? != scale
    {
        return Err("trace header does not match snapshot");
    }
    let mut meta: HashMap<u64, Meta> = HashMap::new();
    let mut rows: HashMap<u64, Row> = HashMap::new();
    let mut snapshot = None;
    let mut previous = -1.0;
    for line in lines {
        let frame = json_line(line)?;
        let t = frame["t"]
            .as_f64()
            .filter(|t| t.is_finite() && *t >= 0.0)
            .ok_or("invalid trace time")?;
        if t <= previous {
            return Err("repeated or reversed trace time");
        }
        previous = t;
        let mut seen = HashSet::new();
        for m in list(&frame, "m")? {
            let i = id(&m["id"])?;
            if !seen.insert(i) {
                return Err("duplicate metadata in frame");
            }
            let path = m["nm"].as_str().ok_or("missing trace path")?.to_owned();
            let role = m["role"].as_str().ok_or("missing trace role")?.to_owned();
            let parent = m.get("pv").map(id).transpose()?;
            meta.insert(i, Meta { path, role, parent });
        }
        seen.clear();
        for v in list(&frame, "e")? {
            let a = v.as_array().ok_or("invalid geometry row")?;
            if a.len() != 8 && a.len() != 12 {
                return Err("invalid geometry length");
            }
            let i = id(&a[0])?;
            if !seen.insert(i) || !meta.contains_key(&i) {
                return Err("duplicate or unknown geometry id");
            }
            let flags = a[7].as_u64().ok_or("invalid geometry flags")?;
            if (flags & CLIPPED != 0) != (a.len() == 12) {
                return Err("clip flag/geometry mismatch");
            }
            let bounds = rect(&a[1..5])?;
            let opacity = numeric(&a[5])?;
            numeric(&a[6])?;
            let visible = if a.len() == 12 {
                rect(&a[8..12])?
            } else {
                bounds
            };
            rows.insert(
                i,
                Row {
                    rect: bounds,
                    opacity,
                    visible,
                    clipped: flags & CLIPPED != 0,
                },
            );
        }
        seen.clear();
        for v in list(&frame, "g")? {
            let i = id(v)?;
            if !seen.insert(i) {
                return Err("duplicate removal");
            }
            meta.remove(&i);
            rows.remove(&i);
        }
        if (t - target).abs() <= 0.000001 {
            if snapshot.is_some() {
                return Err("ambiguous snapshot time");
            }
            snapshot = Some((meta.clone(), rows.clone()));
        }
    }
    let (meta, rows) = snapshot.ok_or("no exact snapshot time")?;
    let mut by_path: HashMap<&str, Vec<u64>> = HashMap::new();
    for (&i, m) in &meta {
        by_path.entry(&m.path).or_default().push(i);
    }
    let mut occurrences: HashMap<String, usize> = HashMap::new();
    for e in &tree.elements {
        *occurrences.entry(e.path.clone()).or_default() += 1;
    }
    let mut identities = HashMap::new();
    for e in &tree.elements {
        let Some(ids) = by_path.get(e.path.as_str()) else {
            continue;
        };
        let [i] = ids.as_slice() else { continue };
        let Some(row) = rows.get(i) else { continue };
        if !e.path.is_empty()
            && occurrences.get(&e.path) == Some(&1)
            && e.role.as_deref() == Some(meta[i].role.as_str())
            && e.rect == Some(row.rect)
            && e.opacity == Some(row.opacity)
            && (0.0..=1.0).contains(&row.opacity)
            && visible_bounds_valid(row)
        {
            identities.insert(e.path.clone(), *i);
        }
    }
    let mut proof = VisibilityProof {
        snapshot_ms: target,
        matched: 0,
        zero_area: 0,
        fully_clipped: 0,
        elements: vec![],
    };
    for e in &mut tree.elements {
        let Some(i) = identities.get(&e.path) else {
            continue;
        };
        let m = &meta[i];
        let Some(row) = rows.get(i) else { continue };
        // Verify the complete chain: a matching child row under an ambiguous or
        // mismatched ancestor cannot grant proof of deliberate clipping.
        let mut path = e.path.as_str();
        let mut info = m;
        let lineage_matches = loop {
            match path.rsplit_once('/') {
                Some((parent, _)) => {
                    let Some(p) = info.parent else { break false };
                    if identities.get(parent) != Some(&p) {
                        break false;
                    }
                    path = parent;
                    info = &meta[&p];
                }
                None => break info.parent.is_none(),
            }
        };
        if !lineage_matches {
            continue;
        }
        e.visible_rect = Some(row.visible);
        proof.matched += 1;
        if row.visible[2] == 0.0 || row.visible[3] == 0.0 {
            proof.zero_area += 1;
            if row.clipped && row.rect[2] > 0.0 && row.rect[3] > 0.0 {
                proof.fully_clipped += 1;
            }
        }
        proof.elements.push(VisibleElement {
            path: e.path.clone(),
            rect: row.rect,
            visible: row.visible,
            clipped: row.clipped,
        });
    }
    Ok(proof)
}
