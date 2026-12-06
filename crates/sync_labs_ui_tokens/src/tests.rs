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

/// Every base the library resolves: the two own bases with their five accents, then the presets,
/// each with its own accent and per-mode avatars.
fn sets() -> Vec<(Palette, Vec<Accent>, Pair<Avatar>)> {
    let same = |av: Avatar| Pair {
        light: av,
        dark: av,
    };
    let mut out = vec![
        (PALETTE, highlights(ACCENTS).to_vec(), same(AVATAR)),
        (
            SYNC_LABS_PALETTE,
            highlights(SYNC_LABS_ACCENTS).to_vec(),
            same(SYNC_LABS_AVATAR),
        ),
    ];
    out.extend(
        PRESETS
            .iter()
            .map(|p| (p.palette, vec![p.accent], p.avatar)),
    );
    out
}

/// Pairs of the source presets below the library's criterion: (preset, dark, fg, bg, minimum x10).
/// The criterion is not relaxed and the values are not altered: this exact ledger keeps every
/// failure visible, so a new failure and a fixed one both break the test.
const PRESETS_BELOW: &[(&str, bool, u32, u32, u8)] = &[
    ("high-contrast", true, 0x194fb1, 0x010409, 30), // accent_fill on page 2.73
    ("high-contrast", true, 0x006222, 0x010409, 30), // live on page 2.71
    ("high-contrast", true, 0x7b4900, 0x010409, 30), // orange on page 2.73
    ("high-contrast", true, 0xad0116, 0x010409, 30), // red on page 2.73
    ("high-contrast", true, 0x6921d7, 0x010409, 30), // purple on page 2.74
    ("high-contrast", true, 0x3d444d, 0x010409, 30), // gray on page 2.09
    ("protan-deutan-high-contrast", true, 0x194fb1, 0x010409, 30), // accent_fill on page 2.73
    ("protan-deutan-high-contrast", true, 0x7b4900, 0x010409, 30), // orange on page 2.73
    ("protan-deutan-high-contrast", true, 0x8f3c00, 0x010409, 30), // red on page 2.75
    ("protan-deutan-high-contrast", true, 0x6921d7, 0x010409, 30), // purple on page 2.74
    ("protan-deutan-high-contrast", true, 0x3d444d, 0x010409, 30), // gray on page 2.09
    ("tritan-high-contrast", true, 0x194fb1, 0x010409, 30), // accent_fill on page 2.73
    ("tritan-high-contrast", true, 0x7b4900, 0x010409, 30), // orange on page 2.73
    ("tritan-high-contrast", true, 0xad0116, 0x010409, 30), // red on page 2.73
    ("tritan-high-contrast", true, 0x6921d7, 0x010409, 30), // purple on page 2.74
    ("tritan-high-contrast", true, 0x3d444d, 0x010409, 30), // gray on page 2.09
    ("dimmed", true, 0x9198a1, 0x2a313c, 45),        // text2 on menu 4.50
    ("dimmed", true, 0x478be6, 0x212830, 45),        // accent_text on page 4.33
    ("dimmed", true, 0x478be6, 0x2a313c, 45),        // accent_text on menu 3.81
    ("dimmed", true, 0xe5534b, 0x212830, 45),        // red_text on page 4.02
    ("dimmed", true, 0x316dca, 0x212830, 30),        // accent_fill on page 2.96
    ("dimmed", true, 0x347d39, 0x212830, 30),        // live on page 2.93
    ("dimmed", true, 0x966600, 0x212830, 30),        // orange on page 2.98
    ("dimmed", true, 0xc93c37, 0x212830, 30),        // red on page 2.97
    ("dimmed", true, 0x8256d0, 0x212830, 30),        // purple on page 2.97
    ("dimmed", true, 0x656c76, 0x212830, 30),        // gray on page 2.81
    ("dimmed-high-contrast", true, 0x1b4b91, 0x212830, 30), // accent_fill on page 1.74
    ("dimmed-high-contrast", true, 0x245829, 0x212830, 30), // live on page 1.77
    ("dimmed-high-contrast", true, 0x6c4400, 0x212830, 30), // orange on page 1.75
    ("dimmed-high-contrast", true, 0x922323, 0x212830, 30), // red on page 1.76
    ("dimmed-high-contrast", true, 0x5936a2, 0x212830, 30), // purple on page 1.75
    ("dimmed-high-contrast", true, 0x3d444d, 0x212830, 30), // gray on page 1.51
];

