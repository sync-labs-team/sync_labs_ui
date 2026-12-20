use crate::{testing::Harness, theme::colour, *};
use sync_labs_ui_tokens as tok;

fn theme(cx: &Ctx) -> Theme {
    Theme::new(cx.system_dark, Accent::Blue)
}

fn fixture(
    family: &'static str,
    size: (f32, f32),
    dark: bool,
) -> Harness<(&'static str, TextEdit)> {
    Harness::new(
        (family, TextEdit::default()),
        |(family, query), cx| {
            let t = theme(cx);
            let mut layer = Vec::new();
            let base = match *family {
                "command-palette" => {
                    CommandPalette::new("cp", "Search", query, "Search")
                        .group(
                            "Actions",
                            vec![PaletteRow::new("a", "Alpha"), PaletteRow::new("b", "Beta")],
                        )
                        .selected(1)
                        .reduced_motion(true)
                        .build(&t, &mut layer);
                    col()
                }
                "bottom-nav" => BottomNav::new(
                    "nav",
                    "Navigation",
                    &[NavItem::new("a", "A"), NavItem::new("b", "B")],
                )
                .selected(Some(1))
                .build(&t),
                "pagination" => Pagination::new("pages", "Pages", 2, 12).build(&t),
                "data-table" => DataTable::new(
                    "data",
                    &[Column::new("name", "Name").width(600.)],
                    &[
                        Row::new("a", vec!["A".into()]),
                        Row::new("b", vec!["B".into()]),
                        Row::new("c", vec!["C".into()]),
                    ],
                )
                .banded()
                .build(&t),
                "badge-status" => col().children(
                    [
                        ("neutral", StatusKind::Neutral),
                        ("success", StatusKind::Success),
                        ("warn", StatusKind::Warn),
                        ("error", StatusKind::Error),
                    ]
                    .into_iter()
                    .map(|(key, kind)| StatusPill::new(key, "Status", kind).outlined().build(&t)),
                ),
                "default-pills" => col().children(
                    [
                        ("neutral", StatusKind::Neutral),
                        ("success", StatusKind::Success),
                        ("warn", StatusKind::Warn),
                        ("error", StatusKind::Error),
                    ]
                    .into_iter()
                    .map(|(key, kind)| StatusPill::new(key, "Status", kind).build(&t)),
                ),
                "stat-kpi" => Stat::new("stat", "Items", "0")
                    .freshness(Freshness::Stale)
                    .build(&t),
                "event-tape" => EventTape::new(
                    "tape",
                    "Events",
                    &[
                        EventItem::new("a", "09:00", "A", vec!["1".into()]),
                        EventItem::new("b", "09:01", "B", vec!["2".into()]),
                        EventItem::new("c", "09:02", "C", vec!["3".into()]),
                    ],
                )
                .freshness(Freshness::Current)
                .selected(Some("c"))
                .build(&t),
                "quote-strip" => QuoteStrip::new(
                    "quotes",
                    "Quotes",
                    &[QuoteItem::new("a", "A", "Sample")
                        .change(Some("-1".into()), Some(StatusKind::Error))
                        .freshness(Freshness::Missing)],
                )
                .build(&t),
                "default-table" => DataTable::new(
                    "default",
                    &[Column::new("name", "Name").width(600.)],
                    &[
                        Row::new("a", vec!["A".into()]),
                        Row::new("b", vec!["B".into()]),
                        Row::new("c", vec!["C".into()]),
                    ],
                )
                .selected(&["c".into()])
                .build(&t),
                "timeline" => Timeline::new(
                    "time",
                    &[
                        TimelineItem::new("a", "A", "09:00"),
                        TimelineItem::new("b", "B", "10:00"),
                    ],
                )
                .selected(Some("b"))
                .build(&t),
                "skeleton" => Skeleton::new("sk", "Loading")
                    .reduced_motion(true)
                    .build(&t),
                "agenda-calendar" => {
                    AgendaCalendar::new("agenda", CivilDate::new(2024, 2, 1).unwrap(), &[])
                        .selected(CivilDate::new(2024, 2, 2))
                        .build(&t)
                }
                "banner" => {
                    Banner::new("banner", BannerKind::Activity, "Activity", "Details")
                        .reduced_motion(true)
                        .build(&t, &mut layer);
                    col()
                }
                "inline-alert" => {
                    InlineAlert::new("alert", "Info", InlineAlertKind::Info).build(&t)
                }
                "sheet" => {
                    Sheet::new("sheet", "Detail")
                        .reduced_motion(true)
                        .build(&t, &mut layer);
                    col()
                }
                "drop-zone" => DropZone::new("zone")
                    .insertion_line()
                    .card("a", text("A"))
                    .slot(Some(0), 60.)
                    .reduced_motion(true)
                    .build::<(&'static str, TextEdit)>(&t),
                "bottom-sheet" => {
                    BottomSheet::<(&'static str, TextEdit)>::new("bottom-sheet", "Menu")
                        .body(text("Body"))
                        .reduced_motion(true)
                        .build(&t, &mut layer);
                    col()
                }
                "dialog" => {
                    Dialog::new("dialog", "Detail")
                        .reduced_motion(true)
                        .build(&t, &mut layer);
                    col()
                }
                _ => unreachable!(),
            };
            root(base, layer)
        },
        size,
        dark,
    )
}

fn close(actual: f32, expected: f32, property: &str) {
    assert!(
        (actual - expected).abs() < 0.1,
        "{property}: {actual} != {expected}"
    );
}

fn ring_and_shadow(h: &Harness<(&'static str, TextEdit)>, key: &str, q: &Tone) {
    let shadows = h.shadows(key);
    assert_eq!(shadows.len(), 2, "two shadow layers");
    let ring = &shadows[0];
    assert_eq!(
        (
            ring.x,
            ring.y,
            ring.blur,
            ring.spread,
            ring.color,
            ring.inset
        ),
        (0., 0., 0., 2., colour(q.sep), false),
        "ring geometry and paint"
    );
    let shadow = &shadows[1];
    assert_eq!(
        (
            shadow.x,
            shadow.y,
            shadow.blur,
            shadow.spread,
            shadow.color,
            shadow.inset
        ),
        (0., 12., 30., 0., colour(tok::Rgba(0, 0, 0, 51)), false),
        "outer shadow geometry and paint"
    );
}

#[test]
fn command_palette_border_radius_1() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let mut h = fixture("command-palette", size, dark);
            h.press("cp-input");
            assert_eq!(h.inspect("cp").unwrap().radius, tok::RADIUS.field);
        }
    }
}

