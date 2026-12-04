//! Chart viewport and validated, host-supplied values only.
/// One host-supplied OHLC observation; the renderer does not compute it.
#[derive(Clone, Debug, PartialEq)]
#[allow(missing_docs)]
pub struct OhlcBar {
    pub id: String,
    pub time_label: String,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: Option<f64>,
}
/// Test finite geometry and the high/low enclosure, without interpreting the data.
pub fn validate_ohlc(b: &OhlcBar) -> bool {
    [b.open, b.high, b.low, b.close]
        .iter()
        .all(|v| v.is_finite())
        && b.high >= b.low
        && (b.low..=b.high).contains(&b.open)
        && (b.low..=b.high).contains(&b.close)
}
/// Preserve zero while rejecting invalid or negative volume observations.
pub fn valid_volume(value: Option<f64>) -> Option<f64> {
    value.filter(|v| v.is_finite() && *v >= 0.)
}
/// Host-supplied scalar observation with stable identity and label.
#[derive(Clone, Debug, PartialEq)]
#[allow(missing_docs)]
pub struct SeriesPoint {
    pub id: String,
    pub time_label: String,
    pub value: Option<f64>,
}
/// Host owns both independent datasets; no conversion between them is implied.
#[derive(Clone, Debug, Default, PartialEq)]
#[allow(missing_docs)]
pub struct ChartData {
    pub bars: Vec<OhlcBar>,
    pub series: Vec<SeriesPoint>,
}
/// Inclusive start, exclusive end; never requires indexing outside the host's dataset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct ChartWindow {
    pub start: usize,
    pub end: usize,
}
impl ChartWindow {
    /// Clamp to a nonempty slice if the dataset has observations.
    pub fn clamp(self, len: usize) -> Self {
        if len == 0 {
            return Self { start: 0, end: 0 };
        }
        let start = self.start.min(len - 1);
        let end = self.end.max(start + 1).min(len);
        Self { start, end }
    }
    /// Shift by signed sample count without changing visible count.
    pub fn pan(self, delta: isize, len: usize) -> Self {
        let w = self.clamp(len);
        let count = w.end - w.start;
        let start = w.start.saturating_add_signed(delta).min(len - count);
        Self {
            start,
            end: start + count,
        }
    }
    /// Increase or decrease visible sample count about the center, clamped to dataset.
    pub fn zoom(self, delta: isize, len: usize) -> Self {
        if len == 0 {
            return Self { start: 0, end: 0 };
        }
        let w = self.clamp(len);
        let count = (w.end - w.start).saturating_add_signed(delta).clamp(1, len);
        let center = w.start + (w.end - w.start) / 2;
        let start = center.saturating_sub(count / 2).min(len - count);
        Self {
            start,
            end: start + count,
        }
    }
}
/// Presentation variants for host-supplied observations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum SupportedView {
    Candles,
    Line,
    Area,
}
/// Pure visual anchors in normalized plot coordinates (0 through 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum LayerKind {
    Line,
    Area,
    Horizontal,
    Vertical,
    Rect,
    Marker,
    Text,
}
/// Host-provided visual overlay, not a calculation or signal.
#[derive(Clone, Debug, PartialEq)]
#[allow(missing_docs)]
pub struct ChartLayer {
    pub id: String,
    pub label: String,
    pub kind: LayerKind,
    pub visible: bool,
    pub anchors: Vec<[f64; 2]>,
}
/// Check normalized anchors, rejecting invalid geometry instead of inventing coordinates.
pub fn valid_anchors(anchors: &[[f64; 2]]) -> bool {
    !anchors.is_empty()
        && anchors
            .iter()
            .flatten()
            .all(|v| v.is_finite() && (0. ..=1.).contains(v))
}
/// Optional host layer-edit request.
#[derive(Clone, Debug, PartialEq)]
#[allow(missing_docs)]
pub enum LayerEdit {
    Visibility { id: String, visible: bool },
    Anchors { id: String, anchors: Vec<[f64; 2]> },
}

/// Validate normalized anchors and the cardinality required by this visual layer kind.
pub fn valid_layer_anchors(kind: LayerKind, anchors: &[[f64; 2]]) -> bool {
    valid_anchors(anchors)
        && match kind {
            LayerKind::Line => anchors.len() >= 2,
            LayerKind::Area => anchors.len() >= 3,
            LayerKind::Rect => anchors.len() == 2,
            LayerKind::Horizontal | LayerKind::Vertical | LayerKind::Marker | LayerKind::Text => {
                anchors.len() == 1
            }
        }
}
/// Map a pointer X to the same padded ordinal domain used to draw sample centers.
pub fn sample_at_plot_x(x: f64, width: f64, padding: f64, count: usize) -> Option<usize> {
    if !x.is_finite()
        || !width.is_finite()
        || width <= 0.
        || !padding.is_finite()
        || !(0. ..0.5).contains(&padding)
        || count == 0
    {
        return None;
    }
    let fraction = ((x / width - padding) / (1. - 2. * padding)).clamp(0., 1.);
    Some(((fraction * count as f64).floor() as usize).min(count - 1))
}
