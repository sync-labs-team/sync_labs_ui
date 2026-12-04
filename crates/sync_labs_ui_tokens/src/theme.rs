//! Framework-neutral resolution of the two bases, two modes and five independent accents.

use crate::{Accents, Avatar, Pair, Palette, Rgba};

/// The five official highlight choices, independent of the base and appearance mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accent {
    Blue,
    Indigo,
    Ember,
    Forest,
    SyncLabs,
}

impl Accent {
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

/// The two independently selectable bases, not an appearance mode or accent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorTheme {
    Standard,
    SyncLabs,
}

impl ColorTheme {
    pub const ALL: [Self; 2] = [Self::Standard, Self::SyncLabs];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::SyncLabs => "sync-labs",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.key() == value)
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
/// assert_eq!(Theme::ALL.len(), 20);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    dark: bool,
    accent: Accent,
    color_theme: ColorTheme,
}

impl Theme {
    /// All combinations in stable order: base, mode, accent.
    pub const ALL: [Self; 20] = combinations();

    pub const fn new(dark: bool, accent: Accent) -> Self {
        Self {
            dark,
            accent,
            color_theme: ColorTheme::Standard,
        }
    }
    pub const fn dark(&self) -> bool {
        self.dark
    }
    pub const fn accent(&self) -> Accent {
        self.accent
    }
    pub const fn color_theme(&self) -> ColorTheme {
        self.color_theme
    }
    pub const fn with_color_theme(mut self, color_theme: ColorTheme) -> Self {
        self.color_theme = color_theme;
        self
    }
    pub const fn with_dark(mut self, dark: bool) -> Self {
        self.dark = dark;
        self
    }
    pub const fn with_accent(mut self, accent: Accent) -> Self {
        self.accent = accent;
        self
    }
    /// Index in `ALL`, where each base has light then dark and the five accents repeat.
    pub const fn variant_index(self) -> usize {
        (self.color_theme as usize) * 10 + (self.dark as usize) * 5 + self.accent as usize
    }
    /// Resolved colour data has a stable address and no dependency on Rune.
    pub fn tone(&self) -> &'static Tone {
        &TONES[self.variant_index()]
    }
}

const fn combinations() -> [Theme; 20] {
    let mut all = [Theme::new(false, Accent::Blue); 20];
    let mut i = 0;
    while i < all.len() {
        all[i] =
            Theme::new(i % 10 >= 5, Accent::ALL[i % 5]).with_color_theme(ColorTheme::ALL[i / 10]);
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
                let (p, accents, avatar): (Palette, Accents, Avatar) = match theme.color_theme {
                    ColorTheme::Standard => (crate::PALETTE, crate::ACCENTS, crate::AVATAR),
                    ColorTheme::SyncLabs => (crate::SYNC_LABS_PALETTE, crate::SYNC_LABS_ACCENTS, crate::SYNC_LABS_AVATAR),
                };
                let a = theme.accent.tokens(accents);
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

static TONES: [Tone; 20] = {
    let mut out = [Tone::resolve(Theme::ALL[0]); 20];
    let mut i = 0;
    while i < out.len() {
        out[i] = Tone::resolve(Theme::ALL[i]);
        i += 1;
    }
    out
};
