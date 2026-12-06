//! Icon catalogue: render, colour by role and state, contrast, names and the SVG subset.
use crate::icons::{
    self, DISABLED_OPACITY, Ic, IconCategory, IconRole, IconSize, IconState, by_name, role_for,
};
use crate::testing::Harness;
use crate::theme::colour;
use crate::{Accent, Ctx, Icon, Node, Theme, Tone, row};
use rune::text::icon_coverage;
use sync_labs_ui_check::{blend, contrast};
use sync_labs_ui_core::icon_svg;
use sync_labs_ui_tokens::{self as tok, Rgba};

fn r0() -> [&'static Icon; 11] {
    [
        &icons::HOJE,
        &icons::TAREFAS,
        &icons::PROJETOS,
        &icons::AGENTES,
        &icons::ROTINAS,
        &icons::BUSCAR,
        &icons::AJUSTES,
        &icons::BARRA_LATERAL,
        &icons::MAIS,
        &icons::VISTO,
        &crate::overlay::FECHAR,
    ]
}

fn ink(i: &Icon, px: u32) -> usize {
    icon_coverage(i.rune_icon(), px)
        .iter()
        .filter(|&&c| c > 0)
        .count()
}

/// FNV-1a over the coverage mask: a pixel-exact fingerprint of the rasterized icon.
fn fingerprint(i: &Icon, px: u32) -> u64 {
    icon_coverage(i.rune_icon(), px)
        .iter()
        .fold(0xcbf2_9ce4_8422_2325, |h, &b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        })
}

fn hex(v: u32) -> Rgba {
    Rgba((v >> 16) as u8, (v >> 8) as u8, v as u8, 255)
}

/// Primer-like presets (GitHub light and dark foreground roles on their canvases), filled the
/// way an app maps an external preset onto `Tone`: the icon only ever sees the `Tone`.
fn primer(dark: bool) -> Tone {
    let mut t = *Theme::new(dark, Accent::Blue).tone();
    let [page, side, text, text2, accent, green, red, orange] = if dark {
        [
            0x0d1117, 0x151b23, 0xf0f6fc, 0x9198a1, 0x4493f8, 0x3fb950, 0xf85149, 0xd29922,
        ]
    } else {
        [
            0xffffff, 0xf6f8fa, 0x1f2328, 0x59636e, 0x0969da, 0x1a7f37, 0xd1242f, 0x9a6700,
        ]
    };
    t.page = hex(page);
    t.side = hex(side);
    t.card = hex(page);
    t.text = hex(text);
    t.text2 = hex(text2);
    t.gray = hex(text2);
    t.accent_text = hex(accent);
    t.green_text = hex(green);
    t.red_text = hex(red);
    t.orange = hex(orange);
    t
}

fn tones() -> Vec<(String, Tone)> {
    let mut out: Vec<(String, Tone)> = Theme::ALL
        .iter()
        .map(|t| (format!("{t:?}"), *t.tone()))
        .collect();
    out.push(("primer-light".into(), primer(false)));
    out.push(("primer-dark".into(), primer(true)));
    out
}

#[test]
fn every_catalogue_icon_paints_at_every_token_size() {
    for ic in Ic::ALL {
        for size in IconSize::ALL {
            let px = size.px() as u32;
            let painted = ink(ic.icon(), px);
            // At least one pixel per row on average: a real glyph, not a stray dot.
            assert!(
                painted >= px as usize,
                "{} at {px}px paints {painted}",
                ic.name()
            );
        }
    }
}

#[test]
fn r0_icons_rasterize_exactly_as_before_the_catalogue() {
    // Coverage of the approved R0 bodies (unchanged since main b58e294) at 14/16/20/24 px.
    const EXPECTED: [[u64; 4]; 11] = include!("tests_icons_r0.in");
    let got = r0().map(|glyph| [14, 16, 20, 24].map(|px| fingerprint(glyph, px)));
    for (i, glyph) in r0().into_iter().enumerate() {
        assert_eq!(got[i], EXPECTED[i], "{} changed; now {got:?}", glyph.name());
    }
}

