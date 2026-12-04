//! Line 16 of the catalogue: Ring (R5 ring 4, "Conclusão em verde").
use crate::theme::{colour, text_style};
use crate::{Node, Theme, Tone, icons};
use rune as r;
use std::f32::consts::TAU;
use sync_labs_ui_tokens::{self as tok, Rgba};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RingSize {
    /// `SIZE.ring_large` 76/8, percentage in `headline` at 700 (the Hoje "Semana" tile).
    Large,
    /// `SIZE.ring_small` 56/6, percentage in `callout_strong` (project cards).
    Small,
}

/// A progress ring: track all round, accent arc from 12 o'clock clockwise, the percentage
/// inside; at 100% the arc turns `live` and the percentage becomes the check in `green_text`.
/// The app moves it (`behavior::tween::Tween`, `TWEEN.ring`, from the previous value).
///
/// ```
/// use sync_labs_ui_rune::{Ring, RingSize, Accent, Theme};
/// let t = Theme::new(false, Accent::Blue);
/// let _ = Ring::new("progress", 0.5, RingSize::Large, "Progresso").build(&t);
/// ```
pub struct Ring {
    key: String,
    value: f32,
    shown: Option<f32>,
    size: RingSize,
    label: String,
    on_tile: bool,
    reduced: bool,
    indeterminate: bool,
}
impl Ring {
    /// `value` 0 to 1 is what a screen reader hears (progress bar 0–100), with `label`.
    pub fn new(
        key: impl Into<String>,
        value: f32,
        size: RingSize,
        label: impl Into<String>,
    ) -> Ring {
        Ring {
            key: key.into(),
            value,
            shown: None,
            size,
            label: label.into(),
            on_tile: false,
            reduced: false,
            indeterminate: false,
        }
    }
    /// No known progress yet: draw a neutral indicator without announcing a number.
    pub fn indeterminate(mut self, on: bool) -> Self {
        self.indeterminate = on;
        self
    }
    /// The value drawn now, 0 to 1 (default: the value).
    pub fn shown(mut self, v: f32) -> Self {
        self.shown = Some(v);
        self
    }
    /// On a tile the track is `page`; on a card (default) it is `tile` (arc ≥ 3:1 on both).
    pub fn on_tile(mut self, on: bool) -> Self {
        self.on_tile = on;
        self
    }
    /// Pass `Ctx::reduced_motion`: the value shows on the first frame.
    pub fn reduced_motion(mut self, on: bool) -> Self {
        self.reduced = on;
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let shown = fraction(if self.indeterminate {
            0.
        } else if self.reduced {
            self.value
        } else {
            self.shown.unwrap_or(self.value)
        });
        let ([s, w], check, ink) = match self.size {
            RingSize::Large => (
                tok::SIZE.ring_large,
                24.,
                tok::Text {
                    weight: tok::TYPE.number.weight,
                    tracking: tok::TYPE.body.tracking,
                    tnum: true,
                    ..tok::TYPE.headline
                },
            ),
            RingSize::Small => (
                tok::SIZE.ring_small,
                18.,
                tok::Text {
                    tracking: tok::TYPE.body.tracking,
                    tnum: true,
                    ..tok::TYPE.callout_strong
                },
            ),
        };
        let (track, arc_c, text_c) = paint(q, shown, self.on_tile);
        let (h, rad) = (s / 2., (s - w) / 2.);
        let at = |a: f32| [h + rad * a.sin(), h - rad * a.cos()];
        let points = |a0: f32, sweep: f32| {
            let n = ((sweep / (TAU / 96.)).ceil() as usize).max(1);
            (0..=n)
                .map(|i| at(a0 + sweep * i as f32 / n as f32))
                .collect::<Vec<_>>()
        };
        let mut shape = r::Shape::new().stroke_with(
            points(0., TAU)[..96].to_vec(),
            true,
            w,
            r::LineCap::Butt,
            colour(track),
        );
        match arc(shown, rad, w) {
            Some((_, sweep)) if sweep >= TAU => {
                shape = shape.stroke_with(
                    points(0., TAU)[..96].to_vec(),
                    true,
                    w,
                    r::LineCap::Butt,
                    colour(arc_c),
                )
            }
            Some((a0, sweep)) => {
                shape = shape.stroke_with(
                    points(a0, sweep),
                    false,
                    w,
                    r::LineCap::Round,
                    colour(arc_c),
                )
            }
            None => {}
        }
        let key = self.key;
        let inside = if self.indeterminate {
            r::text("–")
                .key(format!("{key}-label"))
                .font(text_style(ink))
                .color(colour(q.text2))
        } else if full(shown) {
            r::icon(icons::VISTO.rune_icon(), check)
                .key(format!("{key}-check"))
                .color(colour(text_c))
        } else {
            r::text(format!("{}%", percent(shown)))
                .key(format!("{key}-label"))
                .font(text_style(ink))
                .color(colour(text_c))
        };
        let mut el = r::row()
            .key(key.clone())
            .size(s, s)
            .center()
            .role("progressbar")
            .label(self.label)
            .child(
                r::canvas(shape)
                    .key(format!("{key}-shape"))
                    .pin(Some(0.), Some(0.), Some(0.), Some(0.))
                    .a11y_hidden(),
            )
            .child(inside.a11y_hidden());
        if !self.indeterminate {
            el = el.range_value(f64::from(percent(fraction(self.value))), 0., 100.);
        } else {
            el = el.description("Progresso indeterminado");
        }
        Node::from_el(el)
    }
}

fn fraction(v: f32) -> f32 {
    if v.is_nan() { 0. } else { v.clamp(0., 1.) }
}

fn percent(v: f32) -> f32 {
    if full(v) {
        100.
    } else {
        (v * 100.).round().min(99.)
    }
}

fn full(shown: f32) -> bool {
    shown >= 1.
}

/// Track, arc and inner ink for the shown value.
pub(crate) fn paint(q: &Tone, shown: f32, on_tile: bool) -> (Rgba, Rgba, Rgba) {
    let track = if on_tile { q.page } else { q.tile };
    if full(shown) {
        (track, q.live, q.green_text)
    } else {
        (track, q.accent, q.text)
    }
}

/// The arc at progress `p` on radius `r` and width `w`: start angle and sweep in radians,
/// clockwise from 12 o'clock. The round cap stays inside the value (the accepted HTML shortens
/// the dash by `w` and turns it `w/2` in), so 99% still shows a gap; 100% closes; 0% draws nothing.
pub(crate) fn arc(p: f32, r: f32, w: f32) -> Option<(f32, f32)> {
    if p <= 0. {
        return None;
    }
    if p >= 1. {
        return Some((0., TAU));
    }
    let len = (TAU * r * p - w).max(0.01);
    Some(((w / 2.) / r, len / r))
}
