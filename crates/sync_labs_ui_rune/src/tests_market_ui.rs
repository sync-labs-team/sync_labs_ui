use super::*;
use crate::testing::{Harness, Key};
fn theme(cx: &Ctx) -> Theme {
    Theme::new(cx.system_dark, Accent::Blue)
}
fn bounds() -> WorkspaceRect {
    WorkspaceRect {
        x: 0.,
        y: 0.,
        w: 640.,
        h: 480.,
    }
}
fn layout() -> WorkspaceLayout {
    WorkspaceLayout {
        panels: vec![
            PanelFrame::new(
                "a",
                "First",
                WorkspaceRect {
                    x: 0.,
                    y: 0.,
                    w: 300.,
                    h: 240.,
                },
                vec![TabMeta::new("a1", "A1"), TabMeta::new("a2", "A2")],
            ),
            PanelFrame::new(
                "b",
                "Second",
                WorkspaceRect {
                    x: 310.,
                    y: 0.,
                    w: 300.,
                    h: 240.,
                },
                vec![TabMeta::new("b1", "B1")],
            ),
        ],
        active_panel: Some("a".into()),
        locked: false,
    }
}
#[test]
fn workspace_fitting_preserves_long_commands() {
    let mut state = layout();
    state.panels[1].label = "Arquivo compartilhado muito comprido".into();
    let h = Harness::new(
        state,
        |s, cx| {
            DockableWorkspace::new("ws", "Workspace", s)
                .bounds(bounds())
                .fit_toolbar(true)
                .on_layout_change(|s: &mut WorkspaceLayout, v, _| *s = v)
                .build(&theme(cx))
        },
        (760., 700.),
        false,
    );
    let label = h
        .inspect_text("Group Arquivo compartilhado muito comprido")
        .unwrap();
    assert!(
        !label.text_cut,
        "group command is truncated: {:?}",
        label.rect
    );
    let short = h.find("ws-lock").unwrap();
    let long = h.find("ws-group-b").unwrap();
    assert!(short.rect.w >= 32. && short.rect.w < 120.);
    assert!(long.rect.w > 120. && long.rect.h >= 32.);
    assert!(
        label.rect[0] >= long.rect.x
            && label.rect[0] + label.rect[2] <= long.rect.x + long.rect.w + 0.5
    );
}

#[test]
fn workspace_fitting_wraps_long_commands_at_narrow_width() {
    let phrase = "AgruparArquivoCompartilhadoMuitoCompridoSemEspacosParaConferirAQuebraDaPalavra";
    let h = Harness::new(
        layout(),
        |s, cx| {
            DockableWorkspace::new("ws", "Workspace", s)
                .bounds(bounds())
                .compact(true)
                .labels(WorkspaceLabels {
                    group: "AgruparArquivoCompartilhadoMuitoCompridoSemEspacosParaConferirAQuebraDaPalavra".into(),
                    ..Default::default()
                })
                .fit_toolbar(true)
                .on_layout_change(|s: &mut WorkspaceLayout, v, _| *s = v)
                .build(&theme(cx))
        },
        (360., 1000.),
        false,
    );
    let expected = format!("{phrase} Second");
    let label = h.inspect_text(&expected).unwrap();
    let button = h.find("ws-group-b").unwrap();
    assert!(!label.text_cut, "long command was truncated");
    assert_eq!(button.label, expected);
    assert!(
        button.rect.x >= -0.5 && button.rect.x + button.rect.w <= 360.5,
        "{:?}",
        button.rect
    );
    assert!(label.rect[2] <= button.rect.w + 0.5 && label.rect[3] <= button.rect.h + 0.5);
}

