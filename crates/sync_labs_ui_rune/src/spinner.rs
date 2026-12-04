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
}
impl Spinner {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            size: 24.,
            phase: 0.,
            reduced: false,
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
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let s = self.size;
        let radius = s / 2. - 2.;
        let phase = if self.reduced {
            0.
        } else {
            self.phase * std::f32::consts::TAU
        };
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
        Node::from_el(
            r::row()
                .key(self.key.clone())
                .role("status")
                .label(self.label.clone())
                .busy(true)
                .center_y()
                .gap(tok::SPACE.s)
                .child(
                    r::canvas(shape)
                        .key(format!("{}-arc", self.key))
                        .size(s, s)
                        .a11y_hidden(),
                )
                .child(
                    r::text(self.label)
                        .font(text_style(tok::TYPE.body))
                        .color(colour(q.text2))
                        .wrap()
                        .a11y_hidden(),
                ),
        )
    }
}
