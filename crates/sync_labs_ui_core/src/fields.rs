//! Pure field transformations, with application-owned values.

/// Supported visual masks; these do not validate real-world identities or money balances.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mask {
    /// Eleven digits.
    Cpf,
    /// Fourteen digits.
    Cnpj,
    /// Up to eleven digits.
    Phone,
    /// Nonnegative integer centavos, no floating point.
    Money,
}
impl Mask {
    /// Keep only ASCII digits, within the mask's length.
    pub fn normalize(self, value: &str) -> String {
        let limit = match self {
            Self::Cpf | Self::Phone => 11,
            Self::Cnpj => 14,
            Self::Money => 19,
        };
        let digits: String = value.chars().filter(char::is_ascii_digit).collect();
        let digits = if self == Self::Money && !digits.is_empty() {
            let d = digits.trim_start_matches('0');
            if d.is_empty() { "0" } else { d }
        } else {
            digits.as_str()
        };
        digits.chars().take(limit).collect()
    }
    /// Remove the prior digit when Backspace is adjacent to punctuation, preserving the mask.
    /// Returns the new display and caret byte position, or None for normal editing.
    pub fn backspace_separator(self, value: &str, caret: usize) -> Option<(String, usize)> {
        let before = value.get(..caret)?;
        let mut digits = self.normalize(value);
        if self == Self::Money && caret == value.len() && digits.len() == 1 {
            return Some((String::new(), 0));
        }
        if before.chars().next_back()?.is_ascii_digit() {
            return None;
        }
        let virtual_digits = if self == Self::Money {
            value
                .bytes()
                .filter(u8::is_ascii_digit)
                .count()
                .saturating_sub(self.normalize(value).len())
        } else {
            0
        };
        let n = before.bytes().filter(u8::is_ascii_digit).count();
        let index = match n.checked_sub(virtual_digits + 1) {
            Some(i) => i,
            None if self == Self::Money => return Some((self.display(value), 0)),
            None => return None,
        };
        if index >= digits.len() {
            return None;
        }
        digits.remove(index);
        let display = self.display(&digits);
        let caret = if index == 0 {
            0
        } else {
            display
                .bytes()
                .enumerate()
                .filter(|(_, b)| b.is_ascii_digit())
                .nth(
                    index - 1
                        + if self == Self::Money {
                            display
                                .bytes()
                                .filter(u8::is_ascii_digit)
                                .count()
                                .saturating_sub(digits.len())
                        } else {
                            0
                        },
                )
                .map_or(display.len(), |(i, _)| i + 1)
        };
        Some((display, caret))
    }
    /// Return exact centavos, or None for overflow/empty/non-money.
    pub fn cents(self, value: &str) -> Option<i64> {
        if self != Self::Money {
            return None;
        }
        self.normalize(value).parse().ok()
    }
    /// Format even incomplete input without losing its digits.
    pub fn display(self, value: &str) -> String {
        let value = self.normalize(value);
        if value.is_empty() {
            return value;
        }
        if self == Self::Money {
            let padded = format!("{:0>3}", value);
            let split = padded.len() - 2;
            let mut grouped = String::new();
            for (i, d) in padded[..split].chars().enumerate() {
                if i > 0 && (split - i) % 3 == 0 {
                    grouped.push('.')
                }
                grouped.push(d)
            }
            return format!("{grouped},{}", &padded[split..]);
        }
        let mut out = String::new();
        for (i, c) in value.chars().enumerate() {
            let sep = match (self, i) {
                (Self::Cpf, 3 | 6) => ".",
                (Self::Cpf, 9) => "-",
                (Self::Cnpj, 2 | 5) => ".",
                (Self::Cnpj, 8) => "/",
                (Self::Cnpj, 12) => "-",
                (Self::Phone, 0) => "(",
                (Self::Phone, 2) => ") ",
                (Self::Phone, 7) => "-",
                _ => "",
            };
            out.push_str(sep);
            out.push(c);
        }
        out
    }
}
/// Parse a whole number within the inclusive range; invalid drafts never commit.
pub fn parse_integer(text: &str, min: i64, max: i64) -> Option<i64> {
    let value = text.trim().parse::<i64>().ok()?;
    (min <= value && value <= max).then_some(value)
}
/// Change by a positive step, saturating even at i64/u64 boundaries.
pub fn step_integer(value: i64, min: i64, max: i64, step: u64, up: bool) -> Option<i64> {
    if min > max || step == 0 {
        return None;
    }
    let delta = i128::from(step) * if up { 1 } else { -1 };
    Some((i128::from(value.clamp(min, max)) + delta).clamp(i128::from(min), i128::from(max)) as i64)
}
/// Snap a slider to its finite range and positive increment; endpoints stay reachable.
pub fn slider_value(value: f64, min: f64, max: f64, step: f64) -> Option<f64> {
    if ![value, min, max, step].iter().all(|v| v.is_finite())
        || min >= max
        || step <= 0.
        || !(max - min).is_finite()
    {
        return None;
    }
    if value <= min {
        return Some(min);
    }
    if value >= max {
        return Some(max);
    }
    let ticks = ((value - min) / step).round();
    let snapped = min + ticks * step;
    snapped.is_finite().then(|| snapped.clamp(min, max))
}
/// A result belongs only to the trimmed query that requested it.
pub fn results_current(query: &str, result_query: &str) -> bool {
    query.trim() == result_query.trim()
}