#[test]
fn workspace_custom_command_labels_and_keyboard() {
    let mut h = Harness::new(
        layout(),
        |s, cx| {
            DockableWorkspace::new("ws", "Workspace", s)
                .bounds(bounds())
                .labels(WorkspaceLabels {
                    lock: "Fixar".into(),
                    unlock: "Liberar".into(),
                    free: "Livre".into(),
                    dock_left: "À esquerda".into(),
                    dock_right: "À direita".into(),
                    dock_top: "No topo".into(),
                    dock_bottom: "Na base".into(),
                    maximize: "Maximizar".into(),
                    restore: "Restaurar painel".into(),
                    group: "Agrupar".into(),
                    ungroup: "Desagrupar".into(),
                    hide: "  ".into(),
                    close: "Fechar".into(),
                    ..Default::default()
                })
                .fit_toolbar(true)
                .on_layout_change(|s: &mut WorkspaceLayout, v, _| *s = v)
                .build(&theme(cx))
        },
        (760., 800.),
        false,
    );
    for (key, name) in [
        ("lock", "Fixar"),
        ("free", "Livre"),
        ("left", "À esquerda"),
        ("right", "À direita"),
        ("top", "No topo"),
        ("bottom", "Na base"),
        ("maximize", "Maximizar"),
        ("group-b", "Agrupar Second"),
        ("hide", "Hide"),
        ("close", "Fechar"),
        ("choose-b", "Second"),
    ] {
        let key = format!("ws-{key}");
        let node = h.a11y(&key).unwrap();
        assert_eq!(node["name"], name);
        assert_eq!(node["role"], "button");
        assert!(
            node["actions"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v == "click")
        );
        assert_eq!(h.find(&key).unwrap().label, name);
        assert!(h.inspect_text(name).is_some());
    }
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("ws-lock").unwrap().focused);
    h.key(Key::Space);
    h.frame(0.);
    assert!(h.state().locked);
    assert_eq!(h.find("ws-lock").unwrap().label, "Liberar");
    let disabled = h.a11y("ws-left").unwrap();
    assert!(
        disabled["states"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "disabled")
    );
    let before = h.state().clone();
    h.press("ws-left");
    assert_eq!(*h.state(), before);
    h.update(|_, tx| tx.focus("ws-lock"));
    h.frame(0.);
    h.key(Key::Enter);
    h.frame(0.);
    assert!(!h.state().locked);
    h.press("ws-maximize");
    assert!(h.state().panels[0].maximized);
    assert_eq!(h.find("ws-maximize").unwrap().label, "Restaurar painel");
    h.press("ws-maximize");
    assert!(!h.state().panels[0].maximized);
    h.press("ws-group-b");
    // Settle the preceding pressed button's animation before hitting the newly laid out action.
    h.frame(0.5);
    assert!(h.state().panels[0].group.is_some());
    assert_eq!(h.find("ws-ungroup").unwrap().label, "Desagrupar");
    h.press("ws-ungroup");
    assert!(h.state().panels[0].group.is_none());
    h.press("ws-hide");
    assert!(h.state().panels[0].hidden);
    h.press("ws-choose-a");
    assert!(!h.state().panels[0].hidden);
}

#[test]
fn workspace_presets_use_custom_labels_and_preserve_actions() {
    let mut h = Harness::new(
        (layout(), Vec::<PresetAction>::new(), Vec::<String>::new()),
        |s, cx| {
            let presets = [WorkspacePreset {
                id: "demo".into(),
                name: "Layout longo".into(),
                layout: s.0.clone(),
            }];
            DockableWorkspace::new("ws", "Workspace", &s.0)
                .bounds(bounds())
                .presets(&presets)
                .preset_name("New layout")
                .fit_toolbar(true)
                .labels(WorkspaceLabels {
                    save_preset: "Salvar arranjo".into(),
                    preview_preset: "Prévia".into(),
                    restore_preset: "Recuperar arranjo".into(),
                    delete_preset: "Excluir".into(),
                    close: "Fechar".into(),
                    ..Default::default()
                })
                .on_close(
                    |s: &mut (WorkspaceLayout, Vec<PresetAction>, Vec<String>), id, _| s.2.push(id),
                )
                .on_preset(
                    |s: &mut (WorkspaceLayout, Vec<PresetAction>, Vec<String>), a, _| s.1.push(a),
                )
                .build(&theme(cx))
        },
        (760., 900.),
        false,
    );
    for (key, name) in [
        ("preset-save", "Salvar arranjo"),
        ("preset-demo-preview", "Prévia Layout longo"),
        ("preset-demo-restore", "Recuperar arranjo Layout longo"),
        ("preset-demo-delete", "Excluir Layout longo"),
        ("close", "Fechar"),
    ] {
        let key = format!("ws-{key}");
        assert_eq!(h.a11y(&key).unwrap()["name"], name);
        h.press(&key);
    }
    assert_eq!(h.state().1.len(), 4);
    assert!(matches!(&h.state().1[0], PresetAction::Save { name, .. } if name == "New layout"));
    assert!(matches!(&h.state().1[1], PresetAction::Preview { id } if id == "demo"));
    assert!(matches!(&h.state().1[2], PresetAction::Restore { id } if id == "demo"));
    assert!(matches!(&h.state().1[3], PresetAction::Delete { id } if id == "demo"));
    assert_eq!(h.state().2, ["a"]);
}

