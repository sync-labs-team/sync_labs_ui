//! Framework-neutral resolution of the bases, two modes and five independent accents, plus the
//! appearance presets (palette based on Primer, MIT) and the app's theme preferences.

use crate::{Accents, Avatar, Pair, Palette, Rgba};

/// The five official highlight choices, independent of the base and appearance mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accent {
    /// Blue highlight.
    Blue,
    /// Indigo highlight.
    Indigo,
    /// Warm ember highlight.
    Ember,
    /// Forest green highlight.
    Forest,
    /// Sync Labs brand highlight.
    SyncLabs,
}

impl Accent {
    /// Every accent in stable enumeration order.
    pub const ALL: [Self; 5] = [
        Self::Blue,
        Self::Indigo,
        Self::Ember,
        Self::Forest,
        Self::SyncLabs,
    ];

    /// Stable key for application-owned state or scene names.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Blue => "blue",
            Self::Indigo => "indigo",
            Self::Ember => "ember",
            Self::Forest => "forest",
            Self::SyncLabs => "sync-labs",
        }
    }

    /// Resolve a stored accent key, returning None for an unknown key.
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.key() == value)
    }

    const fn tokens(self, accents: Accents) -> crate::Accent {
        match self {
            Self::Blue => accents.blue,
            Self::Indigo => accents.indigo,
            Self::Ember => accents.ember,
            Self::Forest => accents.forest,
            Self::SyncLabs => accents.sync_labs,
        }
    }
}

/// Appearance presets, each with a light and a dark form (palette based on Primer, MIT).
///
/// `ProtanDeutan` suits protanopia and deuteranopia, `Tritan` suits tritanopia. `Dimmed` is a
/// softer dark; it has no light form, so in light mode it resolves to `Default` (and
/// `DimmedHighContrast` to `HighContrast`). A preset carries its own accent: the five
/// [`Accent`]s recolour only the library's own bases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    /// Default appearance palette.
    Default,
    /// High-contrast form of the default palette.
    HighContrast,
    /// Palette suited to protanopia and deuteranopia.
    ProtanDeutan,
    /// High-contrast form of the protanopia and deuteranopia palette.
    ProtanDeutanHighContrast,
    /// Palette suited to tritanopia.
    Tritan,
    /// High-contrast form of the tritanopia palette.
    TritanHighContrast,
    /// Softer dark palette, resolving to Default in light mode.
    Dimmed,
    /// High-contrast dimmed dark palette, resolving to HighContrast in light mode.
    DimmedHighContrast,
}

impl Preset {
    /// Every appearance preset in stable enumeration order.
    pub const ALL: [Self; 8] = [
        Self::Default,
        Self::HighContrast,
        Self::ProtanDeutan,
        Self::ProtanDeutanHighContrast,
        Self::Tritan,
        Self::TritanHighContrast,
        Self::Dimmed,
        Self::DimmedHighContrast,
    ];

    /// Stable key for application-owned state.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::HighContrast => "high-contrast",
            Self::ProtanDeutan => "protan-deutan",
            Self::ProtanDeutanHighContrast => "protan-deutan-high-contrast",
            Self::Tritan => "tritan",
            Self::TritanHighContrast => "tritan-high-contrast",
            Self::Dimmed => "dimmed",
            Self::DimmedHighContrast => "dimmed-high-contrast",
        }
    }

    /// Resolve a stored preset key, returning None for an unknown key.
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.key() == value)
    }

    /// The high-contrast form of the same family (itself when already high contrast).
    pub const fn with_increased_contrast(self) -> Self {
        match self {
            Self::Default | Self::HighContrast => Self::HighContrast,
            Self::ProtanDeutan | Self::ProtanDeutanHighContrast => Self::ProtanDeutanHighContrast,
            Self::Tritan | Self::TritanHighContrast => Self::TritanHighContrast,
            Self::Dimmed | Self::DimmedHighContrast => Self::DimmedHighContrast,
        }
    }

    /// Whether the preset is already its family's high-contrast form.
    pub const fn is_high_contrast(self) -> bool {
        self as usize == self.with_increased_contrast() as usize
    }
}

/// The independently selectable bases, not an appearance mode or accent: the library's two
/// own bases, their high-contrast forms and the appearance presets.
///
/// `StandardHighContrast` and `SyncLabsHighContrast` are the library's own designs, not copies of a
/// preset: text reaches 7:1 (AAA) on every surface, controls 4.5:1, and they keep the five accents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorTheme {
    /// The library's standard base.
    Standard,
    /// The library's Sync Labs base.
    SyncLabs,
    /// High-contrast standard base, retaining independent accent selection.
    StandardHighContrast,
    /// High-contrast Sync Labs base, retaining independent accent selection.
    SyncLabsHighContrast,
    /// An appearance preset with its own accent.
    Preset(Preset),
}

