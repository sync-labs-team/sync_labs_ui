//! Icons: the ten R0 glyphs (Grosso e amigavel) and the generated catalogue [`Ic`].
//!
//! Draw a catalogue icon at a token size and colour it by role and state; the SVG body only uses
//! `currentColor`, so any theme, including an app preset that fills [`Tone`], owns the ink.
//! ```
//! use sync_labs_ui_rune::icons::{Ic, IconRole, IconSize, IconState, by_name, role_for};
//! use sync_labs_ui_rune::{Accent, Node, Theme};
//! let t = Theme::new(true, Accent::Blue);
//! let tool = Node::icon(Ic::FibRetracement, IconSize::Md)
//!     .color(role_for(IconState::Active, IconRole::Text2).color(t.tone()))
//!     .decorative(); // the control around it carries the name
//! let _ = tool;
//! assert_eq!(by_name("candles"), Some(Ic::Candles));
//! assert_eq!(Ic::Candles.label(), "Candles");
//! assert_eq!(IconSize::Md.px(), 16.0);
//! ```
use crate::Tone;
use rune as r;
use sync_labs_ui_tokens as tok;

pub use crate::icon_catalog::{Ic, IconCategory, by_name};

/// A neutral SVG icon. The Rune representation is kept private.
pub struct Icon {
    icon: r::Icon,
    label: &'static str,
}

impl Icon {
    /// An icon whose `body` is drawn in a `view` x `view` box; its label defaults to `name`.
    pub const fn new(name: &'static str, view: f32, body: &'static str) -> Self {
        Self {
            icon: r::Icon { name, view, body },
            label: name,
        }
    }
    /// The same icon with a default accessible label (English; apps localize it).
    pub const fn with_label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
    pub const fn name(&self) -> &'static str {
        self.icon.name
    }
    /// Default accessible label. A decorative icon stays hidden (`Node::decorative`); an icon
    /// alone in a control gives the control this label (or a localized one) as its name.
    pub const fn label(&self) -> &'static str {
        self.label
    }
    pub const fn view(&self) -> f32 {
        self.icon.view
    }
    pub const fn body(&self) -> &'static str {
        self.icon.body
    }
    pub(crate) const fn rune_icon(&self) -> &r::Icon {
        &self.icon
    }
}

/// Icon size by design token (`tok::ICON`), in logical points.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IconSize {
    /// 12: dense badges.
    Xs,
    /// 14: inline status (progress bar).
    Sm,
    /// 16: rows, menus, fields, tool rails.
    Md,
    /// 20: navigation and round buttons.
    Lg,
    /// 24: the drawing grid, hero tools.
    Xl,
}

impl IconSize {
    /// Every size, smallest first.
    pub const ALL: [IconSize; 5] = [Self::Xs, Self::Sm, Self::Md, Self::Lg, Self::Xl];
    /// The token value in logical points.
    pub const fn px(self) -> f32 {
        match self {
            Self::Xs => tok::ICON.xs,
            Self::Sm => tok::ICON.sm,
            Self::Md => tok::ICON.md,
            Self::Lg => tok::ICON.lg,
            Self::Xl => tok::ICON.xl,
        }
    }
}

/// Opacity applied to the disabled icon ink, the same as a disabled `Button` layer.
pub const DISABLED_OPACITY: f32 = 0.55;

/// The theme role an icon is inked with. Resolved from [`Tone`], never a fixed colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IconRole {
    /// `Tone::text`.
    Text,
    /// `Tone::text2`, the default for tools and row icons.
    Text2,
    /// `Tone::gray`.
    Muted,
    /// `Tone::accent_text`: selected or active.
    Accent,
    /// `Tone::green_text`: buy, gain.
    Positive,
    /// `Tone::red_text`: sell, loss.
    Negative,
    /// `Tone::orange`: attention.
    Warning,
    /// `Tone::gray` at [`DISABLED_OPACITY`]; exempt from contrast, as disabled controls are. It
    /// starts from the weakest ink (Muted), so it reads dimmer than every other role in every theme.
    Disabled,
}

