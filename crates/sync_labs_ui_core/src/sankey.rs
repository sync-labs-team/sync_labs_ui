//! Deterministic weighted flow geometry for host-supplied columns and edges.
use std::collections::{BTreeMap, HashMap, HashSet};

/// A flow node in a host-assigned column.
#[derive(Clone, Debug)]
pub struct SankeyNode {
    /// Unique host identifier.
    pub id: String,
    /// Display label.
    pub label: String,
    /// Host column, sorted ascending.
    pub column: u16,
}
impl SankeyNode {
    /// Creates a node with explicit column placement.
    pub fn new(id: impl Into<String>, label: impl Into<String>, column: u16) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            column,
        }
    }
}

/// A connection with its original host weight.
#[derive(Clone, Debug)]
pub struct SankeyEdge {
    /// Unique host identifier.
    pub id: String,
    /// Source node identifier.
    pub from: String,
    /// Destination node identifier.
    pub to: String,
    /// Optional original weight.
    pub weight: Option<f64>,
}
impl SankeyEdge {
    /// Creates a directed weighted edge.
    pub fn new(
        id: impl Into<String>,
        from: impl Into<String>,
        to: impl Into<String>,
        weight: Option<f64>,
    ) -> Self {
        Self {
            id: id.into(),
            from: from.into(),
            to: to.into(),
            weight,
        }
    }
}

/// Validity of the original edge row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeStatus {
    /// Finite positive forward weight.
    Valid,
    /// Explicit zero weight.
    Zero,
    /// Missing weight.
    Missing,
    /// Invalid identifier, endpoints, direction or weight.
    Invalid,
}

/// Position of a unique node.
#[derive(Clone, Copy, Debug)]
pub struct NodePlacement {
    /// Index into original nodes.
    pub index: usize,
    /// Dense column index.
    pub column: usize,
    /// Top coordinate.
    pub y: f32,
    /// Height including minimum display size.
    pub height: f32,
}

/// One ribbon with equal thickness at each end.
#[derive(Clone, Copy, Debug)]
pub struct Ribbon {
    /// Index into original edges.
    pub index: usize,
    /// Source position index.
    pub from: usize,
    /// Destination position index.
    pub to: usize,
    /// Source top coordinate.
    pub from_y: f32,
    /// Destination top coordinate.
    pub to_y: f32,
    /// Common thickness.
    pub thickness: f32,
}

/// Pure layout in presentation units.
pub struct Layout {
    /// Unique nodes, in host order.
    pub nodes: Vec<NodePlacement>,
    /// Valid weighted connections in host order.
    pub ribbons: Vec<Ribbon>,
    /// Original edge statuses, including unrendered rows.
    pub status: Vec<EdgeStatus>,
    /// Number of occupied columns.
    pub columns: usize,
    /// Required vertical extent.
    pub height: f32,
}

/// Normalizes weights by the largest valid edge before summation, so finite
/// extreme inputs cannot overflow. Columns are dense, and stacking follows host order.
pub fn layout(nodes: &[SankeyNode], edges: &[SankeyEdge]) -> Layout {
    let mut by_id = HashMap::new();
    let mut columns = BTreeMap::<u16, Vec<usize>>::new();
    let mut placed = Vec::new();
    for (index, n) in nodes.iter().enumerate() {
        if n.id.trim().is_empty() || by_id.contains_key(n.id.as_str()) {
            continue;
        }
        let slot = placed.len();
        by_id.insert(n.id.as_str(), slot);
        columns.entry(n.column).or_default().push(slot);
        placed.push(NodePlacement {
            index,
            column: 0,
            y: 0.,
            height: 0.,
        });
    }
    let mut status = Vec::new();
    let mut valid = Vec::new();
    let mut seen = HashSet::new();
    let mut largest = 0f64;
    for (index, e) in edges.iter().enumerate() {
        let unique = !e.id.trim().is_empty() && seen.insert(e.id.as_str());
        let endpoints = by_id.get(e.from.as_str()).zip(by_id.get(e.to.as_str()));
        let state = match (unique, endpoints, e.weight) {
            (true, Some((&from, &to)), weight)
                if nodes[placed[from].index].column < nodes[placed[to].index].column =>
            {
                match weight {
                    Some(v) if v.is_finite() && v > 0. => {
                        largest = largest.max(v);
                        valid.push((index, from, to, v));
                        EdgeStatus::Valid
                    }
                    Some(0.) => EdgeStatus::Zero,
                    None => EdgeStatus::Missing,
                    _ => EdgeStatus::Invalid,
                }
            }
            _ => EdgeStatus::Invalid,
        };
        status.push(state);
    }
    let mut incoming = vec![0f64; placed.len()];
    let mut outgoing = vec![0f64; placed.len()];
    for &(_, from, to, weight) in &valid {
        outgoing[from] += weight / largest;
        incoming[to] += weight / largest;
    }
    let amounts: Vec<_> = incoming
        .iter()
        .zip(&outgoing)
        .map(|(&i, &o)| i.max(o))
        .collect();
    let max_total = columns
        .values()
        .map(|slots| slots.iter().map(|&i| amounts[i]).sum::<f64>())
        .fold(0., f64::max);
    let scale = if max_total > 0. { 160. / max_total } else { 0. };
    let mut height = 40f32;
    for (column, slots) in columns.values().enumerate() {
        let mut y = 28.;
        for &slot in slots {
            let node_height = (amounts[slot] * scale) as f32;
            placed[slot].column = column;
            placed[slot].y = y;
            placed[slot].height = node_height.max(12.);
            y += placed[slot].height + 28.;
        }
        height = height.max(y);
    }
    let mut in_top: Vec<_> = placed.iter().map(|n| n.y).collect();
    let mut out_top = in_top.clone();
    let mut ribbons = Vec::new();
    for (index, from, to, weight) in valid {
        let thickness = (weight / largest * scale) as f32;
        ribbons.push(Ribbon {
            index,
            from,
            to,
            from_y: out_top[from],
            to_y: in_top[to],
            thickness,
        });
        in_top[to] += thickness;
        out_top[from] += thickness;
    }
    Layout {
        nodes: placed,
        ribbons,
        status,
        columns: columns.len(),
        height,
    }
}