impl ColorTheme {
    /// Every base and preset in stable enumeration order.
    pub const ALL: [Self; 12] = [
        Self::Standard,
        Self::SyncLabs,
        Self::StandardHighContrast,
        Self::SyncLabsHighContrast,
        Self::Preset(Preset::Default),
        Self::Preset(Preset::HighContrast),
        Self::Preset(Preset::ProtanDeutan),
        Self::Preset(Preset::ProtanDeutanHighContrast),
        Self::Preset(Preset::Tritan),
        Self::Preset(Preset::TritanHighContrast),
        Self::Preset(Preset::Dimmed),
        Self::Preset(Preset::DimmedHighContrast),
    ];

    /// Stable key for application-owned theme preferences.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::SyncLabs => "sync-labs",
            Self::StandardHighContrast => "standard-high-contrast",
            Self::SyncLabsHighContrast => "sync-labs-high-contrast",
            Self::Preset(Preset::Default) => "preset-default",
            Self::Preset(Preset::HighContrast) => "preset-high-contrast",
            Self::Preset(Preset::ProtanDeutan) => "preset-protan-deutan",
            Self::Preset(Preset::ProtanDeutanHighContrast) => "preset-protan-deutan-high-contrast",
            Self::Preset(Preset::Tritan) => "preset-tritan",
            Self::Preset(Preset::TritanHighContrast) => "preset-tritan-high-contrast",
            Self::Preset(Preset::Dimmed) => "preset-dimmed",
            Self::Preset(Preset::DimmedHighContrast) => "preset-dimmed-high-contrast",
        }
    }

    /// Resolve a stored base key, returning None for an unknown key.
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.key() == value)
    }

    /// The high-contrast form of this base (itself when already high contrast): each own base has
    /// its own, each preset its Primer counterpart.
    pub const fn with_increased_contrast(self) -> Self {
        match self {
            Self::Standard | Self::StandardHighContrast => Self::StandardHighContrast,
            Self::SyncLabs | Self::SyncLabsHighContrast => Self::SyncLabsHighContrast,
            Self::Preset(p) => Self::Preset(p.with_increased_contrast()),
        }
    }
}

/// An application-owned appearance choice; resolving it needs no UI runtime or hidden state.
/// ```
/// use sync_labs_ui_tokens::theme::{Accent, ColorTheme, Theme};
/// let t = Theme::new(false, Accent::Forest).with_color_theme(ColorTheme::SyncLabs);
/// let dark = t.with_dark(true);
/// assert_eq!(dark.accent(), Accent::Forest);
/// assert_eq!(dark.color_theme(), ColorTheme::SyncLabs);
/// assert_ne!(t.tone().page, dark.tone().page);
/// assert_eq!(Theme::ALL.len(), 56);
/// ```
/// A contrast request picks the high-contrast form of the base: the own bases have their own,
/// presets their Primer counterpart.
/// ```
/// use sync_labs_ui_tokens::theme::{Accent, ColorTheme, Preset, Theme};
/// let dimmed = Theme::new(true, Accent::Blue).with_color_theme(ColorTheme::Preset(Preset::Dimmed));
/// let hc = dimmed.with_increased_contrast();
/// assert_eq!(hc.color_theme(), ColorTheme::Preset(Preset::DimmedHighContrast));
/// assert_ne!(dimmed.tone().text, hc.tone().text);
/// let brand = Theme::new(false, Accent::SyncLabs).with_color_theme(ColorTheme::SyncLabs);
/// let brand_hc = brand.with_increased_contrast();
/// assert_eq!(brand_hc.color_theme(), ColorTheme::SyncLabsHighContrast);
/// assert_eq!(brand_hc.accent(), Accent::SyncLabs);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    dark: bool,
    accent: Accent,
    color_theme: ColorTheme,
}

/// Two themes are equal when they resolve to the same colours (the same [`Theme::variant_index`]):
/// presets ignore the accent, so a preset with any accent equals its item in [`Theme::ALL`]
/// ([`Theme::accent`] still returns the stored one, kept for when the app returns to an own base).
impl PartialEq for Theme {
    fn eq(&self, other: &Self) -> bool {
        self.variant_index() == other.variant_index()
    }
}
impl Eq for Theme {}

impl Theme {
    /// Every distinct resolution in stable order: the four own bases by base, mode and accent (40),
    /// then each preset in light and dark with `Accent::Blue` (16), since presets ignore the accent.
    pub const ALL: [Self; 56] = combinations();

