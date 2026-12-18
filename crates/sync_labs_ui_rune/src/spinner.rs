use crate::theme::{colour, text_style};
use crate::{Node, Theme};
use rune as r;
use sync_labs_ui_tokens as tok;
/// Indeterminate circular indicator. A host tick can update phase; reduced motion keeps the
/// arc static. No percentage or numeric range is exposed.
/// ```
/// use sync_labs_ui_rune::{Spinner,Theme,Accent};
/// let _=Spinner::new("load","Loading").size(24.).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Spinner {
    key: String,
    label: String,
    size: f32,
    phase: f32,
    reduced: bool,
    stacked: bool,
}
impl Spinner {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            size: 24.,
            phase: 0.,
            reduced: false,
            stacked: false,
        }
    }
    pub fn size(mut self, size: f32) -> Self {
        self.size = if size.is_finite() {
            size.clamp(12., 96.)
        } else {
            24.
        };
        self
    }
    pub fn phase(mut self, p: f32) -> Self {
        self.phase = if p.is_finite() { p.rem_euclid(1.) } else { 0. };
        self
    }
    pub fn reduced_motion(mut self, on: bool) -> Self {
        self.reduced = on;
        self
    }
    /// Place the loading arc above its centered label. The default is inline.
    pub fn stacked(mut self, on: bool) -> Self {
        self.stacked = on;
        self
    }
    fn resolved_angle(&self) -> f32 {
        if self.reduced {
            0.
        } else {
            self.phase * std::f32::consts::TAU
        }
    }
    /// The ring alone, keyed "{key}-arc" and hidden from readers: for a host that names the
    /// state itself (a list's loading status).
    pub(crate) fn arc(&self, t: &Theme) -> r::El {
        let q = t.tone();
        let s = self.size;
        let radius = s / 2. - 2.;
        let phase = self.resolved_angle();
        let points = |start: f32, sweep: f32, n: u16| {
            (0..=n)
                .map(|i| {
                    let a = start + sweep * f32::from(i) / f32::from(n);
                    [s / 2. + radius * a.cos(), s / 2. + radius * a.sin()]
                })
                .collect::<Vec<_>>()
        };
        let (offset, sweep) = crate::ring::arc(0.33, radius, 3.).unwrap();
        let shape = r::Shape::new()
            .stroke_with(
                points(0., std::f32::consts::TAU, 48)[..48].to_vec(),
                true,
                3.,
                r::LineCap::Butt,
                colour(q.fill2),
            )
            .stroke_with(
                points(phase + offset, sweep, 20),
                false,
                3.,
                r::LineCap::Round,
                colour(q.accent),
            );
        r::canvas(shape)
            .key(format!("{}-arc", self.key))
            .size(s, s)
            .a11y_hidden()
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let arc = self.arc(t);
        let layout = if self.stacked {
            r::col().center()
        } else {
            r::row().center_y()
        };
        Node::from_el(
            layout
                .key(self.key.clone())
                .role("status")
                .label(self.label.clone())
                .busy(true)
                .gap(if self.stacked {
                    tok::SPACE.m
                } else {
                    tok::SPACE.s
                })
                .child(arc)
                .child(
                    r::text(self.label)
                        .font(text_style(if self.stacked {
                            tok::TYPE.body_strong
                        } else {
                            tok::TYPE.body
                        }))
                        .color(colour(if self.stacked { q.text } else { q.text2 }))
                        .align(if self.stacked {
                            r::Align::Center
                        } else {
                            r::Align::Start
                        })
                        .wrap()
                        .a11y_hidden(),
                ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn h_61_spinner_phase_normalizes_and_reduced_freezes_angle() {
        let angle = |phase, reduced| {
            Spinner::new("busy", "Loading")
                .phase(phase)
                .reduced_motion(reduced)
                .resolved_angle()
        };
        let tau = std::f32::consts::TAU;
        for (phase, fraction) in [(0.25, 0.25), (-0.25, 0.75), (1.25, 0.25)] {
            assert!((angle(phase, false) - tau * fraction).abs() < 1e-6);
            assert_eq!(angle(phase, true), 0.);
        }
        assert_eq!(angle(f32::NAN, false), 0.);
        assert_eq!(angle(f32::INFINITY, false), 0.);
    }
}
