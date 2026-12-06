#![forbid(unsafe_code)]

//! Framework-neutral sync_labs_ui design tokens generated from approved source data.

/// RGBA channels: red, green, blue and alpha, all in 0..=255.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgba(pub u8, pub u8, pub u8, pub u8);

/// A value for each appearance mode (light and dark).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pair<T = Rgba> {
    pub light: T,
    pub dark: T,
}

/// Typography in logical points, with weight and tabular numeral preference.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Text {
    pub size: f32,
    pub weight: u16,
    pub line: f32,
    pub tracking: f32,
    pub tnum: bool,
}

/// Spring duration in seconds and dimensionless bounce.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringSpec {
    pub duration: f32,
    pub bounce: f32,
}

/// A shadow colour: fixed RGBA, a named palette role, or alpha of the active accent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShadowColor {
    Color(Rgba),
    Token(&'static str),
    AccentAlpha(f32),
}

/// One shadow layer in logical points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowLayer {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: ShadowColor,
}

/// Fill and text colours for an independently selectable accent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Accent {
    pub fill: Pair,
    pub text: Pair,
}

/// Colour data of one appearance preset: palette, its own accent and per-mode avatars.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PresetTokens {
    pub palette: generated::Palette,
    pub accent: Accent,
    pub avatar: Pair<generated::Avatar>,
}

/// The kind of an approved repeating animation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopKind {
    Slide,
    Opacity,
}

#[rustfmt::skip]
mod generated;
pub use generated::*;
// Palette based on Primer (MIT); regenerate with tools/presets/primer_presets.py.
#[rustfmt::skip]
mod presets;
pub use presets::*;
pub mod theme;

#[cfg(test)]
mod tests;