#[test]
fn workspace_default_command_labels_and_geometry() {
    let h = Harness::new(
        layout(),
        |s, cx| {
            let preset = [WorkspacePreset {
                id: "demo".into(),
                name: "Arrange".into(),
                layout: s.clone(),
            }];
            let a = DockableWorkspace::new("ws", "Workspace", s)
                .bounds(bounds())
                .presets(&preset)
                .preset_name("Name")
                .on_preset(|_: &mut WorkspaceLayout, _, _| {});
            col().child(a.build(&theme(cx))).child(
                DockableWorkspace::new("explicit", "Workspace", s)
                    .bounds(bounds())
                    .labels(WorkspaceLabels::default())
                    .fit_toolbar(false)
                    .presets(&preset)
                    .preset_name("Name")
                    .on_preset(|_: &mut WorkspaceLayout, _, _| {})
                    .build(&theme(cx)),
            )
        },
        (760., 1700.),
        false,
    );
    for (key, name, width) in [
        ("lock", "Lock", 120.),
        ("free", "Free", 120.),
        ("left", "Dock left", 120.),
        ("right", "Dock right", 120.),
        ("top", "Dock top", 120.),
        ("bottom", "Dock bottom", 120.),
        ("maximize", "Maximize", 120.),
        ("group-b", "Group Second", 120.),
        ("hide", "Hide", 120.),
        ("close", "Close", 120.),
        ("preset-save", "Save preset", 130.),
        ("preset-demo-preview", "Preview Arrange", 168.),
        ("preset-demo-restore", "Restore Arrange", 168.),
        ("preset-demo-delete", "Delete Arrange", 168.),
    ] {
        let implicit = h.find(&format!("ws-{key}")).unwrap();
        let explicit = h.find(&format!("explicit-{key}")).unwrap();
        assert_eq!(implicit.label, name);
        assert_eq!(explicit.label, name);
        assert_eq!(implicit.rect.w, width);
        assert_eq!(implicit.rect.w, explicit.rect.w);
        assert_eq!(implicit.rect.h, explicit.rect.h);
    }
}
#[test]
fn workspace_keyboard_move_lock_and_focus() {
    let mut h = Harness::new(
        layout(),
        |s, cx| {
            DockableWorkspace::new("ws", "Workspace", s)
                .bounds(bounds())
                .content("a", "a1", text("Alpha"))
                .content("a", "a2", text("Beta"))
                .content("b", "b1", text("Gamma"))
                .on_layout_change(|s: &mut WorkspaceLayout, v, _| *s = v)
                .build(&theme(cx))
        },
        (760., 700.),
        false,
    );
    h.press("ws-panel-a-title");
    h.key(Key::Right);
    h.frame(0.);
    assert_eq!(h.state().panels[0].rect.x, 8.);
    h.press("ws-lock");
    assert!(h.state().locked);
    let before = h.state().clone();
    h.press("ws-panel-a-title");
    h.key(Key::Right);
    h.frame(0.);
    assert_eq!(*h.state(), before);
}
#[test]
fn workspace_cancelled_drag_does_not_commit() {
    let mut h = Harness::new(
        layout(),
        |s, cx| {
            DockableWorkspace::new("ws", "Workspace", s)
                .bounds(bounds())
                .on_layout_change(|s: &mut WorkspaceLayout, v, _| *s = v)
                .build(&theme(cx))
        },
        (760., 700.),
        false,
    );
    let r = h.find("ws-panel-a-title").unwrap().rect;
    h.pointer_down(r.x + 10., r.y + 10.);
    h.pointer_move(r.x + 80., r.y + 40.);
    h.frame(0.);
    h.key(Key::Escape);
    h.pointer_up(r.x + 80., r.y + 40.);
    h.frame(0.);
    assert_eq!(*h.state(), layout());
}
fn data() -> ChartData {
    ChartData {
        bars: vec![
            OhlcBar {
                id: "a".into(),
                time_label: "T1".into(),
                open: 2.,
                high: 4.,
                low: 1.,
                close: 3.,
                volume: Some(0.),
            },
            OhlcBar {
                id: "b".into(),
                time_label: "T2".into(),
                open: 2.,
                high: 0.,
                low: 1.,
                close: 3.,
                volume: None,
            },
            OhlcBar {
                id: "c".into(),
                time_label: "T3".into(),
                open: 3.,
                high: 5.,
                low: 2.,
                close: 4.,
                volume: Some(2.),
            },
        ],
        series: vec![],
    }
}
#[test]
fn series_window_crosshair_and_invalid_bar_explicit() {
    let mut h = Harness::new(
        (ChartWindow { start: 0, end: 2 }, None::<String>),
        |s, cx| {
            InteractiveSeriesChart::new("chart", "Series", &data())
                .viewport(s.0)
                .on_viewport(|s: &mut (ChartWindow, Option<String>), v, _| s.0 = v)
                .crosshair(s.1.as_deref())
                .on_crosshair(|s: &mut (ChartWindow, Option<String>), id, _| s.1 = Some(id))
                .build(&theme(cx))
        },
        (600., 600.),
        false,
    );
    assert!(h.find("chart-point-b").unwrap().label.contains("Sem dado"));
    h.press("chart-pan-right");
    assert_eq!(h.state().0, ChartWindow { start: 1, end: 3 });
    h.press("chart-point-c");
    assert_eq!(h.state().1.as_deref(), Some("c"));
}
fn malformed_series_data() -> ChartData {
    ChartData {
        bars: vec![],
        series: vec![
            SeriesPoint {
                id: String::new(),
                time_label: "Malformed".into(),
                value: Some(1.),
            },
            SeriesPoint {
                id: "invalid-0".into(),
                time_label: "Valid ID".into(),
                value: Some(2.),
            },
            SeriesPoint {
                id: "invalid-0".into(),
                time_label: "Duplicate".into(),
                value: Some(3.),
            },
        ],
    }
}

