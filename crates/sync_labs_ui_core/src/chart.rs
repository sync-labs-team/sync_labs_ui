//! Framework-free normalization for host-provided chart values. No domain calculations.

/// A labelled optional observation. Missing and zero are distinct.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartPoint {
    /// Accessible label of the point.
    pub label: String,
    /// Finite observation, or None. Nonfinite input is treated as missing at rendering.
    pub value: Option<f64>,
}
impl ChartPoint {
    /// Construct an observation; invalid floating-point values are missing.
    pub fn new(label: impl Into<String>, value: f64) -> Self {
        Self {
            label: label.into(),
            value: value.is_finite().then_some(value),
        }
    }
    /// Create an explicit gap in a dataset.
    pub fn missing(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: None,
        }
    }
}
/// A host-labelled pair of optional observations. A scatter plot draws only finite pairs.
#[derive(Clone, Debug, PartialEq)]
pub struct ScatterPoint {
    /// Host's accessible point label.
    pub label: String,
    /// Horizontal coordinate, when supplied.
    pub x: Option<f64>,
    /// Vertical coordinate, when supplied.
    pub y: Option<f64>,
}
impl ScatterPoint {
    /// Construct a pair, retaining each finite coordinate independently.
    pub fn new(label: impl Into<String>, x: f64, y: f64) -> Self {
        Self {
            label: label.into(),
            x: x.is_finite().then_some(x),
            y: y.is_finite().then_some(y),
        }
    }
    /// Create an observation with neither coordinate available.
    pub fn missing(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            x: None,
            y: None,
        }
    }
}
/// The order and identity of each collection of points are supplied by the host.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartSeries {
    /// Stable identifier.
    pub id: String,
    /// Accessible series name.
    pub label: String,
    /// Observations in app order.
    pub points: Vec<ChartPoint>,
}
impl ChartSeries {
    /// Construct without sorting or deriving observations.
    pub fn new(id: impl Into<String>, label: impl Into<String>, points: Vec<ChartPoint>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            points,
        }
    }
}
/// Vertical placement of host-supplied values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ValueScale {
    /// Arithmetic spacing (default).
    #[default]
    Linear,
    /// Equal ratios have equal spacing; only finite positive values qualify.
    Logarithmic,
}
/// Finite axis normalization; stores scaled bounds to avoid subtraction overflow.
#[derive(Clone, Copy, Debug)]
pub struct Scale {
    min: f64,
    max: f64,
    magnitude: f64,
    mode: ValueScale,
}
impl Scale {
    /// Returns None for no finite observations. Include zero for a signed baseline.
    pub fn new(values: impl IntoIterator<Item = Option<f64>>, include_zero: bool) -> Option<Self> {
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        for value in values.into_iter().flatten().filter(|v| v.is_finite()) {
            min = min.min(value);
            max = max.max(value);
        }
        if !min.is_finite() {
            return None;
        }
        if include_zero {
            min = min.min(0.);
            max = max.max(0.)
        }
        let magnitude = min.abs().max(max.abs());
        let magnitude = if magnitude == 0. { 1. } else { magnitude };
        Some(Self {
            min: min / magnitude,
            max: max / magnitude,
            magnitude,
            mode: ValueScale::Linear,
        })
    }
    /// Returns None when there are no finite positive observations.
    pub fn logarithmic(values: impl IntoIterator<Item = Option<f64>>) -> Option<Self> {
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        for v in values
            .into_iter()
            .flatten()
            .filter(|v| v.is_finite() && *v > 0.)
        {
            min = min.min(v);
            max = max.max(v);
        }
        min.is_finite().then_some(Self {
            min,
            max,
            magnitude: 1.,
            mode: ValueScale::Logarithmic,
        })
    }
    /// Minimum, midpoint and maximum ticks in original units; scaling avoids overflow.
    pub fn ticks(self) -> [f64; 3] {
        if self.mode == ValueScale::Logarithmic {
            let mid = if self.max - self.min <= self.min {
                // Relative logs retain precision for close endpoints; adjacent floats may
                // have no representable interior midpoint.
                self.min + self.min * (((self.max - self.min) / self.min).ln_1p() / 2.).exp_m1()
            } else {
                ((self.min.ln() + self.max.ln()) / 2.).exp()
            }
            .clamp(self.min, self.max);
            return [self.min, mid, self.max];
        }
        [
            self.min * self.magnitude,
            ((self.min + self.max) / 2.) * self.magnitude,
            self.max * self.magnitude,
        ]
    }
    /// Position on [0,1]; a constant axis places the observation at its center.
    pub fn position(self, value: f64) -> Option<f64> {
        if !value.is_finite() {
            return None;
        }
        if self.mode == ValueScale::Logarithmic {
            if value <= 0. {
                return None;
            }
            return Some(if self.min == self.max {
                0.5
            } else if value <= self.min {
                0.
            } else if value >= self.max {
                1.
            } else if self.max - self.min <= self.min {
                ((value - self.min) / self.min).ln_1p() / ((self.max - self.min) / self.min).ln_1p()
            } else {
                let (lo, hi) = (self.min.ln(), self.max.ln());
                ((value.ln() - lo) / (hi - lo)).clamp(0., 1.)
            });
        }
        if self.max == self.min {
            return Some(0.5);
        }
        Some(((value / self.magnitude - self.min) / (self.max - self.min)).clamp(0., 1.))
    }
}
/// Position of an observation on the line's normalized category axis (single point centered).
pub fn line_position(index: usize, len: usize) -> f32 {
    if len <= 1 {
        0.5
    } else {
        (index as f64 / (len - 1) as f64) as f32
    }
}
/// Split normalized polyline at missing/invalid observations. Coordinates use screen-down Y.
pub fn line_runs(values: &[Option<f64>], scale: Scale) -> Vec<Vec<[f32; 2]>> {
    let mut runs = vec![];
    let mut run = vec![];
    for (i, value) in values.iter().enumerate() {
        if let Some(y) = value.and_then(|v| scale.position(v)) {
            run.push([line_position(i, values.len()), (1. - y) as f32]);
        } else if !run.is_empty() {
            runs.push(std::mem::take(&mut run));
        }
    }
    if !run.is_empty() {
        runs.push(run)
    }
    runs
}
/// Fraction relative to an explicit positive denominator. Invalid/missing numbers have no fraction.
pub fn fraction(value: Option<f64>, denominator: f64) -> Option<f64> {
    let v = value?;
    if !v.is_finite() || v < 0. || !denominator.is_finite() || denominator <= 0. {
        return None;
    }
    let share = v / denominator;
    share.is_finite().then_some(share)
}
/// Normalize nonnegative slices. The scaled sum avoids overflow even with large finite values.
pub fn shares(values: &[Option<f64>]) -> Vec<Option<f64>> {
    let max = values
        .iter()
        .flatten()
        .copied()
        .filter(|v| v.is_finite() && *v >= 0.)
        .fold(0., f64::max);
    if max == 0. {
        return vec![None; values.len()];
    }
    let sum: f64 = values
        .iter()
        .flatten()
        .copied()
        .filter(|v| v.is_finite() && *v >= 0.)
        .map(|v| v / max)
        .sum();
    values
        .iter()
        .map(|v| {
            v.filter(|v| v.is_finite() && *v >= 0.)
                .map(|v| (v / max) / sum)
        })
        .collect()
}
/// Row-major cell access, treating ragged/nonfinite input as missing, not zero.
pub fn cell(values: &[Option<f64>], columns: usize, row: usize, column: usize) -> Option<f64> {
    if column >= columns {
        return None;
    }
    values
        .get(row.checked_mul(columns)?.checked_add(column)?)?
        .filter(|v| v.is_finite())
}
/// Normalize optional progress or level to [0,1], preserving invalid/missing as unavailable.
pub fn unit(value: Option<f64>) -> Option<f64> {
    value.filter(|v| v.is_finite()).map(|v| v.clamp(0., 1.))
}
/// Nonnegative heat domain with explicit zero lower bound. Negative or nonfinite observations
/// are missing for this intensity palette, not normalized into an invented positive value.
#[derive(Clone, Copy, Debug)]
pub struct HeatDomain {
    max: f64,
}
impl HeatDomain {
    /// Returns None when no nonnegative finite input exists.
    pub fn new(values: impl IntoIterator<Item = Option<f64>>) -> Option<Self> {
        values
            .into_iter()
            .flatten()
            .filter(|v| v.is_finite() && *v >= 0.)
            .reduce(f64::max)
            .map(|max| Self { max })
    }
    /// Inclusive upper domain end.
    pub fn max(self) -> f64 {
        self.max
    }
    /// Position 0..1; all-zero data has zero intensity, missing/negative stays missing.
    pub fn position(self, value: Option<f64>) -> Option<f64> {
        let v = value.filter(|v| v.is_finite() && *v >= 0.)?;
        Some(if self.max == 0. {
            0.
        } else {
            (v / self.max).clamp(0., 1.)
        })
    }
}
/// Host-supplied nonnegative composition total, distinct from absent input.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Total {
    /// No valid nonnegative observations.
    Missing,
    /// Sum including the meaningful zero case.
    Finite(f64),
    /// Nonnegative total exceeds the finite f64 range.
    Overflow,
}
/// Sum finite nonnegative values; never misrepresent overflow or missing as zero.
pub fn nonnegative_total(values: impl IntoIterator<Item = Option<f64>>) -> Total {
    let mut found = false;
    let mut sum = 0.;
    for v in values
        .into_iter()
        .flatten()
        .filter(|v| v.is_finite() && *v >= 0.)
    {
        found = true;
        sum += v;
        if !sum.is_finite() {
            return Total::Overflow;
        }
    }
    if found {
        Total::Finite(sum)
    } else {
        Total::Missing
    }
}