#[test]
fn command_palette_box_shadow_2() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let mut h = fixture("command-palette", size, dark);
            h.press("cp-input");
            let q = Theme::new(dark, Accent::Blue).tone();
            ring_and_shadow(&h, "cp", q);
        }
    }
}

#[test]
fn command_palette_margin_top_3() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let mut h = fixture("command-palette", size, dark);
            h.press("cp-input");
            assert_eq!(h.inspect("cp-layer").unwrap().inset[1], 0.);
        }
    }
}

#[test]
fn command_palette_align_self_4() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let mut h = fixture("command-palette", size, dark);
            h.press("cp-input");
            let r = h.find("cp").unwrap().rect;
            close(r.y + r.h / 2., size.1 / 2., "vertical center");
        }
    }
}

#[test]
fn command_palette_border_5() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let mut h = fixture("command-palette", size, dark);
            h.press("cp-input");
            let q = Theme::new(dark, Accent::Blue).tone();
            assert_eq!(
                h.inspect("cp-row-b").unwrap().border_color,
                Some(colour(q.accent_text))
            );
            assert_eq!(
                h.inspect("cp-row-b").unwrap().inset,
                [11., 9., 11., 9.],
                "border width plus existing padding"
            );
            assert!(h.find("cp-row-b-bar").is_none());
        }
    }
}

#[test]
fn command_palette_background_6() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let mut h = fixture("command-palette", size, dark);
            h.press("cp-input");
            let q = Theme::new(dark, Accent::Blue).tone();
            assert_eq!(h.inspect("cp-row-b").unwrap().fill, colour(q.card));
        }
    }
}

