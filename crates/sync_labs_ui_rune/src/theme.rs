use rune as r;
use rune_kit as rk;
use std::sync::LazyLock;
use sync_labs_ui_tokens as tok;

pub use tok::theme::{
    Accent, Appearance, ColorTheme, Preset, SystemAppearance, Theme, ThemeMode, ThemeSlot, Tone,
};

fn at<T: Copy>(pair: tok::Pair<T>, dark: bool) -> T {
    if dark { pair.dark } else { pair.light }
}

// Only Rune's rendering kit is lazy. Theme/Tone resolve in the pure tokens crate.
static KITS: LazyLock<Box<[rk::Kit]>> = LazyLock::new(|| {
    Theme::ALL
        .into_iter()
        .map(|theme| make_kit(theme.tone(), theme.dark()))
        .collect()
});

/// Resolve an identity's stable palette index in the active colour theme.
pub fn avatar_color(theme: &Theme, id: &str) -> tok::Rgba {
    theme.tone().avatar[sync_labs_ui_core::avatar::index(id, 5)]
}

// Components use the private kit starting in L6; keep the L5 contract without
// exposing Rune.
#[allow(dead_code)]
pub(crate) fn kit(theme: &Theme) -> &'static rk::Kit {
    &KITS[theme.variant_index()]
}

pub(crate) fn colour(tok::Rgba(r, g, b, a): tok::Rgba) -> r::Color {
    let decode = |v: u8| r::color::srgb_decode(f32::from(v) / 255.);
    r::Color {
        r: decode(r),
        g: decode(g),
        b: decode(b),
        a: f32::from(a) / 255.,
    }
}

pub(crate) fn text_style(token: tok::Text) -> r::TextStyle {
    r::TextStyle::new(token.size, f32::from(token.weight))
        .lh(token.line)
        .tracking(token.tracking)
        .features(if token.tnum { "'tnum' 1" } else { "" })
}

pub(crate) const fn spring(token: tok::SpringSpec) -> r::Spring {
    r::Spring::new(token.duration, token.bounce)
}

pub(crate) fn shadow(tone: &Tone, token: &tok::ShadowLayer) -> r::Shadow {
    let paint = match token.color {
        tok::ShadowColor::Color(c) => colour(c),
        tok::ShadowColor::Token(name) => {
            colour(tone.role(name).expect("validated shadow colour role"))
        }
        tok::ShadowColor::AccentAlpha(a) => colour(tone.accent).alpha(a),
    };
    r::Shadow {
        x: token.x,
        y: token.y,
        blur: token.blur,
        spread: token.spread,
        color: paint,
        inset: false,
    }
}