#[test]
fn bodies_use_only_current_colour_and_the_generator_subset() {
    let all = Ic::ALL.iter().map(|i| i.icon()).chain(r0());
    for glyph in all {
        let body = glyph.body();
        assert!(
            !body.contains('#') && !body.to_ascii_lowercase().contains("rgb("),
            "{} fixes a colour",
            glyph.name()
        );
        icon_svg::validate(body).unwrap_or_else(|e| panic!("{}: {e}", glyph.name()));
        assert_eq!(glyph.view(), 24.0, "{}", glyph.name());
    }
    for ic in Ic::ALL {
        let width = format!(r#"stroke-width="{}""#, tok::ICON.stroke);
        assert!(
            ic.icon().body().contains(&width),
            "{} ignores the token stroke",
            ic.name()
        );
    }
}

#[test]
fn names_are_unique_stable_and_found_by_name() {
    let mut names: Vec<&str> = Ic::ALL.iter().map(|i| i.name()).collect();
    names.extend(r0().map(Icon::name));
    let count = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), count, "duplicate icon name");
    for ic in Ic::ALL {
        assert_eq!(by_name(ic.name()), Some(ic));
        assert!(
            !ic.label().is_empty() && ic.label() != ic.name(),
            "{}",
            ic.name()
        );
    }
    assert_eq!(by_name("missing"), None);
    for category in IconCategory::ALL {
        assert!(
            Ic::ALL.iter().any(|i| i.category() == category),
            "{category:?} empty"
        );
    }
}

#[test]
fn trading_station_set_is_complete() {
    let drawn = [
        "order_book",
        "price_ladder",
        "time_and_sales",
        "order_ticket",
        "position",
        "trend_line",
        "horizontal_line",
        "vertical_line",
        "channel",
        "fib_retracement",
        "fib_fan",
        "fib_extension",
        "pitchfork",
        "arrow_buy",
        "arrow_sell",
        "ruler_price",
        "ruler_time",
        "rectangle_draw",
        "ellipse_draw",
        "triangle_draw",
    ];
    let imported = [
        "candles",
        "chart_line",
        "chart_columns",
        "chart_bars",
        "chart_combined",
        "trend_up",
        "trend_down",
        "wallet",
        "alert",
        "alert_ringing",
        "news",
        "workspace",
        "layout_grid",
        "fullscreen",
        "maximize",
        "minimize",
        "lock",
        "unlock",
        "split_columns",
        "split_rows",
        "dock",
        "detach",
        "external_link",
        "layout_panel_left",
        "layout_panel_top",
        "dock_left",
        "dock_right",
        "dock_top",
        "dock_bottom",
        "pointer",
        "crosshair",
        "eraser",
        "pan",
        "magnet",
        "show",
        "hide",
        "text",
        "ruler",
        "square",
        "rectangle",
        "circle",
        "triangle",
    ];
    for name in drawn.into_iter().chain(imported) {
        assert!(by_name(name).is_some(), "missing {name}");
    }
}

#[test]
fn every_state_keeps_icon_contrast_on_every_surface() {
    // Collects every violation (not the first) so one run shows the whole list.
    let mut bad = Vec::new();
    for (theme, tone) in tones() {
        let surfaces = [
            ("page", tone.page),
            ("side", tone.side),
            ("card", tone.card),
        ];
        for (surface, bg) in surfaces {
            let bg = [bg.0, bg.1, bg.2];
            for base in IconRole::ALL {
                let rest = contrast(blend(base.color(&tone), 1.0, bg), bg);
                for state in IconState::ALL {
                    let role = role_for(state, base);
                    let ratio = contrast(blend(role.color(&tone), 1.0, bg), bg);
                    if role == IconRole::Disabled {
                        // Disabled controls are exempt (WCAG 1.4.11); it must still read as dimmer.
                        if ratio <= 1.2 {
                            bad.push(format!("{theme}/{surface}: disabled vanishes ({ratio})"));
                        }
                        if base != IconRole::Disabled && ratio >= rest {
                            bad.push(format!(
                                "{theme}/{surface}/{base:?}: disabled not dimmer ({ratio:.2} >= {rest:.2})"
                            ));
                        }
                    } else if ratio < 3.0 {
                        bad.push(format!(
                            "{theme}/{surface}/{base:?}/{state:?}: {ratio:.2} < 3:1"
                        ));
                    }
                }
            }
        }
    }
    let list = bad.join("\n");
    assert!(bad.is_empty(), "{} failures:\n{list}", bad.len());
}

