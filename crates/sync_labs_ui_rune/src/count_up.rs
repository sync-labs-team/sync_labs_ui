//! Line 16 of the catalogue: CountUp (R5 count-up 1, "Conta ao abrir e ao mudar").
use crate::theme::{colour, text_style};
use crate::{Node, Theme};
use rune as r;
use sync_labs_ui_tokens as tok;

/// A big number (`TYPE.number`, tabular figures) that counts to its value. The app keeps the
/// count (`behavior::tween::Tween`, `TWEEN.count`: from 0 when the screen opens, from the shown
/// number when the value changes) and passes the rounded number it reads in `poll`.
///
/// ```
/// use sync_labs_ui_rune::{CountUp, Accent, Theme};
/// let t = Theme::new(false, Accent::Blue);
/// let _ = CountUp::signed("balance", -42).shown_signed(-5).label("Saldo").build(&t);
/// ```
pub struct CountUp {
    key: String,
    value: i128,
    shown: Option<i128>,
    label: Option<String>,
    reduced: bool,
}
impl CountUp {
    pub fn new(key: impl Into<String>, value: u64) -> CountUp {
        CountUp {
            key: key.into(),
            value: i128::from(value),
            shown: None,
            label: None,
            reduced: false,
        }
    }
    /// Signed display, retaining the full signed integer range.
    pub fn signed(key: impl Into<String>, value: i64) -> Self {
        Self {
            value: i128::from(value),
            ..Self::new(key, 0)
        }
    }
    /// The signed intermediate value supplied by the host.
    pub fn shown_signed(mut self, n: i64) -> Self {
        self.shown = Some(i128::from(n));
        self
    }
    /// The number on screen now (default: the value).
    pub fn shown(mut self, n: u64) -> Self {
        self.shown = Some(i128::from(n));
        self
    }
    /// Read as "<label>: <value>": a screen reader hears only the final value, never a step.
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    /// Pass `Ctx::reduced_motion`: the value shows on the first frame.
    pub fn reduced_motion(mut self, on: bool) -> Self {
        self.reduced = on;
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let n = if self.reduced {
            self.value
        } else {
            self.shown.unwrap_or(self.value)
        };
        let said = match self.label {
            Some(l) => format!("{l}: {}", self.value),
            None => self.value.to_string(),
        };
        Node::from_el(
            r::text(n.to_string())
                .key(self.key)
                .font(text_style(tok::TYPE.number))
                .color(colour(t.tone().text))
                .wrap_anywhere()
                .min_w(0.)
                .shrink()
                .label(said)
                .a11y_value(self.value.to_string()),
        )
    }
}