#[test]
fn bottom_nav_border_color_7() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("bottom-nav", size, dark);
            let q = Theme::new(dark, Accent::Blue).tone();
            assert_eq!(
                h.inspect("nav-b").unwrap().border_color,
                Some(colour(q.accent_text))
            );
        }
    }
}

#[test]
fn bottom_nav_background_8() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("bottom-nav", size, dark);
            assert_eq!(h.inspect("nav-b").unwrap().fill.a, 0.);
        }
    }
}

#[test]
fn pagination_border_radius_9() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("pagination", size, dark);
            for button in h
                .all()
                .into_iter()
                .filter(|e| e.role == "button" && e.key.starts_with("pages-"))
            {
                assert_eq!(
                    h.inspect(&button.key).unwrap().radius,
                    tok::RADIUS.pill,
                    "{}",
                    button.key
                );
            }
        }
    }
}

#[test]
fn pagination_selected_label_uses_readable_ink_on_light_pill() {
    for t in Theme::ALL {
        let h = Harness::new(
            t,
            |t, _| Pagination::new("pages", "Pages", 2, 12).build(t),
            (800., 600.),
            t.dark(),
        );
        let q = t.tone();
        let active = h.inspect("pages-page-2").unwrap();
        assert_eq!(active.fill, colour(q.fill2));
        assert_eq!(h.a11y("pages-page-2").unwrap()["current"], "page");
        let label = h.inspect_text("2").unwrap();
        let expected = if t.dark() { q.accent_text } else { q.text };
        assert_eq!(label.text_color, Some(colour(expected)), "{t:?}");
        assert_eq!(
            h.inspect_text("3").unwrap().text_color,
            Some(colour(q.text))
        );
    }
}
#[test]
fn data_table_background_10() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("data-table", size, dark);
            let q = Theme::new(dark, Accent::Blue).tone();
            assert_eq!(h.inspect("data-row-b").unwrap().fill, colour(q.side));
        }
    }
}

#[test]
fn data_table_border_11() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("data-table", size, dark);
            let viewport = h.inspect_parent("data-table").unwrap();
            assert_eq!(viewport.border_color, None, "scroll viewport has no border");
            assert_eq!(viewport.inset, [0.; 4], "no border or padding");
        }
    }
}

#[test]
fn data_table_box_shadow_12() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("data-table", size, dark);
            let q = Theme::new(dark, Accent::Blue).tone();
            let viewport = h.inspect_parent("data-table").unwrap();
            let s = viewport
                .key
                .as_deref()
                .map(|key| h.shadows(key))
                .unwrap_or_default();
            assert_eq!(viewport.key.as_deref(), Some("data-viewport"));
            assert_eq!(viewport.radius, tok::RADIUS.field);
            assert_eq!(s.len(), 1, "ring count");
            let r = &s[0];
            assert_eq!(
                (r.x, r.y, r.blur, r.spread, r.color, r.inset),
                (0., 0., 0., 1., colour(q.sep), false),
                "ring geometry and paint"
            );
        }
    }
}

#[test]
fn badge_status_background_13() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("badge-status", size, dark);
            let q = Theme::new(dark, Accent::Blue).tone();
            for kind in ["neutral", "success", "warn", "error"] {
                assert_eq!(
                    h.inspect(&format!("{kind}-chip")).unwrap().fill,
                    colour(q.card),
                    "{kind}"
                );
            }
        }
    }
}

#[test]
fn badge_status_border_color_14() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("badge-status", size, dark);
            for kind in ["neutral", "success", "warn", "error"] {
                let ink = h.inspect(&format!("{kind}-label")).unwrap().text_color;
                assert!(ink.is_some(), "{kind} label paint");
                assert_eq!(
                    h.inspect(&format!("{kind}-chip")).unwrap().border_color,
                    ink,
                    "{kind} border equals text"
                );
            }
        }
    }
}