fn malformed_series_view(s: &(ChartWindow, Vec<String>), cx: &Ctx) -> Node {
    InteractiveSeriesChart::new("chart", "Series", &malformed_series_data())
        .mode(SupportedView::Line)
        .viewport(s.0)
        .crosshair(s.1.last().map(String::as_str))
        .on_crosshair(|s: &mut (ChartWindow, Vec<String>), id, _| s.1.push(id))
        .build(&theme(cx))
}

#[test]
fn series_invalid_synthetic_key_cannot_steal_valid_host_selection() {
    let mut h = Harness::new(
        (ChartWindow { start: 0, end: 3 }, Vec::new()),
        malformed_series_view,
        (600., 700.),
        false,
    );
    h.press("chart-point-invalid-0");
    assert_eq!(
        h.state().1.last().map(String::as_str),
        Some("invalid-0"),
        "valid host key selected malformed row"
    );
    assert!(h.find("chart-point-invalid-0").unwrap().focused);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().1, ["invalid-0", "invalid-0"]);
    assert_eq!(
        h.all()
            .iter()
            .filter(|e| e.key == "chart-point-invalid-0")
            .count(),
        1
    );
    assert_eq!(h.find("chart-invalid-point@0").unwrap().role, "listitem");
    assert_eq!(h.find("chart-invalid-point@2").unwrap().role, "listitem");
    assert!(
        h.a11y("chart-point-invalid-0").unwrap()["name"]
            .as_str()
            .unwrap()
            .contains("Valid ID")
    );
}

