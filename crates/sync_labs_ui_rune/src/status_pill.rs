use crate::theme::{colour, text_style};
use crate::{Node, Theme};
use rune as r;
use sync_labs_ui_tokens as tok;

/// Semantic status independent of data availability.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatusKind {
    #[default]
    Neutral,
    Success,
    Warn,
    Error,
}
/// Host-reported acquisition state. Never inferred from the timestamp or numeric value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Freshness {
    #[default]
    Current,
    Stale,
    Missing,
    Loading,
    Error,
    Offline,
}
impl Freshness {
    pub fn label(self) -> &'static str {
        match self {
            Self::Current => "Atual",
            Self::Stale => "Atrasado",
            Self::Missing => "Ausente",
            Self::Loading => "Carregando",
            Self::Error => "Erro",
            Self::Offline => "Offline",
        }
    }
    pub fn kind(self) -> StatusKind {
        match self {
            Self::Current => StatusKind::Success,
            Self::Stale => StatusKind::Warn,
            Self::Error | Self::Offline => StatusKind::Error,
            _ => StatusKind::Neutral,
        }
    }
}
fn inks(t: &Theme, k: StatusKind, outlined: bool) -> (tok::Rgba, tok::Rgba, &'static str) {
    let q = t.tone();
    if outlined {
        match k {
            StatusKind::Neutral => (q.card, q.text, "·"),
            StatusKind::Success => (q.card, q.green_text, "✓"),
            StatusKind::Warn => (q.card, q.text, "!"),
            StatusKind::Error => (q.card, q.red_text, "×"),
        }
    } else {
        match k {
            StatusKind::Neutral => (q.fill, q.text, "·"),
            StatusKind::Success => (q.live, q.on_status, "✓"),
            StatusKind::Warn => (q.orange, q.on_status, "!"),
            StatusKind::Error => (q.red, q.on_status, "×"),
        }
    }
}
/// Passive status with explicit freshness, observation text and value (including zero).
/// ```
/// use sync_labs_ui_rune::{StatusPill,StatusKind,Freshness,Accent,Theme};
/// let _=StatusPill::new("status","Source",StatusKind::Neutral).freshness(Freshness::Missing).value(None).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct StatusPill {
    key: String,
    label: String,
    kind: StatusKind,
    freshness: Option<Freshness>,
    value: Option<String>,
    has_value: bool,
    outlined: bool,
    plain: bool,
    origin: Option<(String, String)>,
}
impl StatusPill {
    pub fn new(key: impl Into<String>, label: impl Into<String>, kind: StatusKind) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            kind,
            freshness: None,
            value: None,
            has_value: false,
            outlined: false,
            plain: false,
            origin: None,
        }
    }
    /// Opt into badge-status option 2 (`badge-status-2.html`, `.status-pill`):
    /// card fill with a border in the semantic text colour.
    pub fn outlined(mut self) -> Self {
        self.outlined = true;
        self
    }
    pub(crate) fn plain(mut self) -> Self {
        self.plain = true;
        self
    }
    pub fn freshness(mut self, v: Freshness) -> Self {
        self.freshness = Some(v);
        self.kind = v.kind();
        self
    }
    pub fn value(mut self, v: Option<&str>) -> Self {
        self.value = v.map(str::to_owned);
        self.has_value = true;
        self
    }
    pub fn origin(mut self, source: impl Into<String>, observed: impl Into<String>) -> Self {
        self.origin = Some((source.into(), observed.into()));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let (fill, ink, symbol) = if self.plain {
            (tok::Rgba(0, 0, 0, 0), q.text2, "·")
        } else {
            inks(t, self.kind, self.outlined)
        };
        let status = self
            .freshness
            .map(Freshness::label)
            .unwrap_or(self.label.as_str());
        let value = if self.has_value {
            Some(self.value.as_deref().unwrap_or("Ausente"))
        } else {
            None
        };
        let mut spoken = status.to_owned();
        if let Some(v) = value {
            spoken.push_str(&format!(" · {v}"));
        }
        if let Some((source, observed)) = &self.origin {
            spoken.push_str(&format!(" · Origem: {source} · {observed}"));
        }
        let mut root = r::col()
            .key(self.key.clone())
            .role("status")
            .label(self.label.clone())
            .a11y_value(spoken)
            .min_w(0.)
            .w_full()
            .max_w(320.)
            .shrink()
            .gap(tok::SPACE.xxs);
        let mut pill = r::row()
            .key(format!("{}-chip", self.key))
            .radius(tok::RADIUS.pill)
            .fill(colour(fill))
            .px(if self.plain { 0. } else { tok::SPACE.s })
            .py(if self.plain { 0. } else { tok::SPACE.xs })
            .gap(tok::SPACE.xs)
            .center_y()
            .self_start()
            .min_w(0.)
            .shrink()
            .max_w(320.)
            .flex_wrap()
            .child(r::text(symbol).color(colour(ink)).a11y_hidden())
            .child(
                r::text(status)
                    .key(format!("{}-label", self.key))
                    .font(text_style(tok::TYPE.badge))
                    .color(colour(ink))
                    .wrap_anywhere()
                    .min_w(0.)
                    .shrink()
                    .a11y_hidden(),
            );
        if self.outlined {
            pill = pill.border(1., colour(ink));
        }
        if let Some(v) = value {
            pill = pill.child(
                r::text(v)
                    .key(format!("{}-value", self.key))
                    .font(text_style(tok::TYPE.callout_strong))
                    .color(colour(ink))
                    .wrap_anywhere()
                    .min_w(0.)
                    .shrink()
                    .a11y_hidden(),
            );
        }
        root = root.child(r::row().w_full().child(pill));
        if let Some((source, observed)) = self.origin {
            root = root.child(
                r::text(format!("Origem: {source} · {observed}"))
                    .key(format!("{}-source", self.key))
                    .font(text_style(tok::TYPE.caption))
                    .color(colour(q.text2))
                    .w_full()
                    .shrink()
                    .min_w(0.)
                    .wrap_anywhere()
                    .a11y_hidden(),
            );
        }
        Node::from_el(root)
    }
}
/// Passive badge shares the same semantic visual primitive.
pub type Badge = StatusPill;