#[test]
fn timeline_border_15() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("timeline", size, dark);
            let q = Theme::new(dark, Accent::Blue).tone();
            for key in ["time-a", "time-b"] {
                let card = h.inspect(key).unwrap();
                assert_eq!(
                    card.border_color,
                    Some(colour(q.sep)),
                    "{key} solid border paint"
                );
                assert_eq!(
                    card.inset,
                    [tok::SPACE.s + 1.; 4],
                    "{key} border width plus existing padding"
                );
            }
        }
    }
}

#[test]
fn timeline_border_radius_16() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("timeline", size, dark);
            for key in ["time-a", "time-b"] {
                assert_eq!(h.inspect(key).unwrap().radius, tok::RADIUS.card, "{key}");
            }
        }
    }
}

#[test]
fn skeleton_background_17() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("skeleton", size, dark);
            let q = Theme::new(dark, Accent::Blue).tone();
            assert_eq!(h.inspect("sk").unwrap().fill, colour(q.card));
        }
    }
}

#[test]
fn skeleton_border_18() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("skeleton", size, dark);
            let q = Theme::new(dark, Accent::Blue).tone();
            assert_eq!(
                h.inspect("sk").unwrap().border_color,
                Some(colour(q.sep)),
                "solid separator paint"
            );
            assert_eq!(
                h.inspect("sk").unwrap().inset,
                [tok::SPACE.l + 1.; 4],
                "padding plus 1px border"
            );
            assert_eq!(h.inspect("sk").unwrap().radius, tok::RADIUS.card);
        }
    }
}

#[test]
fn agenda_calendar_border_color_19() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("agenda-calendar", size, dark);
            let q = Theme::new(dark, Accent::Blue).tone();
            for key in ["agenda-day-1", "agenda-day-2"] {
                assert_eq!(
                    h.inspect(key).unwrap().border_color,
                    Some(colour(q.sep)),
                    "{key}"
                );
            }
        }
    }
}

#[test]
fn agenda_calendar_border_radius_20() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("agenda-calendar", size, dark);
            for key in ["agenda-day-1", "agenda-day-2"] {
                assert_eq!(h.inspect(key).unwrap().radius, 3., "{key}");
            }
        }
    }
}

#[test]
fn agenda_calendar_min_height_21() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("agenda-calendar", size, dark);
            for key in [
                "agenda-day-1",
                "agenda-day-2",
                "agenda-day-3",
                "agenda-day-8",
                "agenda-day-9",
                "agenda-day-29",
            ] {
                close(h.find(key).unwrap().rect.h, 34., key);
            }
        }
    }
}

#[test]
fn banner_border_radius_22() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("banner", size, dark);
            assert_eq!(h.inspect("banner").unwrap().radius, tok::RADIUS.control);
        }
    }
}

#[test]
fn banner_border_inline_start_23() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("banner", size, dark);
            let q = Theme::new(dark, Accent::Blue).tone();
            assert_eq!(
                h.inspect("banner").unwrap().border_color,
                Some(colour(q.accent_text))
            );
            assert_eq!(
                h.inspect("banner").unwrap().inset,
                [16., 10., 12., 10.],
                "border width plus existing padding"
            );
        }
    }
}

#[test]
fn banner_box_shadow_24() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("banner", size, dark);
            assert!(h.shadows("banner").is_empty());
        }
    }
}

#[test]
fn inline_alert_background_25() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("inline-alert", size, dark);
            let q = Theme::new(dark, Accent::Blue).tone();
            assert_eq!(h.inspect("alert").unwrap().fill, colour(q.side));
        }
    }
}

#[test]
fn inline_alert_border_radius_26() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("inline-alert", size, dark);
            assert_eq!(h.inspect("alert").unwrap().radius, tok::RADIUS.sheet);
        }
    }
}

#[test]
fn sheet_border_radius_27() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("sheet", size, dark);
            assert_eq!(h.inspect("sheet").unwrap().radius, 0.);
        }
    }
}

#[test]
fn sheet_box_shadow_28() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("sheet", size, dark);
            let q = Theme::new(dark, Accent::Blue).tone();
            ring_and_shadow(&h, "sheet", q);
        }
    }
}

#[test]
fn sheet_padding_29() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("sheet", size, dark);
            assert_eq!(h.inspect("sheet-layer").unwrap().inset, [0.; 4]);
        }
    }
}