#[test]
fn series_duplicate_identity_stays_passive_when_original_is_outside_window() {
    let mut h = Harness::new(
        (ChartWindow { start: 2, end: 3 }, vec!["invalid-0".into()]),
        malformed_series_view,
        (600., 700.),
        false,
    );
    assert!(
        h.find("chart-point-invalid-0").is_none(),
        "duplicate became an actionable host ID after pan"
    );
    let invalid = h.find("chart-invalid-point@2").unwrap();
    assert_eq!(invalid.role, "listitem");
    assert!(invalid.label.contains("Duplicate"));
    h.press("chart-invalid-point@2");
    assert_eq!(h.state().1, ["invalid-0"]);
}
#[test]
fn series_volume_is_explicit_keyed_and_windowed_in_line_and_area() {
    let mut h = Harness::new(
        (
            SupportedView::Line,
            true,
            true,
            ChartWindow { start: 0, end: 8 },
        ),
        |s, cx| {
            let mut chart_data = data();
            chart_data.series = [
                ("a", "Zero", Some(9.)),
                ("b", "Explicit missing", Some(8.)),
                ("c", "Negative volume", Some(7.)),
                ("d", "Positive volume", None),
                ("e", "Invalid volume", Some(6.)),
                ("a", "Duplicate", Some(5.)),
                ("", "Malformed", Some(4.)),
                ("f", "Absent key", Some(3.)),
            ]
            .into_iter()
            .map(|(id, label, value)| SeriesPoint {
                id: id.into(),
                time_label: label.into(),
                value,
            })
            .collect();
            let provided = std::collections::HashMap::from([
                ("a".into(), Some(0.)),
                ("b".into(), None),
                ("c".into(), Some(-1.)),
                ("d".into(), Some(12.)),
                ("e".into(), Some(f64::NAN)),
                ("unmatched".into(), Some(9999.)),
            ]);
            let chart = InteractiveSeriesChart::new("chart", "Series", &chart_data)
                .mode(s.0)
                .volume(s.1)
                .viewport(s.3);
            let chart = if s.2 {
                chart.series_volume(&provided)
            } else {
                chart
            };
            chart.build(&theme(cx))
        },
        (760., 1350.),
        false,
    );
    let observations = [
        ("chart-point-a", "9; Volume 0"),
        ("chart-point-b", "8; Volume Sem dado"),
        ("chart-point-c", "7; Volume Sem dado"),
        ("chart-point-d", "Sem dado; Volume 12"),
        ("chart-point-e", "6; Volume Sem dado"),
        ("chart-invalid-point@5", "5; Volume Sem dado"),
        ("chart-invalid-point@6", "4; Volume Sem dado"),
        ("chart-point-f", "3; Volume Sem dado"),
    ];
    for mode in [SupportedView::Line, SupportedView::Area] {
        h.update(|s, _| s.0 = mode);
        h.frame(0.);
        assert_eq!(h.find("chart-volume").unwrap().rect.h, 64.);
        for (key, value) in observations {
            assert_eq!(h.a11y(key).unwrap()["value"], value, "{key}");
        }
        h.update(|s, _| s.1 = false);
        h.frame(0.);
        assert!(h.find("chart-volume").is_none());
        assert_eq!(h.a11y("chart-point-a").unwrap()["value"], "9; Volume 0");
        h.update(|s, _| {
            s.1 = true;
            s.2 = false;
        });
        h.frame(0.);
        assert!(h.find("chart-volume").is_none());
        assert_eq!(h.a11y("chart-point-c").unwrap()["value"], "7");
        h.update(|s, _| s.2 = true);
    }
    h.update(|s, _| s.3 = ChartWindow { start: 3, end: 8 });
    h.frame(0.);
    assert!(h.find("chart-volume").is_some());
    assert!(h.find("chart-point-a").is_none());
    assert_eq!(
        h.a11y("chart-point-d").unwrap()["value"],
        "Sem dado; Volume 12"
    );
    assert_eq!(
        h.a11y("chart-invalid-point@5").unwrap()["value"],
        "5; Volume Sem dado"
    );
    h.update(|s, _| s.3 = ChartWindow { start: 6, end: 8 });
    h.frame(0.);
    assert!(h.find("chart-volume").is_some());
    assert!(
        h.all()
            .iter()
            .any(|e| e.role == "status" && e.text == "Volume: Sem dados validos")
    );
    h.update(|s, _| {
        s.0 = SupportedView::Candles;
        s.3 = ChartWindow { start: 0, end: 3 };
    });
    h.frame(0.);
    assert!(h.find("chart-volume").is_some());
    assert!(
        h.a11y("chart-point-a").unwrap()["value"]
            .as_str()
            .unwrap()
            .contains("Volume 0")
    );
    assert!(
        h.a11y("chart-point-b").unwrap()["value"]
            .as_str()
            .unwrap()
            .contains("Volume Sem dado")
    );
    assert!(
        h.a11y("chart-point-c").unwrap()["value"]
            .as_str()
            .unwrap()
            .contains("Volume 2")
    );
    h.update(|s, _| s.1 = false);
    h.frame(0.);
    assert!(h.find("chart-volume").is_none());
    assert!(
        h.a11y("chart-point-c").unwrap()["value"]
            .as_str()
            .unwrap()
            .contains("Volume 2")
    );
}
#[test]
fn depth_and_tape_pick_and_status_are_host_owned() {
    let mut h = Harness::new(
        (None::<String>, false),
        |s, cx| {
            let t = theme(cx);
            col()
                .child(
                    DepthLadder::new(
                        "depth",
                        "Depth",
                        &[
                            DepthLevel::new("a", DepthSide::Left, "10", Some("0".into()))
                                .bar_fraction(Some(0.)),
                            DepthLevel::new("b", DepthSide::Right, "11", None),
                        ],
                    )
                    .freshness(Freshness::Stale)
                    .selected(s.0.as_deref())
                    .on_select(|s: &mut (Option<String>, bool), id, _| s.0 = Some(id))
                    .build(&t),
                )
                .child(
                    EventTape::new(
                        "tape",
                        "Tape",
                        &[EventItem::new("e", "T1", "Event", vec!["0".into()])],
                    )
                    .paused(s.1)
                    .on_pause(|s: &mut (Option<String>, bool), v, _| s.1 = v)
                    .build(&t),
                )
        },
        (900., 700.),
        false,
    );
    h.press("depth-table-row-a");
    assert_eq!(h.state().0.as_deref(), Some("a"));
    h.press("tape-pause");
    assert!(h.state().1);
    assert_eq!(h.state().0.as_deref(), Some("a"));
}
#[test]
fn quote_strip_exposes_zero_missing_and_stale() {
    let mut h = Harness::new(
        None::<String>,
        |s, cx| {
            QuoteStrip::new(
                "quotes",
                "Quotes",
                &[
                    QuoteItem::new("a", "Demo A", "Category")
                        .primary(Some("0".into()))
                        .freshness(Freshness::Stale),
                    QuoteItem::new("b", "Demo B", "Category").freshness(Freshness::Missing),
                ],
            )
            .selected(s.as_deref())
            .on_pick(|s: &mut Option<String>, id, _| *s = Some(id))
            .build(&theme(cx))
        },
        (360., 600.),
        false,
    );
    assert!(h.find("quotes-item-a").unwrap().label.contains("0"));
    assert!(h.find("quotes-item-b").unwrap().label.contains("Sem dado"));
    h.press("quotes-item-b");
    assert_eq!(h.state().as_deref(), Some("b"));
}

#[test]
fn workspace_overlap_active_panel_is_above_and_max_select_restores() {
    let mut state = layout();
    state.panels[1].rect = state.panels[0].rect;
    let mut h = Harness::new(
        state,
        |s, cx| {
            DockableWorkspace::new("ws", "Workspace", s)
                .bounds(bounds())
                .on_layout_change(|s: &mut WorkspaceLayout, v, _| *s = v)
                .build(&theme(cx))
        },
        (760., 700.),
        false,
    );
    h.press("ws-panel-a-title");
    assert_eq!(h.state().active_panel.as_deref(), Some("a"));
    h.press("ws-maximize");
    assert!(h.state().panels[0].maximized);
    h.press("ws-choose-b");
    assert_eq!(h.state().active_panel.as_deref(), Some("b"));
    assert!(!h.state().panels[0].maximized);
    h.press("ws-panel-b-title");
    assert_eq!(h.state().active_panel.as_deref(), Some("b"));
    let r = h.find("ws-panel-b-resize-bottom-right").unwrap().rect;
    assert!(r.w >= 24. && r.h >= 24.);
}

