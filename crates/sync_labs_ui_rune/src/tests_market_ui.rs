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