/// Parse decimal text into scaled integer units, never through a binary float.
pub fn parse_scaled(text: &str, scale: u8, min: i64, max: i64) -> Option<i64> {
    if scale > 18 {
        return None;
    }
    let text = text.trim();
    let (negative, body) = if let Some(t) = text.strip_prefix('-') {
        (true, t)
    } else {
        (false, text.strip_prefix('+').unwrap_or(text))
    };
    let (whole, fraction) = body.split_once([',', '.']).unwrap_or((body, ""));
    if whole.is_empty()
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
        || fraction.len() > usize::from(scale)
    {
        return None;
    }
    let unit = 10i128.pow(u32::from(scale));
    let w = whole.parse::<i128>().ok()?;
    let frac = if fraction.is_empty() {
        0
    } else {
        fraction
            .parse::<i128>()
            .ok()?
            .checked_mul(10i128.pow(u32::from(scale) - fraction.len() as u32))?
    };
    let magnitude = w.checked_mul(unit)?.checked_add(frac)?;
    let v = i64::try_from(if negative { -magnitude } else { magnitude }).ok()?;
    (v >= min && v <= max).then_some(v)
}
/// Format exact integer units with a decimal comma; no grouping or rounding.
pub fn display_scaled(units: i64, scale: u8) -> Option<String> {
    if scale > 18 {
        return None;
    }
    if scale == 0 {
        return Some(units.to_string());
    }
    let digits = format!(
        "{:0>width$}",
        units.unsigned_abs(),
        width = usize::from(scale) + 1
    );
    let at = digits.len() - usize::from(scale);
    Some(format!(
        "{}{},{}",
        if units < 0 { "-" } else { "" },
        &digits[..at],
        &digits[at..]
    ))
}
/// Exact tick-index transport for a slider whose renderer uses f32 coordinates.
#[derive(Clone, Copy, Debug)]
pub struct SliderTicks {
    min: f64,
    max: f64,
    step: f64,
    count: u32,
}
impl SliderTicks {
    /// Reject nonfinite, indistinguishable or too numerous ticks before rendering.
    pub fn new(min: f64, max: f64, step: f64) -> Option<Self> {
        slider_value(min, min, max, step)?;
        let ratio = (max - min) / step;
        if !ratio.is_finite() || ratio > 16_777_216. || min + step <= min || max - step >= max {
            return None;
        }
        let r = ratio.round();
        let count = if (ratio - r).abs() <= f64::EPSILON * ratio.abs() * 4. {
            r
        } else {
            ratio.ceil()
        }
        .max(1.) as u32;
        Some(Self {
            min,
            max,
            step,
            count,
        })
    }
    /// Last tick index, including a possibly short final interval.
    pub fn count(self) -> u32 {
        self.count
    }
    /// Domain value of an index (the last index is exactly max).
    pub fn value(self, index: u32) -> Option<f64> {
        if index > self.count {
            return None;
        }
        Some(if index == self.count {
            self.max
        } else {
            self.min + f64::from(index) * self.step
        })
    }
    /// Nearest tick to a finite value.
    pub fn index(self, value: f64) -> Option<u32> {
        if !value.is_finite() {
            return None;
        }
        if value <= self.min {
            return Some(0);
        }
        if value >= self.max {
            return Some(self.count);
        }
        let index = (((value - self.min) / self.step).round() as u32).min(self.count - 1);
        let lower = self.value(index)?;
        Some(if self.max - value < (lower - value).abs() {
            self.count
        } else {
            index
        })
    }
}
/// Results are current only if both the query and the host request generation match.
pub fn results_current_generation(
    query: &str,
    generation: u64,
    result_query: &str,
    result_generation: u64,
) -> bool {
    generation == result_generation && results_current(query, result_query)
}