#[test]
fn series_text_layer_has_visible_anchor_and_invalid_geometry_is_named() {
    let h = Harness::new(
        (),
        move |_, cx| {
            InteractiveSeriesChart::new("chart", "Chart", &data())
                .layers(&[
                    ChartLayer {
                        id: "note".into(),
                        label: "Host note".into(),
                        kind: LayerKind::Text,
                        visible: true,
                        anchors: vec![[0.3, 0.4]],
                    },
                    ChartLayer {
                        id: "bad".into(),
                        label: "Incomplete line".into(),
                        kind: LayerKind::Line,
                        visible: true,
                        anchors: vec![[0., 0.]],
                    },
                ])
                .build(&theme(cx))
        },
        (600., 700.),
        false,
    );
    assert_eq!(h.find("chart-layer-text-note").unwrap().text, "Host note");
    assert!(
        h.find("chart-layer-bad")
            .unwrap()
            .label
            .contains("Geometria invalida")
    );
    assert!(h.find("chart-layer-text-bad").is_none());
}

#[test]
fn observation_status_defaults_missing_and_names_host_origin() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = theme(cx);
            col()
                .child(InteractiveSeriesChart::new("chart", "Chart", &data()).build(&t))
                .child(DepthLadder::new("depth", "Depth", &[]).build(&t))
                .child(
                    EventTape::new("tape", "Tape", &[])
                        .freshness(Freshness::Stale)
                        .origin(Some("Host B"), Some("T2"))
                        .build(&t),
                )
        },
        (900., 900.),
        false,
    );
    assert_eq!(h.find("chart-freshness-label").unwrap().text, "Ausente");
    assert_eq!(h.find("depth-status-label").unwrap().text, "Ausente");
    assert_eq!(h.find("tape-status-label").unwrap().text, "Atrasado");
    let tape = h.find("tape-status-source").unwrap().text;
    assert!(tape.contains("Host B") && tape.contains("T2"));
}

#[test]
fn observation_schema_is_explicit_and_stable_without_rows() {
    let extra = [Column::new("host-note", "Note")];
    let depth = depth_columns(&extra);
    let tape = event_columns(&extra);
    assert!(depth.iter().any(|c| c.id == "host-note"));
    assert!(tape.iter().any(|c| c.id == "host-note"));
    let h = Harness::new(
        false,
        |filled, cx| {
            let t = theme(cx);
            let extra = [Column::new("host-note", "Note")];
            let rows = [DepthLevel::new("a", DepthSide::Left, "0", None)
                .extras(vec!["A".into(), "unmapped".into()])];
            let events = [EventItem::new("a", "T", "Sample", vec![])];
            col()
                .child(
                    DepthLadder::new("depth", "Depth", if *filled { &rows } else { &[] })
                        .extra_columns(&extra)
                        .build(&t),
                )
                .child(
                    EventTape::new("tape", "Tape", if *filled { &events } else { &[] })
                        .extra_columns(&extra)
                        .build(&t),
                )
        },
        (900., 900.),
        false,
    );
    assert!(h.find("depth-table").is_some());
    assert!(h.find("tape-table").is_some());
}

#[test]
fn invalid_schema_rejects_all_rows_instead_of_shifting_extra_cells() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = theme(cx);
            col()
                .child(
                    DepthLadder::new(
                        "depth",
                        "Depth",
                        &[DepthLevel::new("d", DepthSide::Left, "0", None)
                            .extras(vec!["A".into(), "B".into()])],
                    )
                    .extra_columns(&[Column::new("side", "Reserved"), Column::new("note", "Note")])
                    .build(&t),
                )
                .child(
                    EventTape::new(
                        "tape",
                        "Tape",
                        &[EventItem::new(
                            "e",
                            "T",
                            "Sample",
                            vec!["0".into(), "A".into(), "B".into()],
                        )],
                    )
                    .extra_columns(&[
                        Column::new("status", "Reserved"),
                        Column::new("note", "Note"),
                    ])
                    .build(&t),
                )
        },
        (900., 900.),
        false,
    );
    assert_eq!(h.find("depth-table-state").unwrap().role, "alert");
    assert_eq!(h.find("tape-table-state").unwrap().role, "alert");
    assert!(h.find("depth-table-row-d").is_none());
    assert!(h.find("tape-table-row-e").is_none());
    assert_eq!(
        depth_columns(&[Column::new("side", "Reserved"), Column::new("note", "Note")]).len(),
        6
    );
    assert_eq!(
        event_columns(&[Column::new("", "Empty"), Column::new("note", "Note")]).len(),
        6
    );
}