    /// Choose an appearance mode and accent on the standard base.
    pub const fn new(dark: bool, accent: Accent) -> Self {
        Self {
            dark,
            accent,
            color_theme: ColorTheme::Standard,
        }
    }
    /// Whether the stored appearance choice is dark.
    pub const fn dark(&self) -> bool {
        self.dark
    }
    /// Stored accent choice, including when the selected preset supplies its own colours.
    pub const fn accent(&self) -> Accent {
        self.accent
    }
    /// Stored base or appearance preset choice.
    pub const fn color_theme(&self) -> ColorTheme {
        self.color_theme
    }
    /// Change the base while preserving appearance mode and stored accent.
    pub const fn with_color_theme(mut self, color_theme: ColorTheme) -> Self {
        self.color_theme = color_theme;
        self
    }
    /// Change the appearance mode while preserving the base and accent.
    pub const fn with_dark(mut self, dark: bool) -> Self {
        self.dark = dark;
        self
    }
    /// Change the stored highlight choice while preserving base and appearance mode.
    pub const fn with_accent(mut self, accent: Accent) -> Self {
        self.accent = accent;
        self
    }
    /// The same mode and accent in the high-contrast form of the base
    /// ([`ColorTheme::with_increased_contrast`]).
    pub const fn with_increased_contrast(mut self) -> Self {
        self.color_theme = self.color_theme.with_increased_contrast();
        self
    }
    /// Index in `ALL`: own bases have light then dark and the five accents repeat; each preset
    /// has light then dark whatever the accent.
    pub const fn variant_index(self) -> usize {
        let own = (self.dark as usize) * 5 + self.accent as usize;
        match self.color_theme {
            ColorTheme::Standard => own,
            ColorTheme::SyncLabs => 10 + own,
            ColorTheme::StandardHighContrast => 20 + own,
            ColorTheme::SyncLabsHighContrast => 30 + own,
            ColorTheme::Preset(p) => 40 + (p as usize) * 2 + self.dark as usize,
        }
    }
    /// Resolved colour data has a stable address and no dependency on Rune.
    pub fn tone(&self) -> &'static Tone {
        &TONES[self.variant_index()]
    }
}

const fn combinations() -> [Theme; 56] {
    let mut all = [Theme::new(false, Accent::Blue); 56];
    let mut i = 0;
    while i < 40 {
        all[i] =
            Theme::new(i % 10 >= 5, Accent::ALL[i % 5]).with_color_theme(ColorTheme::ALL[i / 10]);
        i += 1;
    }
    while i < all.len() {
        let preset = Preset::ALL[(i - 40) / 2];
        all[i] = Theme::new(i % 2 == 1, Accent::Blue).with_color_theme(ColorTheme::Preset(preset));
        i += 1;
    }
    all
}

const fn at<T: Copy>(pair: Pair<T>, dark: bool) -> T {
    if dark { pair.dark } else { pair.light }
}

macro_rules! roles {
    ($($role:ident),+ $(,)?) => {
        /// Every semantic colour role of the selected base/mode, plus accent and avatars.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct Tone {
            $(pub $role: Rgba,)+
            pub accent: Rgba,
            pub accent_text: Rgba,
            pub avatar: [Rgba; 5],
            pub me: Rgba,
        }
        impl Tone {
            const fn resolve(theme: Theme) -> Self {
                let (p, a, avatar): (Palette, crate::Accent, Avatar) = match theme.color_theme {
                    ColorTheme::Standard => (crate::PALETTE, theme.accent.tokens(crate::ACCENTS), crate::AVATAR),
                    ColorTheme::SyncLabs => (crate::SYNC_LABS_PALETTE, theme.accent.tokens(crate::SYNC_LABS_ACCENTS), crate::SYNC_LABS_AVATAR),
                    ColorTheme::StandardHighContrast => (crate::STANDARD_HIGH_CONTRAST_PALETTE, theme.accent.tokens(crate::STANDARD_HIGH_CONTRAST_ACCENTS), crate::STANDARD_HIGH_CONTRAST_AVATAR),
                    ColorTheme::SyncLabsHighContrast => (crate::SYNC_LABS_HIGH_CONTRAST_PALETTE, theme.accent.tokens(crate::SYNC_LABS_HIGH_CONTRAST_ACCENTS), crate::SYNC_LABS_HIGH_CONTRAST_AVATAR),
                    ColorTheme::Preset(preset) => {
                        let d = crate::PRESETS[preset as usize];
                        (d.palette, d.accent, at(d.avatar, theme.dark))
                    }
                };
                Self {
                    $($role: at(p.$role,theme.dark),)+
                    accent: at(a.fill,theme.dark), accent_text: at(a.text,theme.dark),
                    avatar: avatar.colors, me: avatar.me,
                }
            }

            /// Read one named colour without depending on rendering objects.
            pub fn role(&self, name: &str) -> Option<Rgba> {
                match name {
                    $(stringify!($role) => Some(self.$role),)+
                    "accent" => Some(self.accent),
                    "accent_text" => Some(self.accent_text),
                    "me" => Some(self.me),
                    _ => None,
                }
            }
        }
    }
}