#[test]
fn sheet_border_radius_30() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("sheet", size, dark);
            assert_eq!(h.inspect("sheet").unwrap().radius, 0.);
        }
    }
}

#[test]
fn sheet_height_31() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("sheet", size, dark);
            close(h.find("sheet").unwrap().rect.h, size.1, "viewport height");
        }
    }
}

#[test]
fn drop_zone_height_32() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("drop-zone", size, dark);
            close(h.find("zone-slot").unwrap().rect.h, 5., "slot height");
        }
    }
}

#[test]
fn drop_zone_border_33() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("drop-zone", size, dark);
            assert_eq!(
                h.inspect("zone-slot").unwrap().border_color,
                None,
                "no border paint"
            );
            assert_eq!(
                h.inspect("zone-slot").unwrap().inset,
                [0.; 4],
                "zero border width"
            );
        }
    }
}

#[test]
fn drop_zone_background_34() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("drop-zone", size, dark);
            let q = Theme::new(dark, Accent::Blue).tone();
            assert_eq!(h.inspect("zone-slot").unwrap().fill, colour(q.accent_text));
        }
    }
}

#[test]
fn drop_zone_border_radius_35() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("drop-zone", size, dark);
            assert_eq!(h.inspect("zone-slot").unwrap().radius, 3.);
        }
    }
}

#[test]
fn drop_zone_font_size_36() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("drop-zone", size, dark);
            let slot = h.find("zone-slot").unwrap();
            assert_eq!(h.inspect("zone-slot").unwrap().text_size, None);
            assert!(
                h.all()
                    .iter()
                    .filter(|e| e.path.starts_with(&format!("{}/", slot.path)))
                    .all(|e| e.text.is_empty()),
                "slot has no visible text"
            );
        }
    }
}

#[test]
fn unrelated_dialog_keeps_modal_surface() {
    let h = fixture("dialog", (800., 600.), false);
    let q = Theme::new(false, Accent::Blue).tone();
    assert_eq!(h.inspect("dialog").unwrap().radius, 18.);
    assert_eq!(h.inspect("dialog").unwrap().fill, colour(q.card));
    assert_eq!(
        h.inspect("dialog-scrim").unwrap().fill,
        colour(q.scrim_dialog)
    );
    assert_eq!(h.shadows("dialog").len(), tok::SHADOW.dialog.len());
}

#[test]
fn unrelated_bottom_sheet_keeps_scrim_and_partial_height() {
    let h = fixture("bottom-sheet", (400., 500.), false);
    let q = Theme::new(false, Accent::Blue).tone();
    let panel = h.find("bottom-sheet").unwrap().rect;
    close(panel.h, 375., "partial height");
    assert_eq!(h.inspect("bottom-sheet").unwrap().fill, colour(q.sheet));
    assert_eq!(
        h.inspect("bottom-sheet-scrim").unwrap().fill,
        colour(q.scrim_dialog)
    );
}

