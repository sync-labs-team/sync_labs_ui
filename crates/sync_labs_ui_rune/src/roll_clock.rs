//! Line 23 of the catalogue: RollClock (R5 roll-clock 2, "Dígitos em caixinhas"), on the kit's
//! `RollingText`.
use crate::theme::{colour, kit, text_style};
use crate::{Node, Theme};
use rune as r;
use rune_kit as rk;
use sync_labs_ui_tokens as tok;

/// The stagger per changed digit, as the kit's `RollingText` adds it (its constant, not a token).
const STAGGER: f32 = 0.03;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockSize {
    /// `TYPE.clock` 12 in `text2` (the "Trabalhando agora" card).
    Small,
    /// `TYPE.clock_l` 18 in `text` (the task panel).
    Large,
}

/// How long an agent has been working: each digit in a `fill` box (radius `check`, 2 inside,
/// 2 apart), the ones that change rolling up on `SPRING.slide`, right to left 0.03 s apart.
/// Under reduced motion Rune crossfades them. The app passes `behavior::mmss::format` and draws
/// nothing before the start. Keys: `key`; digit boxes "{key}-d{i}", counted from the right.
///
/// ```
/// use sync_labs_ui_rune::{RollClock, ClockSize, Accent, Theme};
/// let t = Theme::new(false, Accent::Blue);
/// let _ = RollClock::elapsed("clock", 3600, ClockSize::Large, "Uma hora").reduced_motion(true).build(&t);
/// ```
pub struct RollClock {
    key: String,
    text: String,
    size: ClockSize,
    label: String,
    reduced: bool,
}
impl RollClock {
    /// `label` is what a screen reader hears, without the seconds ("trabalhando há 12 minutos").
    pub fn new(
        key: impl Into<String>,
        text: impl Into<String>,
        size: ClockSize,
        label: impl Into<String>,
    ) -> RollClock {
        RollClock {
            key: key.into(),
            text: text.into(),
            size,
            label: label.into(),
            reduced: false,
        }
    }
    /// Formats elapsed seconds, preserving minutes above 59.
    pub fn elapsed(
        key: impl Into<String>,
        seconds: u64,
        size: ClockSize,
        label: impl Into<String>,
    ) -> Self {
        Self::new(key, sync_labs_ui_core::mmss::format(seconds), size, label)
    }
    /// Show stable glyphs immediately when the host asks for reduced motion.
    pub fn reduced_motion(mut self, on: bool) -> Self {
        self.reduced = on;
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let (ty, ink) = match self.size {
            ClockSize::Small => (tok::TYPE.clock, q.text2),
            ClockSize::Large => (tok::TYPE.clock_l, q.text),
        };
        // Accepted `.x-clock .x-slot { letter-spacing: 0 }`.
        let font = text_style(tok::Text { tracking: 0., ..ty });
        let slide = tok::SPRING.slide;
        let key = self.key;
        let chars: Vec<char> = self.text.chars().collect();
        let n = chars.len();
        let cells = chars.into_iter().enumerate().map(|(i, c)| {
            // Counted from the right, so a key keeps its column when "99:59" becomes "100:00".
            let at = n - 1 - i;
            if !c.is_ascii_digit() {
                return r::text(c.to_string())
                    .font(font)
                    .color(colour(ink))
                    .a11y_hidden();
            }
            // Changes run from the right (an odometer), so the column is the stagger rank.
            let spring = r::Spring::new(slide.duration + STAGGER * at.min(6) as f32, slide.bounce);
            r::row()
                .key(format!("{key}-d{at}"))
                .fill(colour(q.fill))
                .radius(tok::RADIUS.check)
                .px(tok::SPACE.xxs)
                .child(if self.reduced {
                    r::text(c.to_string()).font(font).color(colour(ink))
                } else {
                    rk::RollingText::new(format!("{key}-g{at}"), c.to_string())
                        .font(font)
                        .color(colour(ink))
                        .spring(spring)
                        .build(kit(t))
                })
                .a11y_hidden()
        });
        Node::from_el(
            r::row()
                .key(key.clone())
                .label(self.label)
                .a11y_value(self.text)
                .h(ty.line)
                .gap(tok::SPACE.xxs)
                .children(cells),
        )
    }
}
