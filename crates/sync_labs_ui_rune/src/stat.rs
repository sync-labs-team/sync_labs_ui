use crate::theme::{colour, text_style};
use crate::{Freshness, Node, StatusKind, StatusPill, Theme};
use rune as r;
use sync_labs_ui_tokens as tok;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrendDirection {
    Up,
    Down,
    Flat,
}
#[derive(Clone, Debug)]
pub struct Trend {
    pub direction: TrendDirection,
    pub label: String,
}
impl Trend {
    pub fn new(direction: TrendDirection, label: impl Into<String>) -> Self {
        Self {
            direction,
            label: label.into(),
        }
    }
}
/// Complete host-supplied KPI; missing is not zero and trend is not computed here.
/// ```
/// use sync_labs_ui_rune::{Stat,Theme,Accent};
/// let _=Stat::new("stat","Items","0").build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Stat {
    key: String,
    label: String,
    value: Option<String>,
    detail: Option<String>,
    trend: Option<Trend>,
    freshness: Option<Freshness>,
    origin: Option<(String, String)>,
}
impl Stat {
    pub fn new(key: impl Into<String>, label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            value: Some(value.into()),
            detail: None,
            trend: None,
            freshness: None,
            origin: None,
        }
    }
    pub fn missing(mut self) -> Self {
        self.value = None;
        self
    }
    pub fn detail(mut self, d: impl Into<String>) -> Self {
        self.detail = Some(d.into());
        self
    }
    pub fn trend(mut self, v: Option<Trend>) -> Self {
        self.trend = v;
        self
    }
    pub fn freshness(mut self, v: Freshness) -> Self {
        self.freshness = Some(v);
        self
    }
    pub fn origin(mut self, source: impl Into<String>, time: impl Into<String>) -> Self {
        self.origin = Some((source.into(), time.into()));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let value = self.value.as_deref().unwrap_or("Ausente");
        let mut root = r::col()
            .key(self.key.clone())
            .role("group")
            .label(self.label.clone())
            .a11y_value(value.to_owned())
            .w_full()
            .gap(tok::SPACE.s)
            .padding(tok::SPACE.m)
            .radius(tok::RADIUS.card)
            .fill(colour(q.card))
            .child(
                r::text(self.label)
                    .font(text_style(tok::TYPE.caption_strong))
                    .color(colour(q.text2))
                    .wrap()
                    .a11y_hidden(),
            )
            .child(
                r::text(value)
                    .key(format!("{}-value", self.key))
                    .font(text_style(tok::TYPE.number))
                    .color(colour(q.text))
                    .wrap()
                    .a11y_hidden(),
            );
        if let Some(d) = self.detail {
            root = root.child(r::text(d).color(colour(q.text2)).wrap());
        }
        if let Some(trend) = self.trend {
            let (symbol, ink) = match trend.direction {
                TrendDirection::Up => ("↑", q.green_text),
                TrendDirection::Down => ("↓", q.red_text),
                TrendDirection::Flat => ("→", q.text2),
            };
            root = root.child(
                r::text(format!("{symbol} {}", trend.label))
                    .key(format!("{}-trend", self.key))
                    .color(colour(ink))
                    .wrap(),
            );
        }
        if let Some(f) = self.freshness {
            let mut pill = StatusPill::new(
                format!("{}-freshness", self.key),
                "Frescor",
                StatusKind::Neutral,
            )
            .freshness(f)
            .plain();
            if let Some((source, time)) = self.origin {
                pill = pill.origin(source, time);
            }
            root = root.child(pill.build(t).el);
        } else if let Some((source, time)) = self.origin {
            root = root.child(
                r::text(format!("Origem: {source} · {time}"))
                    .color(colour(q.text2))
                    .wrap(),
            );
        }
        Node::from_el(root)
    }
}
/// Alternate component name for a statistic.
pub type Kpi = Stat;
