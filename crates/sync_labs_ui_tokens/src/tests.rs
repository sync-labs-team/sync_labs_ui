use super::*;

fn at<T: Copy>(pair: Pair<T>, dark: bool) -> T {
    if dark { pair.dark } else { pair.light }
}

fn compose(f: Rgba, b: Rgba) -> Rgba {
    let alpha = f64::from(f.3) / 255.;
    let blend = |x: u8, y: u8| (f64::from(x) * alpha + f64::from(y) * (1. - alpha)).round() as u8;
    Rgba(blend(f.0, b.0), blend(f.1, b.1), blend(f.2, b.2), 255)
}

fn contrast(f: Rgba, mut b: Rgba) -> f64 {
    if b.3 != 255 {
        b = compose(b, Rgba(255, 255, 255, 255));
    }
    let lum = |Rgba(r, g, b, _): Rgba| {
        let linear = |v: u8| {
            let v = f64::from(v) / 255.;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
    };
    let (x, y) = (lum(compose(f, b)), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

fn check(f: Rgba, b: Rgba, min: f64) {
    let ratio = contrast(f, b);
    assert!(ratio >= min, "{f:?} on {b:?}: {ratio:.4} < {min}");
}

const THEMES: [(Palette, Accents, Avatar); 2] = [
    (PALETTE, ACCENTS, AVATAR),
    (SYNC_LABS_PALETTE, SYNC_LABS_ACCENTS, SYNC_LABS_AVATAR),
];

fn highlights(a: Accents) -> [Accent; 5] {
    [a.blue, a.indigo, a.ember, a.forest, a.sync_labs]
}

fn statuses(p: Palette) -> [Pair; 5] {
    [p.live, p.orange, p.red, p.purple, p.gray]
}

#[test]
fn text_pairs_at_least_4_5() {
    let mut count = 0;
    for (p, a, _) in THEMES {
        for dark in [false, true] {
            let mut test = |f, b| {
                check(at(f, dark), at(b, dark), 4.5);
                count += 1;
            };
            for f in [p.text, p.text2] {
                for b in [p.page, p.side, p.tile, p.card, p.menu] {
                    test(f, b);
                }
            }
            for accent in highlights(a) {
                for b in [p.page, p.card, p.side, p.menu] {
                    test(accent.text, b);
                }
            }
            for f in [p.green_text, p.red_text] {
                test(f, p.page);
            }
            for f in [p.toast_fg, p.toast_link] {
                test(f, p.toast_bg);
            }
        }
    }
    assert_eq!(count, 136);
}

#[test]
fn components_at_least_3() {
    let mut count = 0;
    for (p, a, _) in THEMES {
        for dark in [false, true] {
            let mut test = |f, b| {
                check(at(f, dark), at(b, dark), 3.);
                count += 1;
            };
            for b in [p.page, p.side, p.card] {
                for accent in highlights(a) {
                    test(accent.fill, b);
                }
                for s in statuses(p) {
                    test(s, b);
                }
            }
            test(p.switch_off, p.card);
        }
    }
    assert_eq!(count, 124);
}

#[test]
fn on_accent_at_least_4_5() {
    let mut count = 0;
    for (p, a, _) in THEMES {
        for dark in [false, true] {
            for accent in highlights(a) {
                check(at(p.on_accent, dark), at(accent.fill, dark), 4.5);
                count += 1;
            }
        }
    }
    assert_eq!(count, 20);
}

#[test]
fn v2_theme_enumerates_neutral_independent_combinations() {
    use crate::theme::{Accent as Choice, ColorTheme, Theme};
    let mut seen = [false; 20];
    for theme in Theme::ALL {
        let index = theme.variant_index();
        assert!(!seen[index]);
        seen[index] = true;
        assert_eq!(Choice::parse(theme.accent().key()), Some(theme.accent()));
        assert_eq!(
            ColorTheme::parse(theme.color_theme().key()),
            Some(theme.color_theme())
        );
        let tone = theme.tone();
        let (palette, accents, av) =
            THEMES[usize::from(theme.color_theme() == ColorTheme::SyncLabs)];
        let accent = highlights(accents)[theme.accent() as usize];
        macro_rules! roles { ($($role:ident),*) => { $(
            assert_eq!(tone.role(stringify!($role)), Some(at(palette.$role, theme.dark())));
            assert_eq!(tone.$role, at(palette.$role, theme.dark()));
        )* }; }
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
        assert_eq!(tone.role("accent"), Some(at(accent.fill, theme.dark())));
        assert_eq!(
            tone.role("accent_text"),
            Some(at(accent.text, theme.dark()))
        );
        assert_eq!((tone.avatar, tone.me), (av.colors, av.me));
        assert!(std::ptr::eq(tone, theme.tone()));
        assert_eq!(tone.role("missing"), None);
        for next in Choice::ALL {
            let changed = theme.with_accent(next);
            assert_eq!(
                (changed.color_theme(), changed.dark(), changed.tone().page),
                (theme.color_theme(), theme.dark(), tone.page)
            );
            check(changed.tone().accent_text, tone.page, 4.5);
            check(changed.tone().on_accent, changed.tone().accent, 4.5);
            check(changed.tone().accent, tone.page, 3.0);
        }
        assert_eq!(theme.with_dark(!theme.dark()).accent(), theme.accent());
        assert_eq!(
            theme.with_dark(!theme.dark()).color_theme(),
            theme.color_theme()
        );
        for next in ColorTheme::ALL {
            let changed = theme.with_color_theme(next);
            assert_eq!(
                (changed.dark(), changed.accent()),
                (theme.dark(), theme.accent())
            );
        }
    }
    assert!(seen.iter().all(|v| *v));
    assert_eq!(Choice::parse("missing"), None);
    assert_eq!(ColorTheme::parse("missing"), None);
}

#[test]
fn avatar_initial_at_least_4_5() {
    let mut count = 0;
    for (_, _, av) in THEMES {
        for c in av.colors.into_iter().chain([av.me]) {
            check(Rgba(255, 255, 255, 255), c, 4.5);
            count += 1;
        }
    }
    assert_eq!(count, 12);
}

#[test]
fn palette_is_its_own() {
    // Apple system colours in the dated preview column of the 1b; white and black excepted.
    let preview = [
        0x0071e3, 0x1c1c1e, 0x1d1d1f, 0x1f7a4d, 0x1f9d55, 0x232326, 0x2c2c2e, 0x30d158, 0x34c759,
        0x3a3a3c, 0x4da3ff, 0x5e5ce6, 0x636366, 0x6e6e73, 0x8e8e93, 0xa1a1a6, 0xaf52de, 0xbf5af2,
        0xc2410c, 0xf5f5f7, 0xff3b30, 0xff453a, 0xff9500, 0xff9f0a,
    ];
    let check = |Rgba(r, g, b, _): Rgba| {
        let rgb = (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b);
        assert!(!preview.contains(&rgb), "preview colour #{rgb:06X}");
    };
    for (p, a, av) in THEMES {
        let palette = [
            p.page,
            p.side,
            p.tile,
            p.card,
            p.menu,
            p.glass,
            p.sep,
            p.fill,
            p.text,
            p.text2,
            p.green_text,
            p.red_text,
            p.toast_bg,
            p.toast_fg,
            p.toast_link,
            p.live,
            p.orange,
            p.red,
            p.purple,
            p.gray,
            p.switch_off,
            p.on_accent,
            p.on_status,
            p.sheet,
            p.bar,
            p.fill2,
            p.selected,
            p.thumb,
            p.scrim,
            p.scrim_dialog,
        ];
        for pair in palette
            .into_iter()
            .chain(highlights(a).into_iter().flat_map(|ac| [ac.fill, ac.text]))
        {
            check(pair.light);
            check(pair.dark);
        }
        for c in av.colors.into_iter().chain([av.me]) {
            check(c);
        }
    }
}

#[test]
fn desktop_scale_is_kayos() {
    let actual = [
        TYPE.body.size,
        TYPE.callout.size,
        TYPE.ui.size,
        TYPE.section.size,
        TYPE.large_title.size,
        TYPE.number.size,
        TYPE.sheet_title.size,
    ];
    assert_eq!(actual, [14., 12., 13., 17., 26., 32., 20.]);
    let sizes = [
        TYPE.large_title.size,
        TYPE.number.size,
        TYPE.sheet_title.size,
        TYPE.dialog_title.size,
        TYPE.clock_l.size,
        TYPE.section.size,
        TYPE.palette_input.size,
        TYPE.project.size,
        TYPE.headline.size,
        TYPE.body.size,
        TYPE.body_emph.size,
        TYPE.body_strong.size,
        TYPE.ui.size,
        TYPE.ui_strong.size,
        TYPE.callout.size,
        TYPE.callout_strong.size,
        TYPE.clock.size,
        TYPE.caption.size,
        TYPE.caption_strong.size,
        TYPE.badge.size,
    ];
    assert!(sizes.into_iter().all(|size| size <= 32.));
    assert_eq!(SIZE.sheet, 460.);
    assert_eq!((MARGIN.factor, MARGIN.min, MARGIN.max), (0.03, 16., 32.));
    assert_eq!((RADIUS.tile, RADIUS.sheet), (14., 16.));
}

#[test]
fn springs_are_the_table() {
    // V2: calm, without bounce. Deliberate independent literal check.
    let actual = [
        SPRING.press,
        SPRING.pop,
        SPRING.toggle,
        SPRING.slide,
        SPRING.glide,
        SPRING.sheet,
        SPRING.banner,
        SPRING.fill,
    ];
    let literal = [
        (0.18, 0.),
        (0.24, 0.),
        (0.288, 0.),
        (0.36, 0.),
        (0.36, 0.),
        (0.432, 0.),
        (0.384, 0.),
        (0.48, 0.),
    ]
    .map(|(duration, bounce)| SpringSpec { duration, bounce });
    assert_eq!(actual, literal);
}

#[test]
fn status_label_at_least_4_5() {
    let mut count = 0;
    for (p, _, _) in THEMES {
        for dark in [false, true] {
            for s in statuses(p) {
                check(at(p.on_status, dark), at(s, dark), 4.5);
                count += 1;
            }
        }
    }
    assert_eq!(count, 20);
    assert!(contrast(Rgba(255, 255, 255, 255), Rgba(61, 203, 108, 255)) < 4.5);
}

#[test]
fn glyph_on_colour_at_least_3() {
    let mut count = 0;
    for (p, a, _) in THEMES {
        for dark in [false, true] {
            for s in [p.live, p.gray] {
                check(at(p.on_status, dark), at(s, dark), 3.);
                count += 1;
            }
            for ac in highlights(a) {
                check(at(p.on_accent, dark), at(ac.fill, dark), 3.);
                count += 1;
            }
        }
    }
    assert_eq!(count, 28);
    assert!(contrast(Rgba(255, 255, 255, 255), Rgba(61, 203, 108, 255)) < 3.);
}