#[test]
fn series_logarithmic_domain_preserves_raw_values_and_identity() {
    let mut h = Harness::new(
        (
            ValueScale::Logarithmic,
            ChartWindow { start: 0, end: 6 },
            None::<String>,
        ),
        |s, cx| {
            let vals = [Some(1.), Some(10.), Some(100.), Some(0.), Some(-1.), None];
            let data = ChartData {
                bars: vec![],
                series: vals
                    .into_iter()
                    .enumerate()
                    .map(|(i, value)| SeriesPoint {
                        id: i.to_string(),
                        time_label: format!("T{i}"),
                        value,
                    })
                    .collect(),
            };
            InteractiveSeriesChart::new("measurement", "Intensity", &data)
                .mode(SupportedView::Area)
                .value_scale(s.0)
                .viewport(s.1)
                .crosshair(s.2.as_deref())
                .on_crosshair(|s: &mut (ValueScale, ChartWindow, Option<String>), id, _| {
                    s.2 = Some(id)
                })
                .build(&theme(cx))
        },
        (600., 1000.),
        false,
    );
    assert!(h.find("measurement-point-3").unwrap().label.contains("0"));
    assert!(
        h.find("measurement-point-3")
            .unwrap()
            .label
            .contains("dominio logaritmico")
    );
    assert!(h.find("measurement-point-4").unwrap().label.contains("-1"));
    assert!(
        h.find("measurement-point-5")
            .unwrap()
            .label
            .contains("Sem dado")
    );
    h.press("measurement-point-3");
    assert_eq!(h.state().2.as_deref(), Some("3"));
}

#[test]
fn event_tape_option_one_table_fills_available_width() {
    let h = Harness::new(
        (),
        |_, cx| {
            EventTape::new(
                "event-style",
                "Events",
                &[EventItem::new("a", "09:30", "Sample", vec!["12".into()])],
            )
            .on_pick(|_: &mut (), _, _| {})
            .build(&theme(cx))
        },
        (900., 600.),
        false,
    );
    let table = h.inspect("event-style-table-table").unwrap();
    let header = h.inspect("event-style-table-header").unwrap();
    let viewport = h.inspect("event-style-table-viewport").unwrap();
    assert_eq!(
        viewport.border_color,
        Some(crate::theme::colour(
            Theme::new(false, Accent::Blue).tone().sep
        ))
    );
    assert_eq!(table.rect[2], header.rect[2]);
    let row = h.inspect("event-style-table-row-a").unwrap();
    assert!(table.rect[2] >= 890.);
    assert_eq!(table.rect[2], row.rect[2]);
    for column in ["time", "kind", "value-0", "status"] {
        let head = h
            .inspect(&format!("event-style-table-head-{column}"))
            .unwrap();
        let cell = h
            .inspect(&format!("event-style-table-cell-a-{column}"))
            .unwrap();
        assert_eq!(head.rect[0], cell.rect[0]);
        assert_eq!(head.rect[2], cell.rect[2]);
    }
    let event = h.inspect("event-style-table-cell-a-kind").unwrap();
    assert_eq!(
        event.text_color,
        Some(crate::theme::colour(
            Theme::new(false, Accent::Blue).tone().accent_text
        ))
    );
}

#[test]
fn event_tape_narrow_viewport_preserves_scrollable_columns() {
    let mut h = Harness::new(
        (),
        |_, cx| {
            EventTape::new(
                "narrow",
                "Events",
                &[EventItem::new("a", "09:30", "Sample", vec!["12".into()])],
            )
            .on_pick(|_: &mut (), _, _| {})
            .build(&theme(cx))
        },
        (320., 500.),
        false,
    );
    let table = h.inspect("narrow-table-table").unwrap();
    let viewport = h.inspect("narrow-table-viewport").unwrap();
    assert!(table.rect[2] >= 430.);
    assert!(viewport.rect[2] <= 320.);
    assert!(viewport.scroll_axes[0]);
    let before = h.inspect("narrow-table-cell-a-status").unwrap().rect[0];
    h.wheel_at(100., viewport.rect[1] + 20., -180., 0.);
    h.frame(0.25);
    assert!(h.inspect("narrow-table-cell-a-status").unwrap().rect[0] < before);
}

#[test]
fn quote_card_option_one_left_aligns_values_and_colors_change() {
    let h = Harness::new(
        (),
        |_, cx| {
            InstrumentCard::new(
                "quote-style",
                &QuoteItem::new("a", "Demo A", "Group")
                    .primary(Some("12".into()))
                    .secondary(Some("8".into()))
                    .change(Some("↑ +2".into()), Some(StatusKind::Success)),
            )
            .selected(true)
            .on_pick(|_: &mut (), _, _| {})
            .build(&theme(cx))
        },
        (360., 400.),
        false,
    );
    let primary = h.inspect("quote-style-primary").unwrap();
    let secondary = h.inspect("quote-style-secondary").unwrap();
    let change = h.inspect("quote-style-change").unwrap();
    assert_eq!(primary.rect[0], secondary.rect[0]);
    assert!(primary.rect[0] < 50.);
    assert_eq!(change.text.as_deref(), Some("↑ +2"));
    assert_eq!(
        change.text_color,
        Some(crate::theme::colour(
            Theme::new(false, Accent::Blue).tone().green_text
        ))
    );
}