fn make_kit(t: &Tone, dark: bool) -> rk::Kit {
    let mut k = rk::Kit::neutral(dark);
    let c = colour;
    // Kit semantic roles serve neutral-surface labels/icons. Solid status chips
    // use Tone::on_status (and on_accent for the selected highlight).
    let status = |bg: tok::Rgba, fg: tok::Rgba| rk::StateColors {
        bg: c(bg),
        fg: c(fg),
        border: c(bg),
        icon: c(bg),
    };
    // Map every semantic Kit role to its nearest approved role; do not let
    // the framework's neutral accent or typography override the accepted data.
    k.c = rk::Palette {
        page: c(t.page),
        bg_base: c(t.card),
        bg_deep: c(t.page),
        layer_01: c(t.tile),
        layer_02: c(t.fill),
        layer_03: c(t.fill2),
        layer_04: c(t.thumb),
        bg_inverse: c(t.toast_bg),
        bg_contrast: c(t.toast_bg),
        bg_button_neutral: c(t.fill),
        bg_icon_button_contrast: c(t.accent),
        bg_accent: c(t.accent),
        submit_highlight: c(t.fill2),
        submit_hover: c(t.fill),
        submit_fg: c(t.on_accent),
        submit_icon: c(t.on_accent),
        text_base: c(t.text),
        text_muted: c(t.text2),
        text_faint: c(t.text2),
        text_inverse: c(t.toast_fg),
        text_contrast: c(t.toast_fg),
        text_accent: c(t.accent_text),
        icon_base: c(t.text),
        icon_muted: c(t.text2),
        icon_faint: c(t.text2),
        icon_inverse: c(t.toast_fg),
        icon_contrast: c(t.toast_fg),
        icon_accent: c(t.accent_text),
        border_muted: c(t.sep),
        border_base: c(t.sep),
        border_strong: c(t.sep),
        border_focus: c(t.accent),
        hover: c(t.fill),
        pressed: c(t.fill2),
        contrast_hover: c(t.fill),
        contrast_pressed: c(t.fill2),
        scrim: c(t.scrim),
        depth_top: c(t.thumb),
        depth_bottom: c(t.fill),
        white: r::Color::WHITE,
        black: r::Color::BLACK,
        knob: c(t.thumb),
        knob_on: c(t.thumb),
        success: status(t.live, t.green_text),
        warning: status(t.orange, t.text),
        danger: status(t.red, t.red_text),
        info: status(t.accent, t.accent_text),
        surface_base: c(t.fill),
        surface_weak: c(t.tile),
        surface_hover: c(t.fill2),
        surface_raised: c(t.card),
        surface_raised_base: c(t.card),
        surface_raised_hover: c(t.fill),
        surface_float: c(t.menu),
        surface_disabled: c(t.fill),
        border_weak: c(t.sep),
        border_hover: c(t.sep),
        border_active: c(t.accent),
        border_disabled: c(t.sep),
        text_strong: c(t.text),
        text_weak: c(t.text2),
        text_invert_strong: c(t.toast_fg),
        icon_weaker: c(t.text2),
        std_border: c(t.sep),
        std_icon: c(t.text2),
        std_icon_invert: c(t.on_status),
        std_icon_strong: c(t.text),
        std_text: c(t.text),
    };
    let layers = |s: &[tok::ShadowLayer]| s.iter().map(|x| shadow(t, x)).collect::<Vec<_>>();
    let cards = at(tok::SHADOW.card, dark);
    k.elevation.raised = layers(&cards);
    k.elevation.floating = layers(&tok::SHADOW.menu);
    k.elevation.overlay = layers(&tok::SHADOW.sheet);
    k.elevation.button_neutral = Vec::new();
    k.elevation.button_contrast = vec![shadow(t, &tok::SHADOW.accent_button)];
    k.elevation.elements = layers(&cards);
    k.elevation.switch_off = Vec::new();
    k.elevation.switch_on = Vec::new();
    k.elevation.md = layers(&tok::SHADOW.menu);
    k.elevation.knob = vec![shadow(t, &tok::SHADOW.knob)];
    let ty = tok::TYPE;
    k.ty = rk::Type {
        ui: text_style(ty.ui),
        ui_medium: text_style(ty.ui_strong),
        ui_compact: text_style(ty.ui),
        small: text_style(ty.caption),
        small_medium: text_style(ty.caption_strong),
        body: text_style(ty.body),
        body_medium: text_style(ty.body_emph),
        text_small: text_style(ty.ui),
        text_small_medium: text_style(ty.ui_strong),
        text_xsmall: text_style(ty.callout),
        text_xsmall_medium: text_style(ty.callout_strong),
        mono: text_style(ty.clock),
    };
    k.radius = rk::Radius {
        xs: tok::RADIUS.check,
        sm: tok::RADIUS.control,
        md: tok::RADIUS.field,
        lg: tok::RADIUS.card,
        xl: tok::RADIUS.dialog,
    };
    k.motion = rk::Motion {
        control: spring(tok::SPRING.toggle),
        overlay: spring(tok::SPRING.pop),
        disclosure: spring(tok::SPRING.glide),
        hover: None,
        press: None,
    };
    k.glyph.check = crate::icons::VISTO.rune_icon();
    k.glyph.check_small = crate::icons::VISTO.rune_icon();
    k
}