#[test]
fn selection_states_and_odd_rows_stay_intact() {
    let mut h = fixture("command-palette", (800., 600.), false);
    h.press("cp-input");
    assert!(h.inspect("cp-row-b").unwrap().item_selected);
    assert!(!h.inspect("cp-row-a").unwrap().item_selected);
    let h = fixture("bottom-nav", (400., 500.), false);
    assert_eq!(h.a11y("nav-b").unwrap()["current"], "page");
    let h = fixture("pagination", (800., 600.), false);
    assert_eq!(h.a11y("pages-page-2").unwrap()["current"], "page");
    let h = fixture("data-table", (400., 500.), false);
    let q = Theme::new(false, Accent::Blue).tone();
    for key in ["data-row-a", "data-row-c"] {
        assert_eq!(h.inspect(key).unwrap().fill, colour(q.card));
    }
    assert!(h.inspect_parent("data-table").unwrap().scroll_axes[0]);
}
fn assert_option1_pill(
    h: &Harness<(&'static str, TextEdit)>,
    key: &str,
    fill: tok::Rgba,
    ink: tok::Rgba,
) {
    let chip = h.inspect(&format!("{key}-chip")).unwrap();
    assert_eq!(chip.fill, colour(fill), "{key} fill");
    assert_eq!(chip.border_color, None, "{key} border");
    assert_eq!(
        h.inspect(&format!("{key}-label")).unwrap().text_color,
        Some(colour(ink)),
        "{key} label paint"
    );
}

#[test]
fn default_status_pill_keeps_option1_paint() {
    for dark in [false, true] {
        let h = fixture("default-pills", (800., 600.), dark);
        let q = Theme::new(dark, Accent::Blue).tone();
        for (key, fill, ink) in [
            ("neutral", q.fill, q.text),
            ("success", q.live, q.on_status),
            ("warn", q.orange, q.on_status),
            ("error", q.red, q.on_status),
        ] {
            assert_option1_pill(&h, key, fill, ink);
        }
    }
}

#[test]
fn stat_kpi_freshness_uses_plain_text() {
    for dark in [false, true] {
        let h = fixture("stat-kpi", (800., 600.), dark);
        let q = Theme::new(dark, Accent::Blue).tone();
        assert_eq!(h.inspect("stat-freshness-chip").unwrap().fill.a, 0.);
        assert_eq!(
            h.inspect("stat-freshness-label").unwrap().text_color,
            Some(colour(q.text2))
        );
    }
}

#[test]
fn event_tape_pill_keeps_option1_paint() {
    for dark in [false, true] {
        let h = fixture("event-tape", (800., 600.), dark);
        let q = Theme::new(dark, Accent::Blue).tone();
        assert_option1_pill(&h, "tape-status", q.live, q.on_status);
    }
}

#[test]
fn quote_strip_change_uses_semantic_text_ink() {
    for dark in [false, true] {
        let h = fixture("quote-strip", (800., 600.), dark);
        let q = Theme::new(dark, Accent::Blue).tone();
        let change = h.inspect("quotes-item-a-change").unwrap();
        assert_eq!(change.fill, rune::Color::TRANSPARENT);
        assert_eq!(change.text_color, Some(colour(q.red_text)));
        assert_eq!(change.text.as_deref(), Some("-1"));
        assert_eq!(change.role, "status");
    }
}

#[test]
fn quote_strip_freshness_pill_keeps_option1_paint() {
    for dark in [false, true] {
        let h = fixture("quote-strip", (800., 600.), dark);
        let q = Theme::new(dark, Accent::Blue).tone();
        assert_option1_pill(&h, "quotes-item-a-freshness", q.fill, q.text);
    }
}

#[test]
fn event_tape_and_default_table_keep_option1_row_fills() {
    for dark in [false, true] {
        let q = Theme::new(dark, Accent::Blue).tone();
        for (family, key) in [("event-tape", "tape-table"), ("default-table", "default")] {
            let h = fixture(family, (400., 500.), dark);
            for (id, fill) in [("a", q.card), ("b", q.card), ("c", q.fill2)] {
                assert_eq!(
                    h.inspect(&format!("{key}-row-{id}")).unwrap().fill,
                    colour(fill),
                    "{family} row {id}"
                );
            }
        }
    }
}

#[test]
fn event_tape_and_default_table_keep_option1_viewport_without_ring() {
    for dark in [false, true] {
        for (family, key) in [("event-tape", "tape-table"), ("default-table", "default")] {
            let h = fixture(family, (400., 500.), dark);
            let viewport = h.inspect_parent(&format!("{key}-table")).unwrap();
            assert!(viewport.scroll_axes[0], "{family} horizontal scroll");
            if let Some(parent_key) = viewport.key.as_deref() {
                assert!(
                    h.shadows(parent_key).is_empty(),
                    "{family} viewport shadows"
                );
            }
            let viewport_key = format!("{key}-viewport");
            if h.inspect(&viewport_key).is_some() {
                assert!(
                    h.shadows(&viewport_key).is_empty(),
                    "{family} viewport key shadows"
                );
            }
        }
    }
}

#[test]
fn default_data_table_viewport_has_no_radius() {
    for dark in [false, true] {
        for size in [(800., 600.), (400., 500.)] {
            let h = fixture("default-table", size, dark);
            let viewport = h.inspect_parent("default-table").unwrap();
            assert_eq!(viewport.radius, 0.);
        }
    }
}
#[test]
fn quality_stepper_selected_label_ink() {
    for t in Theme::ALL {
        let h = Harness::new(
            t,
            |t, _| {
                Stepper::new(
                    "steps",
                    "Stages",
                    &[
                        StepItem::new("a", "First stage", StepStatus::Completed),
                        StepItem::new("b", "Current stage", StepStatus::Current),
                    ],
                    1,
                )
                .build(t)
            },
            (800., 600.),
            t.dark(),
        );
        let q = t.tone();
        assert_eq!(h.inspect("steps-b").unwrap().fill, colour(q.fill2));
        assert_eq!(h.a11y("steps-b").unwrap()["current"], "step");
        assert_eq!(
            h.inspect_text("Current stage").unwrap().text_color,
            Some(colour(if t.dark() { q.accent_text } else { q.text })),
            "{t:?}"
        );
        assert_eq!(
            h.inspect_text("First stage").unwrap().text_color,
            Some(colour(q.text))
        );
    }
}

#[test]
fn quality_tree_branch_selected_label_ink() {
    for t in Theme::ALL {
        let h = Harness::new(
            t,
            |t, _| {
                col()
                    .child(
                        TreeBranch::new("active", "Selected branch")
                            .selected(true)
                            .build(t),
                    )
                    .child(TreeBranch::new("other", "Other branch").build(t))
            },
            (800., 600.),
            t.dark(),
        );
        let q = t.tone();
        assert_eq!(h.inspect("active").unwrap().fill, colour(q.fill2));
        assert_eq!(
            h.inspect_text("Selected branch").unwrap().text_color,
            Some(colour(if t.dark() { q.accent_text } else { q.text })),
            "{t:?}"
        );
        assert_eq!(
            h.inspect_text("Other branch").unwrap().text_color,
            Some(colour(q.text))
        );
    }
}

#[test]
fn quality_tree_selected_label_ink() {
    for t in Theme::ALL {
        let h = Harness::new(
            t,
            |t, _| {
                Tree::new(
                    "tree",
                    "Folders",
                    &[
                        TreeNode::new("a", "Selected node"),
                        TreeNode::new("b", "Other node"),
                    ],
                )
                .selected(Some("a"))
                .build(t)
            },
            (800., 600.),
            t.dark(),
        );
        let q = t.tone();
        assert_eq!(h.inspect("tree-row-1-a").unwrap().fill, colour(q.fill2));
        assert_eq!(
            h.inspect_text("Selected node").unwrap().text_color,
            Some(colour(if t.dark() { q.accent_text } else { q.text })),
            "{t:?}"
        );
        assert_eq!(
            h.inspect_text("Other node").unwrap().text_color,
            Some(colour(q.text))
        );
    }
}

#[test]
fn quality_agenda_selected_day_and_count_ink() {
    for t in Theme::ALL {
        let h = Harness::new(
            t,
            |t, _| {
                let date = CivilDate::new(2024, 2, 29).unwrap();
                let events: Vec<_> = (0..30)
                    .map(|i| AgendaEvent::new(date, format!("e{i}"), format!("Event {i}")))
                    .collect();
                AgendaCalendar::new("agenda", date, &events)
                    .selected(Some(date))
                    .build(t)
            },
            (800., 600.),
            t.dark(),
        );
        let q = t.tone();
        assert_eq!(h.inspect("agenda-day-29").unwrap().fill, colour(q.fill2));
        let expected = Some(colour(if t.dark() { q.accent_text } else { q.text }));
        assert_eq!(
            h.inspect_text("29").unwrap().text_color,
            expected,
            "day {t:?}"
        );
        assert_eq!(
            h.inspect_text("30").unwrap().text_color,
            expected,
            "count {t:?}"
        );
        assert_eq!(
            h.inspect_text("28").unwrap().text_color,
            Some(colour(q.text))
        );
    }
}