#[test]
fn quote_direction_is_visible_and_spoken_without_requiring_color() {
    let h = Harness::new(
        (),
        |_, cx| {
            QuoteStrip::new(
                "direction",
                "Quotes",
                &[
                    QuoteItem::new("a", "A", "Sample")
                        .change(Some("1".into()), Some(StatusKind::Error)),
                    QuoteItem::new("b", "B", "Sample")
                        .change(Some("\u{2191} +2".into()), Some(StatusKind::Success)),
                ],
            )
            .build(&theme(cx))
        },
        (700., 400.),
        false,
    );
    let a = h.inspect("direction-item-a-change").unwrap();
    assert_eq!(a.text.as_deref(), Some("\u{2193} 1"));
    assert!(
        h.a11y("direction-item-a-change").unwrap()["value"]
            .as_str()
            .unwrap()
            .contains("Queda")
    );
    assert!(h.find("direction-item-a").unwrap().label.contains("Queda"));
    let b = h.inspect("direction-item-b-change").unwrap();
    assert_eq!(b.text.as_deref(), Some("\u{2191} +2"));
}

#[test]
fn workspace_missing_bounds_reports_geometry_loss_and_explicit_bounds_preserve_panel() {
    let large = WorkspaceLayout {
        panels: vec![PanelFrame::new(
            "a",
            "A",
            WorkspaceRect {
                x: 0.,
                y: 0.,
                w: 1800.,
                h: 900.,
            },
            vec![TabMeta::new("ta", "T")],
        )],
        active_panel: Some("a".into()),
        locked: false,
    };
    for (layout, explicit) in [
        (large.clone(), false),
        (large.clone(), true),
        (layout(), false),
    ] {
        let h = Harness::new(
            (layout.clone(), explicit),
            |(layout, explicit), cx| {
                let ws =
                    DockableWorkspace::new("ws", "Sensors", layout).content("a", "ta", text("A"));
                let ws = if *explicit {
                    ws.bounds(WorkspaceRect {
                        x: 0.,
                        y: 0.,
                        w: 1800.,
                        h: 900.,
                    })
                } else {
                    ws
                };
                ws.build(&theme(cx))
            },
            (1920., 1080.),
            false,
        );
        if layout == large && !explicit {
            let alert = h.a11y("ws-bounds-required").unwrap();
            assert_eq!(alert["role"], "alert");
            assert_eq!(
                h.find("ws-bounds-required").unwrap().text,
                "Os limites padrão de 900 × 480 alterariam a geometria do layout. Informe os limites reais do contêiner com .bounds(...)."
            );
            assert!(h.find("ws-panel-a").is_none());
        } else {
            let panel = h.find("ws-panel-a").unwrap().rect;
            assert_eq!(
                (panel.w, panel.h),
                (layout.panels[0].rect.w, layout.panels[0].rect.h)
            );
            assert!(h.find("ws-bounds-required").is_none());
        }
        assert_eq!(h.state().0, layout);
    }
}

#[test]
fn quote_strip_host_id_matching_child_suffix_has_unique_target() {
    let mut h = Harness::new(
        None::<String>,
        |s, cx| {
            QuoteStrip::new(
                "quotes",
                "Quotes",
                &[
                    QuoteItem::new("a", "Demo A", "Category").primary(Some("10".into())),
                    QuoteItem::new("a-primary", "Demo B", "Category").primary(Some("20".into())),
                    QuoteItem::new("a%2Dprimary", "Demo C", "Category").primary(Some("30".into())),
                ],
            )
            .selected(s.as_deref())
            .on_pick(|s: &mut Option<String>, id, _| *s = Some(id))
            .build(&theme(cx))
        },
        (640., 500.),
        false,
    );
    let elements = h.all();
    for (label, id, key) in [
        ("Demo A", "a", "quotes-item-a"),
        ("Demo B", "a-primary", "quotes-item-a%2Dprimary"),
        ("Demo C", "a%2Dprimary", "quotes-item-a%252Dprimary"),
    ] {
        let card = elements
            .iter()
            .find(|e| e.role == "button" && e.label.contains(label))
            .unwrap();
        assert_eq!(card.key, key);
        assert_eq!(
            elements.iter().filter(|e| e.key == key).count(),
            1,
            "ambiguous author key {key}"
        );
        h.press(key);
        assert_eq!(h.state().as_deref(), Some(id));
        assert!(
            h.a11y(key).unwrap()["name"]
                .as_str()
                .unwrap()
                .contains(label)
        );
        assert!(h.find(key).unwrap().focused);
    }
}
