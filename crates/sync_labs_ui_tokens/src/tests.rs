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

/// The own bases with their five accents: Standard, Sync Labs and their high-contrast forms.
fn own() -> [(Palette, Accents, Avatar); 4] {
    [
        (PALETTE, ACCENTS, AVATAR),
        (SYNC_LABS_PALETTE, SYNC_LABS_ACCENTS, SYNC_LABS_AVATAR),
        (
            STANDARD_HIGH_CONTRAST_PALETTE,
            STANDARD_HIGH_CONTRAST_ACCENTS,
            STANDARD_HIGH_CONTRAST_AVATAR,
        ),
        (
            SYNC_LABS_HIGH_CONTRAST_PALETTE,
            SYNC_LABS_HIGH_CONTRAST_ACCENTS,
            SYNC_LABS_HIGH_CONTRAST_AVATAR,
        ),
    ]
}

/// Every base the library resolves: the own bases with their five accents, then the presets,
/// each with its own accent and per-mode avatars.
fn sets() -> Vec<(Palette, Vec<Accent>, Pair<Avatar>)> {
    let same = |av: Avatar| Pair {
        light: av,
        dark: av,
    };
    let mut out: Vec<_> = own()
        .into_iter()
        .map(|(p, a, av)| (p, highlights(a).to_vec(), same(av)))
        .collect();
    out.extend(
        PRESETS
            .iter()
            .map(|p| (p.palette, vec![p.accent], p.avatar)),
    );
    out
}

fn highlights(a: Accents) -> [Accent; 5] {
    [a.blue, a.indigo, a.ember, a.forest, a.sync_labs]
}

fn statuses(p: Palette) -> [Pair; 5] {
    [p.live, p.orange, p.red, p.purple, p.gray]
}

