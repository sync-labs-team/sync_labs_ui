//! Line 18 of the catalogue: ProgressBar (R6 progress-bar 4, "Conclusão em verde"). Built from
//! `r::row`: the kit's `Progress` has fixed colours and does not move its fill (falta 23).
use crate::theme::{colour, spring, text_style};
use crate::{Node, Theme, icons};
use rune as r;
use sync_labs_ui_tokens as tok;

/// Bar height on a board card (v5:216) and in the task panel (v5:417): not tokens.
pub(crate) const CARD_H: f32 = 4.;
pub(crate) const PANEL_H: f32 = 6.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarSize {
    /// 4 high, the "2/3" count at its right (a board card).
    Card,
    /// 6 high and the full width; the count goes in the panel's heading (`ProgressBar::count`).
    Panel,
}

/// A checklist's progress: the done share of a `tile` track in the accent, moving on
/// `SPRING.fill`; all done turns it `live` and the count a check and "n/n" in `green_text`.
/// Without a checklist the app draws none. Keys: `key` (the track, the progress bar);
/// "{key}-fill"; "{key}-text" and "{key}-check" (the card count); "{key}-count-text" and
/// "{key}-count-check" (the panel count).
///
/// ```
/// use sync_labs_ui_rune::{ProgressBar, BarSize, Accent, Theme};
/// let t = Theme::new(false, Accent::Blue);
/// let _ = ProgressBar::new("items", 2, 3, BarSize::Card, "Itens").build(&t);
/// ```
pub struct ProgressBar {
    key: String,
    done: usize,
    total: usize,
    size: BarSize,
    label: String,
    spoken: Option<String>,
    reduced: bool,
    indeterminate: bool,
}
impl ProgressBar {
    /// `label` names the bar for a screen reader ("Checklist de ALF-15").
    pub fn new(
        key: impl Into<String>,
        done: usize,
        total: usize,
        size: BarSize,
        label: impl Into<String>,
    ) -> ProgressBar {
        ProgressBar {
            key: key.into(),
            done: done.min(total),
            total,
            size,
            label: label.into(),
            spoken: None,
            reduced: false,
            indeterminate: false,
        }
    }
    /// An operation with no known total. No numeric range is exposed.
    pub fn indeterminate(mut self, on: bool) -> Self {
        self.indeterminate = on;
        self
    }
    /// What a screen reader says for the value ("2 de 3 itens"), from the app.
    pub fn spoken(mut self, text: impl Into<String>) -> Self {
        self.spoken = Some(text.into());
        self
    }
    /// Pass `Ctx::reduced_motion`: the value and colour land at once.
    pub fn reduced_motion(mut self, on: bool) -> Self {
        self.reduced = on;
        self
    }
    fn full(&self) -> bool {
        !self.indeterminate && self.total > 0 && self.done == self.total
    }
    /// The count; its parts are keyed "{prefix}-check" and "{prefix}-text".
    fn label_el(&self, t: &Theme, prefix: &str) -> r::El {
        let q = t.tone();
        let full = self.full();
        let ink = if full { q.green_text } else { q.text2 };
        let token = match self.size {
            BarSize::Card => tok::TYPE.caption,
            BarSize::Panel => tok::Text {
                weight: tok::TYPE.caption_strong.weight,
                ..tok::TYPE.caption
            },
        };
        let mut row = r::row()
            .key(format!("{prefix}-label"))
            .center_y()
            .gap(tok::SPACE.xxs)
            .a11y_hidden();
        if full {
            row = row.child(
                r::icon(icons::VISTO.rune_icon(), tok::ICON.sm)
                    .key(format!("{prefix}-check"))
                    .color(colour(ink)),
            );
        }
        row.child(
            r::text(if self.indeterminate {
                "–".to_owned()
            } else {
                format!("{}/{}", self.done, self.total)
            })
            .key(format!("{prefix}-text"))
            .font(text_style(token))
            .color(colour(ink)),
        )
    }
    /// The count for the panel's "Checklist" heading.
    pub fn count(&self, t: &Theme) -> Node {
        Node::from_el(self.label_el(t, &format!("{}-count", self.key)))
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key.clone();
        let share = if self.indeterminate {
            0.33
        } else if self.total == 0 {
            0.
        } else {
            self.done as f32 / self.total as f32
        };
        let paint = if self.full() { q.live } else { q.accent };
        let motion = if self.reduced {
            r::Spring::NONE
        } else {
            spring(tok::SPRING.fill)
        };
        let h = match self.size {
            BarSize::Card => CARD_H,
            BarSize::Panel => PANEL_H,
        };
        let mut bar = r::row()
            .key(key.clone())
            .role("progressbar")
            .label(self.label.clone())
            .h(h)
            .radius(tok::RADIUS.pill)
            .clip_rounded(tok::RADIUS.pill)
            .fill(colour(q.tile))
            .child(
                r::el()
                    .key(format!("{key}-fill"))
                    .h_full()
                    .w_frac(share)
                    .radius(tok::RADIUS.pill)
                    .fill(colour(paint))
                    .motion(motion)
                    .a11y_hidden(),
            );
        if !self.indeterminate {
            bar = bar
                .range_value(self.done as f64, 0., self.total.max(1) as f64)
                .a11y_value(
                    self.spoken
                        .clone()
                        .unwrap_or_else(|| format!("{}/{}", self.done, self.total)),
                );
        } else {
            bar = bar.description("Progresso indeterminado");
            if let Some(value) = &self.spoken {
                bar = bar.a11y_value(value.clone());
            }
        }
        match self.size {
            BarSize::Panel => Node::from_el(bar.w_full()),
            BarSize::Card => {
                let label = self.label_el(t, &key);
                Node::from_el(
                    r::row()
                        .key(format!("{key}-row"))
                        .w_full()
                        .center_y()
                        .gap(tok::SPACE.s)
                        .child(bar.grow(1.))
                        .child(label),
                )
            }
        }
    }
}