#[test]
fn role_for_is_a_pure_state_map() {
    use IconRole::*;
    for base in IconRole::ALL {
        assert_eq!(role_for(IconState::Disabled, base), Disabled);
        let active = role_for(IconState::Active, base);
        assert_eq!(active, if base == Disabled { Disabled } else { Accent });
    }
    assert_eq!(role_for(IconState::Rest, Text2), Text2);
    assert_eq!(role_for(IconState::Hover, Text2), Text);
    assert_eq!(role_for(IconState::Hover, Muted), Text);
    assert_eq!(role_for(IconState::Hover, Positive), Positive);
    let tone = Theme::new(false, crate::Accent::Blue).tone();
    assert_eq!(
        Disabled.color(tone).3,
        (255. * DISABLED_OPACITY).round() as u8
    );
}

#[derive(Default)]
struct Sheet {
    theme: usize,
}

fn sheet(s: &Sheet, _: &Ctx) -> Node {
    let t = Theme::ALL[s.theme];
    row().children(IconSize::ALL.into_iter().flat_map(|size| {
        IconState::ALL.into_iter().map(move |state| {
            Node::icon(Ic::Candles, size)
                .color(role_for(state, IconRole::Text2).color(t.tone()))
                .key(format!("ic-{size:?}-{state:?}"))
                .decorative()
        })
    }))
}

#[test]
fn node_icon_lays_out_at_the_token_size_and_paints_the_role_ink() {
    for theme in [0, 5, 10, 15] {
        let h = Harness::new(
            Sheet { theme },
            sheet,
            (900., 100.),
            Theme::ALL[theme].dark(),
        );
        let tone = Theme::ALL[theme].tone();
        for size in IconSize::ALL {
            for state in IconState::ALL {
                let key = format!("ic-{size:?}-{state:?}");
                let e = h.find(&key).unwrap();
                assert_eq!(e.role, "icon", "{key}");
                assert_eq!((e.rect.w, e.rect.h), (size.px(), size.px()), "{key}");
                let want = colour(role_for(state, IconRole::Text2).color(tone));
                assert_eq!(h.inspect(&key).unwrap().text_color, Some(want), "{key}");
            }
        }
    }
}

#[test]
fn icon_size_tokens_keep_the_pixels_components_used() {
    assert_eq!(
        IconSize::ALL.map(IconSize::px),
        [12., 14., 16., 20., 24.],
        "components migrated from 14/16/20 literals"
    );
    assert_eq!(tok::ICON.stroke, 1.8, "the R0 stroke");
}

#[test]
fn catalogue_rasterizes_identically_on_every_target() {
    // The same fold as examples/icon_wasm_probe.rs; its wasm32 build must print this value.
    // Update it only for an intended icon change, then rerun the probe.
    const EXPECTED: u64 = 0x9c08_680e_5b03_b7e5;
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for ic in Ic::ALL {
        for size in IconSize::ALL {
            for b in icon_coverage(ic.icon().rune_icon(), size.px() as u32) {
                h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
            }
        }
    }
    assert_eq!(h, EXPECTED, "catalogue fingerprint is now {h:016x}");
}

#[test]
fn icon_name_reaches_the_tree_alone_and_in_an_icon_only_button() {
    let mut h = Harness::new(
        (),
        |_, cx| {
            let t = crate::Theme::ALL[0];
            let _ = cx;
            row()
                .child(Node::icon(Ic::Candles, IconSize::Md).key("alone"))
                .child(
                    Node::icon(Ic::Candles, IconSize::Md)
                        .key("quiet")
                        .decorative(),
                )
                .child(
                    crate::Button::icon("btn", Ic::Candles.icon(), Ic::Candles.label()).build(&t),
                )
        },
        (200., 60.),
        false,
    );
    let alone = h.a11y("alone").expect("a named icon is in the tree");
    assert_eq!(alone["role"], "image", "{alone}");
    assert_eq!(alone["name"], Ic::Candles.label(), "{alone}");
    assert!(h.a11y("quiet").is_none(), "decorative leaves the tree");
    let btn = h.a11y("btn").unwrap();
    assert_eq!(btn["role"], "button");
    assert_eq!(btn["name"], Ic::Candles.label(), "{btn}");
    assert!(
        h.a11y("btn-icon").is_none(),
        "the glyph does not repeat the name"
    );
    let _ = &mut h;
}