#[test]
fn text_pairs_at_least_4_5() {
    let mut count = 0;
    for (p, a, _) in sets() {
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
    assert_eq!(count, 4 * 68 + 16 * 18);
}

#[test]
fn components_at_least_3() {
    let mut count = 0;
    for (p, a, _) in sets() {
        for dark in [false, true] {
            let mut test = |f, b| {
                check(at(f, dark), at(b, dark), 3.);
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
    assert_eq!(count, 4 * 62 + 16 * 19);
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
    assert_eq!(count, 4 * 10 + 16);
}

#[test]
fn v2_theme_enumerates_neutral_independent_combinations() {
    use crate::theme::{Accent as Choice, ColorTheme, Theme};
    assert_eq!(Theme::ALL.len(), 40 + 16);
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
            ColorTheme::StandardHighContrast => (
                STANDARD_HIGH_CONTRAST_PALETTE,
                highlights(STANDARD_HIGH_CONTRAST_ACCENTS)[theme.accent() as usize],
                STANDARD_HIGH_CONTRAST_AVATAR,
            ),
            ColorTheme::SyncLabsHighContrast => (
                SYNC_LABS_HIGH_CONTRAST_PALETTE,
                highlights(SYNC_LABS_HIGH_CONTRAST_ACCENTS)[theme.accent() as usize],
                SYNC_LABS_HIGH_CONTRAST_AVATAR,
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
            check(changed.tone().accent_text, tone.page, 4.5);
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
    for (_, _, av) in sets() {
        for av in [av.light, av.dark] {
            for c in av.colors.into_iter().chain([av.me]) {
                check(Rgba(255, 255, 255, 255), c, 4.5);
                count += 1;
            }
        }
    }
    assert_eq!(count, 4 * 12 + 16 * 6);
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
    assert_eq!(count, 4 * 10 + 16 * 5);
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
    assert_eq!(count, 4 * 14 + 16 * 3);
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
    // Pairs below the library's criterion use another token of the same theme (generator SWAPS).
    assert_eq!(
        tone(Preset::ProtanDeutanHighContrast, true).accent,
        hex(0x005bd1) // display-blue-scale-4, was bgColor-accent-emphasis #194fb1
    );
    assert_eq!(tone(Preset::HighContrast, true).on_status, hex(0xffffff));
    assert_eq!(tone(Preset::Dimmed, true).accent_text, hex(0x539bf5));
    assert_eq!(tone(Preset::Dimmed, true).text2, hex(0x92a1b5));
    assert_eq!(tone(Preset::Dimmed, true).on_status, hex(0x010409));
    assert_eq!(tone(Preset::DimmedHighContrast, true).red, hex(0xeb3342));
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
    // Each own base moves to its own high-contrast form and keeps its accent.
    for (base, hc_base) in [
        (ColorTheme::Standard, ColorTheme::StandardHighContrast),
        (ColorTheme::SyncLabs, ColorTheme::SyncLabsHighContrast),
        (
            ColorTheme::StandardHighContrast,
            ColorTheme::StandardHighContrast,
        ),
        (
            ColorTheme::SyncLabsHighContrast,
            ColorTheme::SyncLabsHighContrast,
        ),
    ] {
        for dark in [false, true] {
            let t = Theme::new(dark, Choice::Forest).with_color_theme(base);
            let hc = t.with_increased_contrast();
            assert_eq!(hc.color_theme(), hc_base);
            assert_eq!((hc.dark(), hc.accent()), (dark, Choice::Forest));
            assert_eq!(hc.tone().accent, {
                let a = |x: Accents| x.forest;
                let pick = match hc_base {
                    ColorTheme::StandardHighContrast => a(STANDARD_HIGH_CONTRAST_ACCENTS),
                    _ => a(SYNC_LABS_HIGH_CONTRAST_ACCENTS),
                };
                at(pick.fill, dark)
            });
        }
    }
    assert_eq!(Preset::parse("missing"), None);
}

/// The own high-contrast bases keep headroom over the criterion: text in AAA (7:1) on every
/// surface, controls and status fills at 4.5:1, labels and avatar initials at 7:1, and
/// separators at 3:1 so edges stay visible.
#[test]
fn own_high_contrast_bases_have_headroom() {
    let mut count = 0;
    for (p, accents, av) in own().into_iter().skip(2) {
        for dark in [false, true] {
            let mut test = |f, b, min| {
                check(at(f, dark), at(b, dark), min);
                count += 1;
            };
            let surfaces = [p.page, p.side, p.tile, p.card, p.menu];
            for f in [p.text, p.text2] {
                for b in surfaces {
                    test(f, b, 7.);
                }
            }
            for a in highlights(accents) {
                for b in [p.page, p.card, p.side, p.menu] {
                    test(a.text, b, 7.);
                }
                for b in [p.page, p.side, p.card] {
                    test(a.fill, b, 4.5);
                }
                test(p.on_accent, a.fill, 7.);
            }
            for f in [p.green_text, p.red_text] {
                for b in [p.page, p.side, p.card] {
                    test(f, b, 7.);
                }
            }
            for f in [p.toast_fg, p.toast_link] {
                test(f, p.toast_bg, 7.);
            }
            for s in statuses(p) {
                for b in [p.page, p.side, p.card] {
                    test(s, b, 4.5);
                }
                test(p.on_status, s, 7.);
            }
            test(p.switch_off, p.card, 4.5);
            for b in surfaces {
                let sep = compose(at(p.sep, dark), at(b, dark));
                check(sep, at(b, dark), 3.);
                count += 1;
            }
        }
        for c in av.colors.into_iter().chain([av.me]) {
            check(Rgba(255, 255, 255, 255), c, 7.);
            count += 1;
        }
    }
    assert_eq!(count, 2 * (2 * 84 + 6));
}

/// CIEDE2000 between two opaque colours (Sharma et al. 2005).
fn delta_e(x: Rgba, y: Rgba) -> f64 {
    let lab = |Rgba(r, g, b, _): Rgba| {
        let c = |v: u8| {
            let v = f64::from(v) / 255.;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        let (r, g, b) = (c(r), c(g), c(b));
        let xyz = [
            (0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047,
            0.2126729 * r + 0.7151522 * g + 0.0721750 * b,
            (0.0193339 * r + 0.1191920 * g + 0.9503041 * b) / 1.08883,
        ];
        let f = |t: f64| {
            if t > 216. / 24389. {
                t.cbrt()
            } else {
                (24389. / 27. * t + 16.) / 116.
            }
        };
        let (fx, fy, fz) = (f(xyz[0]), f(xyz[1]), f(xyz[2]));
        (116. * fy - 16., 500. * (fx - fy), 200. * (fy - fz))
    };
    let ((l1, a1, b1), (l2, a2, b2)) = (lab(x), lab(y));
    let cb = (a1.hypot(b1) + a2.hypot(b2)) / 2.;
    let g = 0.5 * (1. - (cb.powi(7) / (cb.powi(7) + 25f64.powi(7))).sqrt());
    let (a1, a2) = ((1. + g) * a1, (1. + g) * a2);
    let (c1, c2) = (a1.hypot(b1), a2.hypot(b2));
    let hue = |a: f64, b: f64| {
        if a == 0. && b == 0. {
            0.
        } else {
            b.atan2(a).to_degrees().rem_euclid(360.)
        }
    };
    let (h1, h2) = (hue(a1, b1), hue(a2, b2));
    let mut dh = h2 - h1;
    if dh > 180. {
        dh -= 360.
    } else if dh < -180. {
        dh += 360.
    }
    let big_dh = 2. * (c1 * c2).sqrt() * (dh.to_radians() / 2.).sin();
    let (lm, cm) = ((l1 + l2) / 2., (c1 + c2) / 2.);
    let hm = if c1 * c2 == 0. {
        h1 + h2
    } else if (h1 - h2).abs() > 180. {
        (h1 + h2 + if h1 + h2 < 360. { 360. } else { -360. }) / 2.
    } else {
        (h1 + h2) / 2.
    };
    let cos = |d: f64| d.to_radians().cos();
    let t = 1. - 0.17 * cos(hm - 30.) + 0.24 * cos(2. * hm) + 0.32 * cos(3. * hm + 6.)
        - 0.2 * cos(4. * hm - 63.);
    let sl = 1. + 0.015 * (lm - 50.).powi(2) / (20. + (lm - 50.).powi(2)).sqrt();
    let (sc, sh) = (1. + 0.045 * cm, 1. + 0.015 * cm * t);
    let rt = -(2. * 30. * (-((hm - 275.) / 25.).powi(2)).exp())
        .to_radians()
        .sin()
        * 2.
        * (cm.powi(7) / (cm.powi(7) + 25f64.powi(7))).sqrt();
    let (dl, dc) = ((l2 - l1) / sl, (c2 - c1) / sc);
    let dhh = big_dh / sh;
    (dl * dl + dc * dc + dhh * dhh + rt * dc * dhh).sqrt()
}

/// The five highlights of an own high-contrast base must stay told apart: no pair of fills
/// closer than CIEDE2000 4 in either mode, and Ember (Brasa) well away from the brand
/// red-orange (Sync Labs) on the Sync Labs base, where it once sat at 0.8.
#[test]
fn own_high_contrast_highlights_stay_apart() {
    let own = own();
    for (i, min_ember) in [(2, 0.), (3, 15.)] {
        let (_, accents, _) = own[i];
        let fills = highlights(accents).map(|a| a.fill);
        for dark in [false, true] {
            for (a, x) in fills.iter().enumerate() {
                for (b, y) in fills.iter().enumerate().skip(a + 1) {
                    let d = delta_e(at(*x, dark), at(*y, dark));
                    assert!(d >= 4., "base {i} dark={dark} fills {a}/{b}: {d:.2}");
                }
            }
            let d = delta_e(
                at(accents.ember.fill, dark),
                at(accents.sync_labs.fill, dark),
            );
            assert!(
                d >= min_ember,
                "base {i} dark={dark} ember/sync_labs: {d:.2} < {min_ember}"
            );
        }
    }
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
    // A system contrast request takes an own base to its own high-contrast form.
    assert_eq!(
        fallback.resolve(sys(true, true)),
        Theme::new(true, Choice::Blue).with_color_theme(ColorTheme::StandardHighContrast)
    );
    let brand = Appearance {
        light: Theme::new(false, Choice::SyncLabs).with_color_theme(ColorTheme::SyncLabs),
        contrast_light: true,
        ..Appearance::default()
    };
    assert_eq!(
        brand.resolve(sys(false, false)),
        Theme::new(false, Choice::SyncLabs).with_color_theme(ColorTheme::SyncLabsHighContrast)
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

#[test]
fn a_theme_equals_the_item_of_all_it_renders_as() {
    use crate::theme::{Accent, ColorTheme, Theme};
    // Presets ignore the accent, so the saved theme of any accent is the same as the one in ALL.
    for theme in Theme::ALL {
        for accent in Accent::ALL {
            let t = theme.with_accent(accent);
            let same_look = Theme::ALL[t.variant_index()];
            assert!(std::ptr::eq(t.tone(), same_look.tone()));
            let preset = matches!(t.color_theme(), ColorTheme::Preset(_));
            assert_eq!(
                t == same_look,
                preset || accent == same_look.accent(),
                "{t:?}"
            );
            if preset {
                assert!(Theme::ALL.contains(&t), "{t:?} not in Theme::ALL");
            }
        }
    }
}