type Below = std::collections::BTreeSet<(&'static str, bool, u32, u32, u8)>;

/// The own bases (sets 0 and 1) must pass; a preset's failure is recorded for the ledger.
fn gate(below: &mut Below, set: usize, dark: bool, f: Rgba, b: Rgba, min: f64) {
    if set < 2 {
        return check(f, b, min);
    }
    if contrast(f, b) < min {
        let rgb =
            |Rgba(r, g, b, _): Rgba| (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b);
        let key = crate::theme::Preset::ALL[set - 2].key();
        below.insert((key, dark, rgb(f), rgb(b), (min * 10.) as u8));
    }
}

fn assert_ledger(below: Below, min: f64) {
    let want: Below = PRESETS_BELOW
        .iter()
        .copied()
        .filter(|e| e.4 == (min * 10.) as u8)
        .collect();
    assert_eq!(
        below, want,
        "preset pairs below {min}:1 differ from the ledger"
    );
}

fn highlights(a: Accents) -> [Accent; 5] {
    [a.blue, a.indigo, a.ember, a.forest, a.sync_labs]
}

fn statuses(p: Palette) -> [Pair; 5] {
    [p.live, p.orange, p.red, p.purple, p.gray]
}

#[test]
fn text_pairs_at_least_4_5() {
    let (mut count, mut below) = (0, Below::new());
    for (i, (p, a, _)) in sets().into_iter().enumerate() {
        for dark in [false, true] {
            let mut test = |f, b| {
                gate(&mut below, i, dark, at(f, dark), at(b, dark), 4.5);
                count += 1;
            };
            for f in [p.text, p.text2] {
                for b in [p.page, p.side, p.tile, p.card, p.menu] {
                    test(f, b);
                }
            }
            for accent in a.iter().copied() {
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
    assert_eq!(count, 136 + 16 * 18);
    assert_ledger(below, 4.5);
}

#[test]
fn components_at_least_3() {
    let (mut count, mut below) = (0, Below::new());
    for (i, (p, a, _)) in sets().into_iter().enumerate() {
        for dark in [false, true] {
            let mut test = |f, b| {
                gate(&mut below, i, dark, at(f, dark), at(b, dark), 3.);
                count += 1;
            };
            for b in [p.page, p.side, p.card] {
                for accent in a.iter().copied() {
                    test(accent.fill, b);
                }
                for s in statuses(p) {
                    test(s, b);
                }
            }
            test(p.switch_off, p.card);
        }
    }
    assert_eq!(count, 124 + 16 * 19);
    assert_ledger(below, 3.);
}

#[test]
fn on_accent_at_least_4_5() {
    let mut count = 0;
    for (p, a, _) in sets() {
        for dark in [false, true] {
            for accent in a.iter().copied() {
                check(at(p.on_accent, dark), at(accent.fill, dark), 4.5);
                count += 1;
            }
        }
    }
    assert_eq!(count, 20 + 16);
}

#[test]
fn v2_theme_enumerates_neutral_independent_combinations() {
    use crate::theme::{Accent as Choice, ColorTheme, Theme};
    assert_eq!(Theme::ALL.len(), 20 + 16);
    let mut seen = vec![false; Theme::ALL.len()];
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
        let (palette, accent, av) = match theme.color_theme() {
            ColorTheme::Standard => (
                PALETTE,
                highlights(ACCENTS)[theme.accent() as usize],
                AVATAR,
            ),
            ColorTheme::SyncLabs => (
                SYNC_LABS_PALETTE,
                highlights(SYNC_LABS_ACCENTS)[theme.accent() as usize],
                SYNC_LABS_AVATAR,
            ),
            ColorTheme::Preset(p) => {
                let d = PRESETS[p as usize];
                (d.palette, d.accent, at(d.avatar, theme.dark()))
            }
        };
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
            check(changed.tone().on_accent, changed.tone().accent, 4.5);
            if !matches!(theme.color_theme(), ColorTheme::Preset(_)) {
                // Presets: measured in the criteria tests above, against the exact ledger.
                check(changed.tone().accent_text, tone.page, 4.5);
                check(changed.tone().accent, tone.page, 3.0);
            }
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
    for (_, _, av) in sets() {
        for av in [av.light, av.dark] {
            for c in av.colors.into_iter().chain([av.me]) {
                check(Rgba(255, 255, 255, 255), c, 4.5);
                count += 1;
            }
        }
    }
    assert_eq!(count, 24 + 16 * 6);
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
    for (p, a, av) in sets() {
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
            .chain(a.iter().flat_map(|ac| [ac.fill, ac.text]))
        {
            check(pair.light);
            check(pair.dark);
        }
        for av in [av.light, av.dark] {
            for c in av.colors.into_iter().chain([av.me]) {
                check(c);
            }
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
    for (p, _, _) in sets() {
        for dark in [false, true] {
            for s in statuses(p) {
                check(at(p.on_status, dark), at(s, dark), 4.5);
                count += 1;
            }
        }
    }
    assert_eq!(count, 20 + 16 * 5);
    assert!(contrast(Rgba(255, 255, 255, 255), Rgba(61, 203, 108, 255)) < 4.5);
}

#[test]
fn glyph_on_colour_at_least_3() {
    let mut count = 0;
    for (p, a, _) in sets() {
        for dark in [false, true] {
            for s in [p.live, p.gray] {
                check(at(p.on_status, dark), at(s, dark), 3.);
                count += 1;
            }
            for ac in a.iter().copied() {
                check(at(p.on_accent, dark), at(ac.fill, dark), 3.);
                count += 1;
            }
        }
    }
    assert_eq!(count, 28 + 16 * 3);
    assert!(contrast(Rgba(255, 255, 255, 255), Rgba(61, 203, 108, 255)) < 3.);
}

#[test]
fn presets_follow_the_source_mapping() {
    use crate::theme::{Accent as Choice, ColorTheme, Preset, Theme};
    assert_eq!(PRESET_SOURCE_VERSION, "11.10.0");
    let tone = |p, dark| {
        *Theme::new(dark, Choice::Blue)
            .with_color_theme(ColorTheme::Preset(p))
            .tone()
    };
    let hex = |v: u32| Rgba((v >> 16) as u8, (v >> 8) as u8, v as u8, 255);
    // Hand-copied from dist/docs/functional/themes/*.json of @primer/primitives 11.10.0.
    assert_eq!(tone(Preset::Default, true).page, hex(0x0d1117));
    assert_eq!(tone(Preset::Default, false).text, hex(0x1f2328));
    assert_eq!(tone(Preset::Default, false).sep, hex(0xd1d9e0));
    assert_eq!(tone(Preset::Dimmed, true).page, hex(0x212830));
    assert_eq!(tone(Preset::Dimmed, false), tone(Preset::Default, false));
    assert_eq!(
        tone(Preset::DimmedHighContrast, false),
        tone(Preset::HighContrast, false)
    );
    assert_eq!(tone(Preset::HighContrast, true).text, hex(0xffffff));
    assert_eq!(tone(Preset::HighContrast, false).text2, hex(0x454c54));
    assert_eq!(tone(Preset::ProtanDeutan, false).green_text, hex(0x0969da));
    assert_eq!(tone(Preset::ProtanDeutan, true).red_text, hex(0xf0883e));
    assert_eq!(tone(Preset::Tritan, true).green_text, hex(0x58a6ff));
    assert_eq!(
        tone(Preset::TritanHighContrast, false).red_text,
        hex(0x86061d)
    );
    assert_eq!(
        tone(Preset::DimmedHighContrast, true).accent_text,
        hex(0x96d0ff)
    );
    assert_eq!(
        tone(Preset::ProtanDeutanHighContrast, true).accent,
        hex(0x194fb1)
    );
    // The inverse toast links with the other mode's high-contrast accent text (derived).
    assert_eq!(tone(Preset::Default, false).toast_link, hex(0x74b9ff));
    assert_eq!(tone(Preset::Dimmed, true).toast_link, hex(0x023b95));
    // A preset owns its accent: the five library accents do not recolour it.
    for p in Preset::ALL {
        for dark in [false, true] {
            for a in Choice::ALL {
                let t = Theme::new(dark, a).with_color_theme(ColorTheme::Preset(p));
                assert!(std::ptr::eq(t.tone(), t.with_accent(Choice::Blue).tone()));
            }
        }
    }
}

#[test]
fn increased_contrast_picks_the_high_contrast_counterpart() {
    use crate::theme::{Accent as Choice, ColorTheme, Preset, Theme};
    let pairs = [
        (Preset::Default, Preset::HighContrast),
        (Preset::HighContrast, Preset::HighContrast),
        (Preset::ProtanDeutan, Preset::ProtanDeutanHighContrast),
        (
            Preset::ProtanDeutanHighContrast,
            Preset::ProtanDeutanHighContrast,
        ),
        (Preset::Tritan, Preset::TritanHighContrast),
        (Preset::TritanHighContrast, Preset::TritanHighContrast),
        (Preset::Dimmed, Preset::DimmedHighContrast),
        (Preset::DimmedHighContrast, Preset::DimmedHighContrast),
    ];
    assert_eq!(pairs.len(), Preset::ALL.len());
    for (from, to) in pairs {
        assert_eq!(from.with_increased_contrast(), to);
        assert!(to.is_high_contrast());
        assert_eq!(from.is_high_contrast(), from == to);
        assert_eq!(Preset::parse(from.key()), Some(from));
        for dark in [false, true] {
            let t = Theme::new(dark, Choice::Ember).with_color_theme(ColorTheme::Preset(from));
            let hc = t.with_increased_contrast();
            assert_eq!(hc.color_theme(), ColorTheme::Preset(to));
            assert_eq!((hc.dark(), hc.accent()), (dark, Choice::Ember));
        }
    }
    // The own bases have no high-contrast data: a contrast request uses the high-contrast preset.
    for base in [ColorTheme::Standard, ColorTheme::SyncLabs] {
        for dark in [false, true] {
            let hc = Theme::new(dark, Choice::Forest)
                .with_color_theme(base)
                .with_increased_contrast();
            assert_eq!(hc.color_theme(), ColorTheme::Preset(Preset::HighContrast));
            assert_eq!((hc.dark(), hc.accent()), (dark, Choice::Forest));
        }
    }
    assert_eq!(Preset::parse("missing"), None);
}

#[test]
fn appearance_follows_system_mode_and_contrast() {
    use crate::theme::{
        Accent as Choice, Appearance, ColorTheme, Preset, SystemAppearance, Theme, ThemeMode,
        ThemeSlot,
    };
    let preset = |p, dark| Theme::new(dark, Choice::Blue).with_color_theme(ColorTheme::Preset(p));
    let sys = |dark, increased_contrast| SystemAppearance {
        dark,
        increased_contrast,
    };
    let fallback = Appearance::default();
    assert_eq!(fallback.mode, ThemeMode::System);
    assert_eq!(fallback.light, Theme::new(false, Choice::Blue));
    assert_eq!(fallback.dark, Theme::new(true, Choice::Blue));
    assert!(!fallback.contrast_light && !fallback.contrast_dark);
    assert_eq!(
        fallback.resolve(sys(true, false)),
        Theme::new(true, Choice::Blue)
    );

    let (light, dark) = (preset(Preset::Tritan, false), preset(Preset::Dimmed, true));
    let mut a = Appearance {
        light,
        dark,
        ..Appearance::default()
    };
    assert_eq!(a.resolve(sys(false, false)), light);
    assert_eq!(a.resolve(sys(true, false)), dark);
    assert_eq!(a.active(sys(false, false)), ThemeSlot::Light);
    assert_eq!(a.active(sys(true, true)), ThemeSlot::Dark);
    // The system asks for more contrast.
    assert_eq!(
        a.resolve(sys(true, true)),
        preset(Preset::DimmedHighContrast, true)
    );
    assert_eq!(
        a.resolve(sys(false, true)),
        preset(Preset::TritanHighContrast, false)
    );
    // The per-mode switch follows the shown theme's mode.
    a.contrast_dark = true;
    assert_eq!(
        a.resolve(sys(true, false)),
        preset(Preset::DimmedHighContrast, true)
    );
    assert_eq!(a.resolve(sys(false, false)), light);
    a.contrast_light = true;
    assert_eq!(
        a.resolve(sys(false, false)),
        preset(Preset::TritanHighContrast, false)
    );
    // Any variant may sit in either slot; a dark theme in the light slot uses the dark switch.
    a.light = preset(Preset::Default, true);
    a.contrast_dark = false;
    assert_eq!(a.resolve(sys(false, false)), preset(Preset::Default, true));
    // Single theme ignores the system appearance but still honours its contrast request.
    a.mode = ThemeMode::Single;
    a.single = preset(Preset::ProtanDeutan, false);
    a.contrast_light = false;
    assert_eq!(a.active(sys(true, false)), ThemeSlot::Single);
    assert_eq!(a.resolve(sys(true, false)), a.single);
    assert_eq!(
        a.resolve(sys(true, true)),
        preset(Preset::ProtanDeutanHighContrast, false)
    );
    assert_eq!(
        ThemeMode::parse(ThemeMode::Single.key()),
        Some(ThemeMode::Single)
    );
    assert_eq!(
        ThemeMode::parse(ThemeMode::System.key()),
        Some(ThemeMode::System)
    );
}