impl IconRole {
    /// Every role.
    pub const ALL: [IconRole; 8] = [
        Self::Text,
        Self::Text2,
        Self::Muted,
        Self::Accent,
        Self::Positive,
        Self::Negative,
        Self::Warning,
        Self::Disabled,
    ];
    /// The ink for this role in `tone`.
    pub fn color(self, tone: &Tone) -> tok::Rgba {
        match self {
            Self::Text => tone.text,
            Self::Text2 => tone.text2,
            Self::Muted => tone.gray,
            Self::Accent => tone.accent_text,
            Self::Positive => tone.green_text,
            Self::Negative => tone.red_text,
            Self::Warning => tone.orange,
            Self::Disabled => {
                let tok::Rgba(r, g, b, a) = tone.gray;
                tok::Rgba(r, g, b, (f32::from(a) * DISABLED_OPACITY).round() as u8)
            }
        }
    }
}

/// The interaction state of the control that holds an icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IconState {
    Rest,
    Hover,
    Active,
    Disabled,
}

impl IconState {
    /// Every state.
    pub const ALL: [IconState; 4] = [Self::Rest, Self::Hover, Self::Active, Self::Disabled];
}

/// The role to ink an icon with in `state`, starting from its resting role `base`.
/// Hover lifts secondary ink to `Text`, Active selects `Accent`, Disabled wins over everything.
/// ```
/// use sync_labs_ui_rune::icons::{IconRole, IconState, role_for};
/// assert_eq!(role_for(IconState::Hover, IconRole::Text2), IconRole::Text);
/// assert_eq!(role_for(IconState::Active, IconRole::Negative), IconRole::Accent);
/// assert_eq!(role_for(IconState::Rest, IconRole::Disabled), IconRole::Disabled);
/// ```
pub const fn role_for(state: IconState, base: IconRole) -> IconRole {
    match (state, base) {
        (IconState::Disabled, _) | (_, IconRole::Disabled) => IconRole::Disabled,
        (IconState::Active, _) => IconRole::Accent,
        (IconState::Hover, IconRole::Text2 | IconRole::Muted) => IconRole::Text,
        (_, base) => base,
    }
}

/// Approved R0 icon: hoje.
pub static HOJE: Icon = Icon::new(
    "hoje",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4.5"/><path d="M12 2.5V4M12 20v1.5M2.5 12H4M20 12h1.5M5.3 5.3l1 1M17.7 17.7l1 1M5.3 18.7l1-1M17.7 6.3l1-1"/></g>"#,
);

/// Approved R0 icon: tarefas.
pub static TAREFAS: Icon = Icon::new(
    "tarefas",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3.5" y="3.5" width="17" height="17" rx="7"/><path d="m8.5 12.5 2.5 2.5 4.5-5.5"/></g>"#,
);

/// Approved R0 icon: projetos.
pub static PROJETOS: Icon = Icon::new(
    "projetos",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3.5 8.5a3 3 0 0 1 3-3H9l2 2h6.5a3 3 0 0 1 3 3v6a3 3 0 0 1-3 3h-11a3 3 0 0 1-3-3z"/></g>"#,
);

/// Approved R0 icon: agentes.
pub static AGENTES: Icon = Icon::new(
    "agentes",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="8" r="4"/><path d="M4.5 20.5c1-3.6 4-5.5 7.5-5.5s6.5 1.9 7.5 5.5"/></g>"#,
);

/// Approved R0 icon: rotinas.
pub static ROTINAS: Icon = Icon::new(
    "rotinas",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M19.5 12A7.5 7.5 0 1 1 17 6.4"/><path d="M19.5 3.5v4h-4"/></g>"#,
);

/// Approved R0 icon: buscar.
pub static BUSCAR: Icon = Icon::new(
    "buscar",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="6.5"/><path d="m16 16 4 4"/></g>"#,
);

/// Approved R0 icon: ajustes.
pub static AJUSTES: Icon = Icon::new(
    "ajustes",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 7h9M17 7h3M4 17h3M11 17h9"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="17" r="2"/></g>"#,
);

/// Approved R0 icon: barra_lateral.
pub static BARRA_LATERAL: Icon = Icon::new(
    "barra_lateral",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3.5" y="4.5" width="17" height="15" rx="5"/><path d="M9.5 5v14"/></g>"#,
);

/// Approved R0 icon: mais.
pub static MAIS: Icon = Icon::new(
    "mais",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 6v12M6 12h12"/></g>"#,
);

/// Approved R0 icon: visto.
pub static VISTO: Icon = Icon::new(
    "visto",
    24.0,
    r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m6 12.5 4 4 8-9"/></g>"#,
);
