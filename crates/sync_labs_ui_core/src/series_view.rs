//! Chart viewport and validated, host-supplied values only.
/// One host-supplied OHLC observation; the renderer does not compute it.
#[derive(Clone, Debug, PartialEq)]
pub struct OhlcBar {
    /// Stable host ID for selection and crosshair callbacks.
    pub id: String,
    /// Host-provided observation or interval label, displayed verbatim.
    pub time_label: String,
    /// Opening value of the observation.
    pub open: f64,
    /// Highest value, which must enclose the opening and closing values.
    pub high: f64,
    /// Lowest value, which must enclose the opening and closing values.
    pub low: f64,
    /// Closing value of the observation.
    pub close: f64,
    /// Optional volume, where zero is valid and negative or non-finite values are unavailable.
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
pub struct SeriesPoint {
    /// Stable host ID for selection, crosshair and optional keyed series volume.
    pub id: String,
    /// Host-provided observation label, displayed verbatim.
    pub time_label: String,
    /// Optional scalar value; absent or non-finite values leave a gap.
    pub value: Option<f64>,
}
/// Host owns both independent datasets; no conversion between them is implied.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartData {
    /// Ordered OHLC observations used in candle mode.
    pub bars: Vec<OhlcBar>,
    /// Independent, ordered scalar observations used in line and area modes.
    pub series: Vec<SeriesPoint>,
}
/// Inclusive start, exclusive end; never requires indexing outside the host's dataset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChartWindow {
    /// Inclusive index of the first observation in the active dataset.
    pub start: usize,
    /// Exclusive index after the last observation in the active dataset.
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
pub enum SupportedView {
    /// OHLC bars supplied by the host.
    Candles,
    /// Scalar samples connected in order, with gaps at unavailable values.
    Line,
    /// Scalar samples with a filled area, preserving unavailable gaps.
    Area,
}
/// Pure visual anchors in normalized plot coordinates (0 through 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerKind {
    /// Line through at least two anchors.
    Line,
    /// Filled polygon with at least three anchors.
    Area,
    /// Horizontal line at a single anchor's vertical position.
    Horizontal,
    /// Vertical line at a single anchor's horizontal position.
    Vertical,
    /// Rectangle specified by two opposite anchors.
    Rect,
    /// Marker at a single anchor.
    Marker,
    /// Host-provided label at a single anchor.
    Text,
}
/// Host-provided visual overlay, not a calculation or signal.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartLayer {
    /// Stable host ID used by layer-edit requests.
    pub id: String,
    /// Display name and text content for a text layer.
    pub label: String,
    /// Visual geometry and its required anchor count.
    pub kind: LayerKind,
    /// Host-controlled visibility.
    pub visible: bool,
    /// Normalized plot coordinates, validated for the selected kind.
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
pub enum LayerEdit {
    /// Request a change to layer visibility.
    Visibility {
        /// Host layer ID.
        id: String,
        /// Requested visibility.
        visible: bool,
    },
    /// Request replacement of a layer's normalized anchors.
    Anchors {
        /// Host layer ID.
        id: String,
        /// Proposed anchor positions in normalized plot coordinates.
        anchors: Vec<[f64; 2]>,
    },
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
