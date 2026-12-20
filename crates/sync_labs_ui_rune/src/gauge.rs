//! Read-only measurement with a host-supplied bounded range.
use crate::theme::{colour, text_style};
use crate::{Node, Theme};
use rune as r;
use sync_labs_ui_core::chart::Scale;
use sync_labs_ui_tokens as tok;

/// A passive bounded measurement. The host supplies the actual range and value; no progress or
/// thresholds are inferred. Missing, nonfinite and out-of-range observations never place a needle.
/// A reversed, equal or nonfinite range is invalid. Values and valid range endpoints remain visible.
///
/// ```
/// use sync_labs_ui_rune::{Gauge, Theme, Accent};
/// let _ = Gauge::new("pressure", "Pressure", -20., 80., Some(30.))
///     .build(&Theme::new(false, Accent::Blue));
/// ```
pub struct Gauge {
    key: String,
    label: String,
    min: f64,
    max: f64,
    value: Option<f64>,
}

pub(crate) fn valid_range(min: f64, max: f64) -> bool {
    min.is_finite() && max.is_finite() && min < max
}

pub(crate) fn bounded_position(min: f64, max: f64, value: f64) -> Option<f64> {
    if !valid_range(min, max) || !value.is_finite() || value < min || value > max {
        return None;
    }
    let span = max - min;
    if span.is_finite() {
        Some(((value - min) / span).clamp(0., 1.))
    } else {
        Scale::new([Some(min), Some(max)], false)?.position(value)
    }
}

fn number(value: f64) -> String {
    let plain = value.to_string();
    if plain.len() > 20 {
        format!("{value:e}")
    } else {
        plain
    }
}

impl Gauge {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        min: f64,
        max: f64,
        value: Option<f64>,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            min,
            max,
            value,
        }
    }

    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key;
        let valid = valid_range(self.min, self.max);
        let value = self.value.filter(|v| v.is_finite());
        let position = value.and_then(|v| bounded_position(self.min, self.max, v));
        let value_text = value.map(number).unwrap_or_else(|| "Sem dado".into());
        let status = if !valid {
            Some("Intervalo inválido")
        } else if value.is_some() && position.is_none() {
            Some("Fora do intervalo")
        } else {
            None
        };
        let value_spoken =
            status.map_or_else(|| value_text.clone(), |s| format!("{value_text}. {s}"));
        let range_description = if valid {
            format!("Intervalo: {} a {}", number(self.min), number(self.max))
        } else {
            "Intervalo inválido".into()
        };
        // Rune has no meter role at the pinned revision. A named passive group carries the
        // bounded numerical range and textual reading without an interactive or progress role.
        let mut root = r::col()
            .key(key.clone())
            .role("group")
            .label(self.label.clone())
            .description(range_description)
            .a11y_value(value_spoken)
            .w_full()
            .gap(tok::SPACE.s)
            .padding(tok::SPACE.m)
            .radius(tok::RADIUS.card)
            .border(1., colour(q.sep))
            .fill(colour(q.card))
            .child(
                r::text(self.label)
                    .font(text_style(tok::TYPE.section))
                    .color(colour(q.text))
                    .wrap_anywhere()
                    .min_w(0.)
                    .shrink()
                    .a11y_hidden(),
            );
        if position.is_some()
            && let Some(value) = value
        {
            root = root.range_value(value, self.min, self.max);
        }
        let at = |fraction: f64, radius: f32| {
            let angle = std::f32::consts::PI * fraction as f32;
            [100. - radius * angle.cos(), 94. - radius * angle.sin()]
        };
        // Fill the annular half-disc in one pass, so translucent track ink does not
        // accumulate at the joints of separate stroke segments.
        let mut arc: Vec<_> = (0..=64).map(|n| at(f64::from(n) / 64., 80.)).collect();
        arc.extend((0..=64).rev().map(|n| at(f64::from(n) / 64., 68.)));
        let track = r::Shape::new().fill(arc, colour(q.fill2));
        let mut plot = r::el()
            .key(format!("{key}-plot"))
            .w_full()
            .max_w(200.)
            .h(112.)
            .min_w(0.)
            .shrink()
            .a11y_hidden()
            .child(
                r::canvas(track.view_box(200., 112.))
                    .w_full()
                    .h_full()
                    .a11y_hidden(),
            );
        if let Some(position) = position {
            let needle = r::Shape::new().line(
                [100., 94.],
                at(position, 66.),
                4.,
                r::LineCap::Round,
                colour(q.accent_text),
            );
            plot = plot.child(
                r::canvas(needle.view_box(200., 112.))
                    .key(format!("{key}-needle"))
                    .pin(Some(0.), Some(0.), Some(0.), Some(0.))
                    .a11y_hidden(),
            );
        }
        let mut reading = r::col().w_full().center().gap(tok::SPACE.xs).child(plot);
        if valid {
            let endpoint = |id: &str, v: f64| {
                r::text(number(v))
                    .key(format!("{key}-{id}"))
                    .font(text_style(tok::TYPE.caption))
                    .color(colour(q.text2))
                    .grow(1.)
                    .min_w(0.)
                    .shrink()
                    .wrap_anywhere()
                    .a11y_hidden()
            };
            reading = reading.child(
                r::row()
                    .w_full()
                    .max_w(200.)
                    .gap(tok::SPACE.s)
                    .child(endpoint("min", self.min))
                    .child(endpoint("max", self.max).align(r::Align::End)),
            );
        }
        reading = reading.child(
            r::text(value_text)
                .key(format!("{key}-value"))
                .font(text_style(tok::TYPE.headline))
                .color(colour(q.text))
                .w_full()
                .min_w(0.)
                .shrink()
                .wrap_anywhere()
                .align(r::Align::Center)
                .a11y_hidden(),
        );
        if let Some(status) = status {
            reading = reading.child(
                r::text(status)
                    .key(format!("{key}-status"))
                    .font(text_style(tok::TYPE.caption))
                    .color(colour(q.text2))
                    .wrap_anywhere()
                    .a11y_hidden(),
            );
        }
        Node::from_el(root.child(reading))
    }
}

#[cfg(test)]
mod tests {
    use super::bounded_position;

    #[test]
    fn gauge_positions_endpoints_midpoint_and_extreme_ranges() {
        assert_eq!(bounded_position(-20., 80., -20.), Some(0.));
        assert_eq!(bounded_position(-20., 80., 30.), Some(0.5));
        assert_eq!(bounded_position(-20., 80., 80.), Some(1.));
        assert_eq!(bounded_position(-f64::MAX, f64::MAX, 0.), Some(0.5));
        assert_eq!(bounded_position(0., 1., 2.), None);
        assert_eq!(bounded_position(1., 1., 1.), None);
        assert_eq!(bounded_position(0., 1., f64::NAN), None);
    }
}
