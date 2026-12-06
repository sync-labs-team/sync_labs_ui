//! RGB of every colour in the design tokens, for the `off-token-color` rule.

use std::collections::BTreeSet;
use std::sync::OnceLock;
use sync_labs_ui_tokens::{
    ACCENTS, AVATAR, PALETTE, PRESETS, Pair, Palette, Rgba, SHADOW, STANDARD_HIGH_CONTRAST_ACCENTS,
    STANDARD_HIGH_CONTRAST_AVATAR, STANDARD_HIGH_CONTRAST_PALETTE, SYNC_LABS_ACCENTS,
    SYNC_LABS_AVATAR, SYNC_LABS_HIGH_CONTRAST_ACCENTS, SYNC_LABS_HIGH_CONTRAST_AVATAR,
    SYNC_LABS_HIGH_CONTRAST_PALETTE, SYNC_LABS_PALETTE, ShadowColor,
};

fn palette_pairs(p: &Palette) -> [Pair; 30] {
    [
        p.bar,
        p.card,
        p.fill,
        p.fill2,
        p.glass,
        p.gray,
        p.green_text,
        p.live,
        p.menu,
        p.on_accent,
        p.on_status,
        p.orange,
        p.page,
        p.purple,
        p.red,
        p.red_text,
        p.scrim,
        p.scrim_dialog,
        p.selected,
        p.sep,
        p.sheet,
        p.side,
        p.switch_off,
        p.text,
        p.text2,
        p.thumb,
        p.tile,
        p.toast_bg,
        p.toast_fg,
        p.toast_link,
    ]
}

/// RGB (alpha dropped) of every colour of the appearance presets (palette, accent, avatar). Only the
/// `v2-theme*` scenes may show them; see `rules::color`.
pub fn preset_colors() -> &'static BTreeSet<[u8; 3]> {
    static SET: OnceLock<BTreeSet<[u8; 3]>> = OnceLock::new();
    SET.get_or_init(|| {
        let mut all: Vec<Rgba> = Vec::new();
        for preset in PRESETS {
            let mut pairs = palette_pairs(&preset.palette).to_vec();
            pairs.extend([preset.accent.fill, preset.accent.text]);
            for p in pairs {
                all.extend([p.light, p.dark]);
            }
            for avatar in [preset.avatar.light, preset.avatar.dark] {
                all.extend(avatar.colors);
                all.push(avatar.me);
            }
        }
        all.into_iter().map(|c| [c.0, c.1, c.2]).collect()
    })
}

/// RGB (alpha dropped) of every colour of the own tokens: the own palettes and their high-contrast
/// forms, accents, avatars and shadows. Any scene may show these.
pub fn token_colors() -> &'static BTreeSet<[u8; 3]> {
    static SET: OnceLock<BTreeSet<[u8; 3]>> = OnceLock::new();
    SET.get_or_init(|| {
        let mut all: Vec<Rgba> = Vec::new();
        let mut pairs: Vec<Pair> = Vec::new();
        for palette in [
            PALETTE,
            SYNC_LABS_PALETTE,
            STANDARD_HIGH_CONTRAST_PALETTE,
            SYNC_LABS_HIGH_CONTRAST_PALETTE,
        ] {
            pairs.extend(palette_pairs(&palette));
        }
        for accents in [
            ACCENTS,
            SYNC_LABS_ACCENTS,
            STANDARD_HIGH_CONTRAST_ACCENTS,
            SYNC_LABS_HIGH_CONTRAST_ACCENTS,
        ] {
            for a in [
                accents.blue,
                accents.ember,
                accents.forest,
                accents.indigo,
                accents.sync_labs,
            ] {
                pairs.extend([a.fill, a.text]);
            }
        }
        for p in pairs {
            all.extend([p.light, p.dark]);
        }
        for avatar in [
            AVATAR,
            SYNC_LABS_AVATAR,
            STANDARD_HIGH_CONTRAST_AVATAR,
            SYNC_LABS_HIGH_CONTRAST_AVATAR,
        ] {
            all.extend(avatar.colors);
            all.push(avatar.me);
        }
        let s = SHADOW;
        let mut layers = vec![
            s.accent_button,
            s.knob,
            s.lift,
            s.status_thumb,
            s.thumb,
            s.toast,
        ];
        for group in [
            s.banner,
            s.dialog,
            s.menu,
            s.sheet,
            s.card.light,
            s.card.dark,
        ] {
            layers.extend(group);
        }
        for layer in layers {
            if let ShadowColor::Color(c) = layer.color {
                all.push(c);
            }
        }
        all.into_iter().map(|c| [c.0, c.1, c.2]).collect()
    })
}