roles!(
    page,
    side,
    tile,
    card,
    menu,
    glass,
    sep,
    fill,
    text,
    text2,
    green_text,
    red_text,
    toast_bg,
    toast_fg,
    toast_link,
    live,
    orange,
    red,
    purple,
    gray,
    switch_off,
    on_accent,
    on_status,
    sheet,
    bar,
    fill2,
    selected,
    thumb,
    scrim,
    scrim_dialog
);

static TONES: [Tone; 56] = {
    let mut out = [Tone::resolve(Theme::ALL[0]); 56];
    let mut i = 0;
    while i < out.len() {
        out[i] = Tone::resolve(Theme::ALL[i]);
        i += 1;
    }
    out
};

/// Whether the app shows one fixed theme or follows the system's light/dark appearance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMode {
    Single,
    #[default]
    System,
}

impl ThemeMode {
    pub const ALL: [Self; 2] = [Self::Single, Self::System];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::System => "system",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|m| m.key() == value)
    }
}

/// Which theme preference is showing, for an "active" marker in a preferences screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeSlot {
    Single,
    Light,
    Dark,
}

/// What the system reports: its light/dark appearance and whether it asks for more contrast.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SystemAppearance {
    pub dark: bool,
    pub increased_contrast: bool,
}

/// The app's theme preferences: one fixed theme, or a light and a dark theme that follow the
/// system, plus a switch per mode that turns on high contrast. All of it is application state;
/// resolving it is pure.
///
/// Any theme may sit in any slot, including a dark one in the light slot. The contrast switch
/// that applies is the one for the mode of the theme being shown, and a system request for more
/// contrast turns high contrast on in both modes.
/// ```
/// use sync_labs_ui_tokens::theme::{
///     Accent, Appearance, ColorTheme, Preset, SystemAppearance, Theme, ThemeSlot,
/// };
/// let preset = |p, dark| Theme::new(dark, Accent::Blue).with_color_theme(ColorTheme::Preset(p));
/// let prefs = Appearance {
///     light: preset(Preset::Default, false),
///     dark: preset(Preset::Dimmed, true),
///     contrast_dark: true,
///     ..Appearance::default()
/// };
/// let night = SystemAppearance { dark: true, increased_contrast: false };
/// assert_eq!(prefs.active(night), ThemeSlot::Dark);
/// assert_eq!(prefs.resolve(night), preset(Preset::DimmedHighContrast, true));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Appearance {
    pub mode: ThemeMode,
    /// Shown in [`ThemeMode::Single`].
    pub single: Theme,
    /// Shown in [`ThemeMode::System`] while the system is light.
    pub light: Theme,
    /// Shown in [`ThemeMode::System`] while the system is dark.
    pub dark: Theme,
    /// High contrast whenever a light theme is shown.
    pub contrast_light: bool,
    /// High contrast whenever a dark theme is shown.
    pub contrast_dark: bool,
}

impl Default for Appearance {
    /// Follow the system with the standard base and blue accent, contrast switches off.
    fn default() -> Self {
        Self {
            mode: ThemeMode::System,
            single: Theme::new(false, Accent::Blue),
            light: Theme::new(false, Accent::Blue),
            dark: Theme::new(true, Accent::Blue),
            contrast_light: false,
            contrast_dark: false,
        }
    }
}

impl Appearance {
    /// The preference that is showing for this system appearance.
    pub const fn active(&self, system: SystemAppearance) -> ThemeSlot {
        match (self.mode, system.dark) {
            (ThemeMode::Single, _) => ThemeSlot::Single,
            (ThemeMode::System, false) => ThemeSlot::Light,
            (ThemeMode::System, true) => ThemeSlot::Dark,
        }
    }

    /// The theme to build with for this system appearance.
    pub const fn resolve(&self, system: SystemAppearance) -> Theme {
        let theme = match self.active(system) {
            ThemeSlot::Single => self.single,
            ThemeSlot::Light => self.light,
            ThemeSlot::Dark => self.dark,
        };
        let switch = if theme.dark {
            self.contrast_dark
        } else {
            self.contrast_light
        };
        if switch || system.increased_contrast {
            theme.with_increased_contrast()
        } else {
            theme
        }
    }
}
