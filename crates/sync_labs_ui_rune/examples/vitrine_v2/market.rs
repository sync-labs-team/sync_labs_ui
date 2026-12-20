//! Generic synthetic desktop station. It never reads live data.
use rune as r;
use std::collections::HashMap;
use sync_labs_ui_rune as ui;
use sync_labs_ui_tokens as tok;
use ui::*;
#[derive(Clone, Copy)]
struct SourceState {
    freshness: Freshness,
    empty: bool,
    source: &'static str,
    observed: &'static str,
}
pub(crate) struct State {
    scene: u8,
    bounds: WorkspaceRect,
    compact: bool,
    layout: WorkspaceLayout,
    preview: Option<WorkspaceLayout>,
    presets: Vec<WorkspacePreset>,
    preset_name: TextEdit,
    pending: Option<PresetAction>,
    next_preset: usize,
    windows: [ChartWindow; 2],
    cross: [Option<String>; 2],
    interval: [String; 2],
    modes: [SupportedView; 2],
    layers: [Vec<ChartLayer>; 2],
    sources: [SourceState; 5],
    depth_selected: Option<String>,
    depth_extra: Vec<Column>,
    tape_extra: Vec<Column>,
    depth_schema: Vec<Column>,
    tape_schema: Vec<Column>,
    depth_bars: bool,
    depth_applied: TablePresentation,
    depth_draft: TablePresentation,
    tape_selected: Option<String>,
    tape_applied: TablePresentation,
    tape_draft: TablePresentation,
    follow: bool,
    paused: bool,
    events: Vec<EventItem>,
    next_event: usize,
    quote: Option<String>,
    message: String,
}
fn bounds(w: f32, scene: u8) -> WorkspaceRect {
    WorkspaceRect {
        x: 0.,
        y: 0.,
        w,
        h: match scene {
            81 => 810.,
            76 => 420.,
            _ => 580.,
        },
    }
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> WorkspaceRect {
    WorkspaceRect { x, y, w, h }
}
fn initial_layout(scene: u8) -> WorkspaceLayout {
    let top = match scene {
        81 => 510.,
        76 => 205.,
        _ => 280.,
    };
    let lower_height = if scene == 76 { 207. } else { 292. };
    let bottom = top + 8.;
    WorkspaceLayout {
        panels: vec![
            PanelFrame::new(
                "a",
                "Panel A",
                rect(0., 0., 550., top),
                vec![
                    TabMeta::new("a-main", "Primary"),
                    TabMeta::new("a-note", "Notes"),
                ],
            ),
            PanelFrame::new(
                "b",
                "Panel B",
                rect(558., 0., 542., top),
                vec![TabMeta::new("b-main", "Primary")],
            ),
            PanelFrame::new(
                "depth",
                "Panel C",
                rect(0., bottom, 550., lower_height),
                vec![TabMeta::new("d-main", "Table")],
            ),
            PanelFrame::new(
                "tape",
                "Panel D",
                rect(558., bottom, 542., lower_height),
                vec![TabMeta::new("t-main", "Events")],
            ),
        ],
        active_panel: Some("a".into()),
        locked: false,
    }
}
fn layer() -> Vec<ChartLayer> {
    vec![
        ChartLayer {
            id: "marker".into(),
            label: "Reference".into(),
            kind: LayerKind::Horizontal,
            visible: true,
            anchors: vec![[0.2, 0.5]],
        },
        ChartLayer {
            id: "area".into(),
            label: "Region".into(),
            kind: LayerKind::Rect,
            visible: true,
            anchors: vec![[0.3, 0.2], [0.55, 0.7]],
        },
    ]
}
fn initial_events() -> Vec<EventItem> {
    vec![
        EventItem::new("e1", "09:10", "Sample A", vec!["0".into()]).status(EventStatus {
            label: "Observed".into(),
            kind: StatusKind::Success,
        }),
        EventItem::new("e2", "09:11", "Sample B", vec!["12".into()]),
        EventItem::new("e3", "09:12", "Sample C", vec![]),
    ]
}
const PRIMARY_SOURCES: [&str; 5] = [
    "Fixture chart A",
    "Fixture chart B",
    "Fixture depth",
    "Fixture tape",
    "Fixture quotes",
];
const PRIMARY_OBSERVED: [&str; 5] = ["T1", "T2", "T3", "T4", "T5"];
const ALTERNATE_SOURCES: [&str; 5] = [
    "Alternate chart A",
    "Alternate chart B",
    "Alternate depth",
    "Alternate tape",
    "Alternate quotes",
];
const ALTERNATE_OBSERVED: [&str; 5] = ["T11", "T12", "T13", "T14", "T15"];
impl State {
    #[cfg(test)]
    pub(crate) fn mode_for_test(&self, chart: usize) -> SupportedView {
        self.modes[chart]
    }

    pub(crate) fn new(scene: u8) -> Self {
        let mut layout = initial_layout(scene);
        if scene == 83 {
            layout.panels = vec![PanelFrame::new(
                "a",
                "Records",
                rect(0., 0., 420., 300.),
                vec![
                    TabMeta::new("a-main", "Records"),
                    TabMeta::new("a-note", "Notes"),
                ],
            )];
        }
        if scene == 82 {
            for (panel, label) in layout.panels.iter_mut().zip([
                "Principal",
                "Arquivo compartilhado muito comprido",
                "Detalhes de contexto",
                "Histórico de alterações",
            ]) {
                panel.label = label.into();
            }
        }
        // Retain the original demo preset; fit only the active layout to the initial
        // requested viewport, using the same validation as the measured-layout callback.
        let original = layout.clone();
        let mut initial_bounds = bounds(1100., scene);
        let mut compact = false;
        if matches!(scene, 76 | 81 | 82 | 83)
            && let Some(viewport_width) = crate::initial_vitrine_width()
        {
            let width = (viewport_width - 2. * tok::SPACE.m).max(180.);
            let fit = bounds(width, scene);
            if let Ok(fitted) = apply_layout_edit(&layout, WorkspaceEdit::FitBounds, fit) {
                initial_bounds = fit;
                compact = width < 700.;
                layout = fitted;
            }
        }
        let depth_extra = vec![Column::new("note", "Note")];
        let tape_extra = vec![Column::new("note", "Note")];
        let depth_schema = depth_columns(&depth_extra);
        let tape_schema = event_columns(&tape_extra);
        Self {
            scene,
            bounds: initial_bounds,
            compact,
            layout,
            preview: None,
            presets: vec![WorkspacePreset {
                id: "preset-demo".into(),
                name: if scene == 82 {
                    "Arranjo de demonstração compartilhado"
                } else {
                    "Demo layout"
                }
                .into(),
                layout: original,
            }],
            preset_name: TextEdit::new("My sample"),
            pending: None,
            next_preset: 0,
            windows: [ChartWindow { start: 0, end: 5 }; 2],
            cross: [None, None],
            interval: ["demo-a".into(), "demo-a".into()],
            modes: [
                if scene == 77 {
                    SupportedView::Line
                } else {
                    SupportedView::Candles
                },
                SupportedView::Line,
            ],
            layers: [layer(), layer()],
            sources: std::array::from_fn(|i| SourceState {
                freshness: Freshness::Current,
                empty: false,
                source: PRIMARY_SOURCES[i],
                observed: PRIMARY_OBSERVED[i],
            }),
            depth_selected: None,
            depth_extra,
            tape_extra,
            depth_schema,
            tape_schema,
            depth_bars: true,
            depth_applied: TablePresentation::default(),
            depth_draft: TablePresentation::default(),
            tape_selected: None,
            tape_applied: TablePresentation::default(),
            tape_draft: TablePresentation::default(),
            follow: false,
            paused: false,
            events: initial_events(),
            next_event: 4,
            quote: (scene == 80).then(|| "a".into()),
            message: String::new(),
        }
    }
    fn toggle_origin(&mut self, index: usize) {
        let origin = &mut self.sources[index];
        if origin.source == PRIMARY_SOURCES[index] {
            origin.source = ALTERNATE_SOURCES[index];
            origin.observed = ALTERNATE_OBSERVED[index];
        } else {
            origin.source = PRIMARY_SOURCES[index];
            origin.observed = PRIMARY_OBSERVED[index];
        }
    }
    fn append_event(&mut self) {
        if self.paused {
            return;
        }
        let n = self.next_event;
        self.next_event = self.next_event.saturating_add(1);
        let id = format!("e{n}");
        self.events.push(EventItem::new(
            id.clone(),
            format!("T{n}"),
            "Sample event",
            vec![n.to_string(), "Synthetic".into()],
        ));
        if self.follow {
            self.tape_selected = Some(id);
        }
    }
}
fn caption(t: &Theme, s: impl Into<String>) -> Node {
    text(s)
        .style(tok::TYPE.callout)
        .color(t.tone().text2)
        .wrap()
}
fn action(
    t: &Theme,
    key: impl Into<String>,
    label: impl Into<String>,
    f: impl Fn(&mut State, &mut Tx<'_>) + 'static,
) -> Node {
    Button::row(key, label)
        .on_press(move |s: &mut super::State, tx| f(&mut s.market, tx))
        .build(t)
        .w(176.)
}
fn host_data(i: usize, empty: bool) -> ChartData {
    if empty {
        return ChartData::default();
    }
    let mut bars = vec![];
    let mut series = vec![];
    for n in 0..8 {
        let base = 10. + i as f64 * 5. + n as f64 * 1.2;
        bars.push(OhlcBar {
            id: format!("{i}-{n}"),
            time_label: format!("T{n}"),
            open: base,
            low: base - 1.,
            high: if n == 2 { base - 2. } else { base + 3. },
            close: base + if n % 2 == 0 { 1. } else { -0.5 },
            volume: match n {
                0 => Some(0.),
                2 => None,
                _ => Some((n * 3) as f64),
            },
        });
        series.push(SeriesPoint {
            id: format!("{i}-{n}"),
            time_label: format!("T{n}"),
            value: if n == 2 { None } else { Some(base) },
        });
    }
    ChartData { bars, series }
}
fn chart_view(s: &State, i: usize, t: &Theme) -> Node {
    let data = host_data(i, s.sources[i].empty);
    let intervals = [
        IntervalOption::new("demo-a", "Interval A"),
        IntervalOption::new("demo-b", "Interval B"),
    ];
    let key = format!("chart-{i}");
    // The host provides a separate keyed volume dataset for the selected chart.
    // The synthetic station and other examples keep their existing volume contract.
    let series_volume: Option<HashMap<String, Option<f64>>> = (s.scene == 77).then(|| {
        if s.sources[i].empty {
            HashMap::new()
        } else {
            (0..8)
                .map(|n| {
                    let volume = match n {
                        0 => Some(0.),
                        2 => None,
                        4 => Some(-1.),
                        _ => Some((n * 4) as f64),
                    };
                    (format!("{i}-{n}"), volume)
                })
                .collect()
        }
    });
    let chart = InteractiveSeriesChart::new(key, format!("Series {i}"), &data);
    let chart = if let Some(volume) = &series_volume {
        chart.series_volume(volume)
    } else {
        chart
    };
    let controls = row()
        .w_full()
        .wrap_children()
        .gap(tok::SPACE.xs)
        .child(action(
            t,
            format!("chart-mode-{i}"),
            "Change view",
            move |s, _| {
                s.modes[i] = match s.modes[i] {
                    SupportedView::Candles => SupportedView::Line,
                    SupportedView::Line => SupportedView::Area,
                    SupportedView::Area => SupportedView::Candles,
                }
            },
        ));
    col()
        .w_full()
        .gap(tok::SPACE.s)
        .child(
            chart
                .mode(s.modes[i])
                .viewport(s.windows[i])
                .intervals(&intervals)
                .selected_interval(Some(&s.interval[i]))
                .crosshair(s.cross[i].as_deref())
                .layers(&s.layers[i])
                .freshness(s.sources[i].freshness)
                .origin(Some(s.sources[i].source), Some(s.sources[i].observed))
                .on_viewport(move |root: &mut super::State, w, _| {
                    let s = &mut root.market;
                    s.windows[i] = w
                })
                .on_crosshair(move |root: &mut super::State, id, _| {
                    let s = &mut root.market;
                    s.cross[i] = Some(id)
                })
                .on_interval(move |root: &mut super::State, id, _| {
                    let s = &mut root.market;
                    s.interval[i] = id
                })
                .on_layer_edit(move |root: &mut super::State, edit, _| {
                    let s = &mut root.market;
                    match edit {
                        LayerEdit::Visibility { id, visible } => {
                            if let Some(l) = s.layers[i].iter_mut().find(|l| l.id == id) {
                                l.visible = visible
                            }
                        }
                        LayerEdit::Anchors { id, anchors } => {
                            if let Some(l) = s.layers[i].iter_mut().find(|l| l.id == id)
                                && valid_layer_anchors(l.kind, &anchors)
                            {
                                l.anchors = anchors
                            }
                        }
                    }
                })
                .build(t),
        )
        .child(controls)
        .child(source_controls(t, i))
}
fn depth_levels(empty: bool) -> Vec<DepthLevel> {
    if empty {
        vec![]
    } else {
        vec![
            DepthLevel::new("l1", DepthSide::Left, "10", Some("0".into()))
                .bar_fraction(Some(0.))
                .extras(vec!["Synthetic".into()]),
            DepthLevel::new("l2", DepthSide::Left, "11", Some("20".into())).bar_fraction(Some(0.8)),
            DepthLevel::new("r1", DepthSide::Right, "12", None).bar_fraction(None),
            DepthLevel::new("r2", DepthSide::Right, "13", Some("8".into())).bar_fraction(Some(0.4)),
        ]
    }
}
fn edit_presentation(
    applied: &mut TablePresentation,
    draft: &mut TablePresentation,
    edit: PresentationEdit,
    columns: &[Column],
) -> bool {
    let schema = columns.iter().map(Column::spec).collect::<Vec<_>>();
    match edit {
        PresentationEdit::Apply => {
            if let Ok(v) = draft.validated(&schema) {
                *applied = v.clone();
                *draft = v;
                true
            } else {
                false
            }
        }
        PresentationEdit::Cancel => {
            *draft = applied.clone();
            true
        }
        other => {
            if let Ok(v) = draft.clone().edited(other, &schema) {
                *draft = v;
                true
            } else {
                false
            }
        }
    }
}
fn depth_view(s: &State, t: &Theme) -> Node {
    let levels = depth_levels(s.sources[2].empty);
    col()
        .w_full()
        .gap(tok::SPACE.s)
        .child(source_controls(t, 2))
        .child(action(
            t,
            "depth-bars",
            if s.depth_bars {
                "Hide bars"
            } else {
                "Show bars"
            },
            |s, _| s.depth_bars = !s.depth_bars,
        ))
        .child(
            DepthLadder::new("depth", "Depth samples", &levels)
                .extra_columns(&s.depth_extra)
                .center(Some(CenterLabel {
                    label: "Reference".into(),
                    value: (!s.sources[2].empty).then(|| "0".into()),
                }))
                .bars(s.depth_bars)
                .freshness(s.sources[2].freshness)
                .origin(Some(s.sources[2].source), Some(s.sources[2].observed))
                .presentation(&s.depth_draft)
                .selected(s.depth_selected.as_deref())
                .on_select(|root: &mut super::State, id, _| {
                    let s = &mut root.market;
                    s.depth_selected = Some(id)
                })
                .on_presentation(|root: &mut super::State, edit, _| {
                    let s = &mut root.market;
                    let columns = &s.depth_schema;
                    if !edit_presentation(&mut s.depth_applied, &mut s.depth_draft, edit, columns) {
                        s.message = "Invalid table edit".into();
                    }
                })
                .build(t),
        )
}
fn tape_view(s: &State, t: &Theme) -> Node {
    let events = if s.sources[3].empty {
        &[][..]
    } else {
        &s.events
    };
    let append = Button::row("tape-append", "Append synthetic event")
        .disabled(s.paused)
        .on_press(|root: &mut super::State, _| {
            let s = &mut root.market;
            s.append_event()
        })
        .build(t)
        .w(210.);
    col()
        .w_full()
        .gap(tok::SPACE.s)
        .child(source_controls(t, 3))
        .child(
            row()
                .w_full()
                .wrap_children()
                .gap(tok::SPACE.s)
                .child(append)
                .child(
                    action(t, "tape-remove", "Remove selected event", |s, tx| {
                        if let Some(id) = s.tape_selected.take() {
                            s.events.retain(|e| e.id != id);
                            s.tape_selected = s.events.first().map(|e| e.id.clone());
                            if let Some(id) = &s.tape_selected {
                                tx.focus_when_shown(&format!("tape-table-row-{id}"))
                            } else {
                                tx.focus("tape-append")
                            }
                        }
                    })
                    .w(210.),
                ),
        )
        .child(
            EventTape::new("tape", "Event samples", events)
                .extra_columns(&s.tape_extra)
                .freshness(s.sources[3].freshness)
                .origin(Some(s.sources[3].source), Some(s.sources[3].observed))
                .presentation(&s.tape_draft)
                .selected(s.tape_selected.as_deref())
                .follow_latest(s.follow)
                .paused(s.paused)
                .on_follow(|root: &mut super::State, on, _| {
                    let s = &mut root.market;
                    s.follow = on
                })
                .on_pause(|root: &mut super::State, on, _| {
                    let s = &mut root.market;
                    s.paused = on
                })
                .on_pick(|root: &mut super::State, id, _| {
                    let s = &mut root.market;
                    s.tape_selected = Some(id)
                })
                .on_presentation(|root: &mut super::State, edit, _| {
                    let s = &mut root.market;
                    let columns = &s.tape_schema;
                    if !edit_presentation(&mut s.tape_applied, &mut s.tape_draft, edit, columns) {
                        s.message = "Invalid table edit".into();
                    }
                })
                .build(t),
        )
}
fn quotes(s: &State, t: &Theme) -> Node {
    let items = [
        QuoteItem::new("a", "Demo A", "Grupo 1")
            .primary(Some("12".into()))
            .change(
                Some("\u{2191} +2 unidades".into()),
                Some(StatusKind::Success),
            )
            .origin(
                Some(s.sources[4].source.into()),
                Some(s.sources[4].observed.into()),
            )
            .freshness(s.sources[4].freshness),
        QuoteItem::new("b", "Demo B", "Grupo 2")
            .primary(Some("8".into()))
            .change(
                Some("\u{2193} \u{2212}1 unidade".into()),
                Some(StatusKind::Error),
            )
            .origin(
                Some(s.sources[4].source.into()),
                Some(s.sources[4].observed.into()),
            )
            .freshness(Freshness::Current),
        QuoteItem::new("c", "Demo C", "Grupo 1")
            .primary(Some("0".into()))
            .change(Some("Sem mudan\u{e7}a".into()), Some(StatusKind::Neutral))
            .origin(
                Some(s.sources[4].source.into()),
                Some(s.sources[4].observed.into()),
            )
            .freshness(Freshness::Current),
        QuoteItem::new("d", "Demo D", "Grupo 3")
            .origin(
                Some(s.sources[4].source.into()),
                Some(s.sources[4].observed.into()),
            )
            .freshness(Freshness::Missing),
    ];
    col()
        .w_full()
        .child(source_controls(t, 4))
        .child(
            StatusPill::new(
                "quote-source",
                "Context source",
                s.sources[4].freshness.kind(),
            )
            .freshness(s.sources[4].freshness)
            .origin(s.sources[4].source, s.sources[4].observed)
            .build(t),
        )
        .child(
            QuoteStrip::new(
                "quote",
                "Contexts",
                if s.sources[4].empty { &[] } else { &items },
            )
            .selected(s.quote.as_deref())
            .on_pick(|root: &mut super::State, id, _| {
                let s = &mut root.market;
                s.quote = Some(id)
            })
            .build(t),
        )
}
fn bounded_workspace(s: &State, t: &Theme) -> Node {
    DockableWorkspace::new("ws", "Workspace", &s.layout)
        .bounds(s.bounds)
        .bounded_content(
            "a",
            "a-main",
            col()
                .h_full()
                .w_full()
                .child(caption(t, "Records - 24 synthetic rows").h(24.))
                .child(
                    col()
                        .key("records-viewport")
                        .grow(1.)
                        .scroll_y()
                        .children((0..24).map(|i| caption(t, format!("Record {i:02}")).h(24.))),
                ),
        )
        .content("a", "a-note", caption(t, "Natural-height notes"))
        .on_layout_change(|root: &mut super::State, new, _| root.market.layout = new)
        .build(t)
}
fn workspace_view(s: &State, t: &Theme, integrated: bool) -> Node {
    let mut workspace = DockableWorkspace::new("ws", "Workspace", &s.layout)
        .bounds(s.bounds)
        .compact(s.compact)
        .fit_toolbar(s.scene == 76)
        .preview(s.preview.as_ref())
        .presets(&s.presets)
        .preset_name(s.preset_name.text())
        .on_layout_change(|root: &mut super::State, new, _| {
            let s = &mut root.market;
            s.layout = new
        })
        .on_layout_preview(|root: &mut super::State, v, _| {
            let s = &mut root.market;
            s.preview = v
        })
        .on_focus(|root: &mut super::State, id, _| {
            let s = &mut root.market;
            if s.layout.active_panel.as_ref() != Some(&id)
                && let Ok(new) = apply_layout_edit(
                    &s.layout,
                    WorkspaceEdit::SelectPanel { panel: id },
                    s.bounds,
                )
            {
                s.layout = new;
            }
        })
        .on_preset(|root: &mut super::State, action, _| {
            let s = &mut root.market;
            match action {
                PresetAction::Save { name, layout } => {
                    s.next_preset = s.next_preset.saturating_add(1);
                    let preset = WorkspacePreset {
                        id: format!("p{}", s.next_preset),
                        name,
                        layout,
                    };
                    if validate_preset(&preset, s.bounds).is_ok() {
                        s.presets.push(preset);
                        s.message = "Preset saved in memory".into()
                    } else {
                        s.message = "Invalid preset".into()
                    }
                }
                PresetAction::Preview { id } => {
                    if let Some(p) = s.presets.iter().find(|p| p.id == id)
                        && validate_preset(p, s.bounds).is_ok()
                    {
                        s.preview = Some(p.layout.clone())
                    } else {
                        s.message = "Invalid preset".into()
                    }
                }
                action => s.pending = Some(action),
            }
        });
    if s.scene == 82 {
        workspace = workspace
            .labels(WorkspaceLabels {
                lock: "Bloquear".into(),
                unlock: "Desbloquear".into(),
                free: "Livre".into(),
                dock_left: "À esquerda".into(),
                dock_right: "À direita".into(),
                dock_top: "No topo".into(),
                dock_bottom: "Na base".into(),
                maximize: "Ampliar".into(),
                restore: "Restaurar painel".into(),
                ungroup: "Desagrupar".into(),
                group: "Agrupar".into(),
                hide: "Ocultar".into(),
                close: "Fechar".into(),
                save_preset: "Salvar arranjo".into(),
                preview_preset: "Prévia".into(),
                restore_preset: "Recuperar".into(),
                delete_preset: "Excluir".into(),
            })
            .fit_toolbar(true);
    }
    workspace = workspace
        .content(
            "a",
            "a-main",
            if integrated {
                chart_view(s, 0, t)
            } else {
                caption(t, "Panel A - fictional content")
            },
        )
        .content("a", "a-note", caption(t, "Second tab - no persisted data"))
        .content(
            "b",
            "b-main",
            if integrated {
                chart_view(s, 1, t)
            } else {
                caption(t, "Panel B - independent content")
            },
        )
        .content(
            "depth",
            "d-main",
            if integrated {
                depth_view(s, t)
            } else {
                caption(t, "Panel C - table placeholder")
            },
        )
        .content(
            "tape",
            "t-main",
            if integrated {
                tape_view(s, t)
            } else {
                caption(t, "Panel D - event placeholder")
            },
        );
    col()
        .w_full()
        .gap(tok::SPACE.s)
        .child(
            row()
                .w_full()
                .wrap_children()
                .gap(tok::SPACE.s)
                .child(
                    TextField::new("preset-name", &s.preset_name, false)
                        .label("Preset name")
                        .on_edit(|root: &mut super::State| &mut root.market.preset_name)
                        .build(t)
                        .w(300.),
                )
                .child(
                    action(t, "clear-preview", "Cancel preview", |s, _| {
                        s.preview = None
                    })
                    .border(1., t.tone().sep)
                    .fill(t.tone().card),
                ),
        )
        .child(workspace.build(t))
}
fn pending_apply(s: &mut State, tx: &mut Tx<'_>) {
    if let Some(action) = s.pending.take() {
        match action {
            PresetAction::Restore { id } => {
                if !s.layout.locked
                    && let Some(p) = s.presets.iter().find(|p| p.id == id)
                    && validate_preset(p, s.bounds).is_ok()
                {
                    s.layout = p.layout.clone();
                    s.preview = None;
                    s.message = "Restored sample layout".into()
                } else {
                    s.message = "Invalid or locked restore".into()
                }
            }
            PresetAction::Delete { id } => {
                s.presets.retain(|p| p.id != id);
                s.preview = None;
                s.message = "Deleted sample preset".into()
            }
            _ => {}
        }
    }
    tx.focus("ws-lock");
}
fn source_controls(t: &Theme, i: usize) -> Node {
    row()
        .w_full()
        .wrap_children()
        .gap(tok::SPACE.s)
        .child(action(
            t,
            format!("freshness-{i}"),
            "Cycle freshness",
            move |s, _| {
                s.sources[i].freshness = match s.sources[i].freshness {
                    Freshness::Current => Freshness::Stale,
                    Freshness::Stale => Freshness::Loading,
                    Freshness::Loading => Freshness::Offline,
                    Freshness::Offline => Freshness::Error,
                    Freshness::Error => Freshness::Missing,
                    Freshness::Missing => Freshness::Current,
                }
            },
        ))
        .child(action(
            t,
            format!("empty-{i}"),
            "Toggle empty dataset",
            move |s, _| s.sources[i].empty = !s.sources[i].empty,
        ))
        .child(action(
            t,
            format!("origin-{i}"),
            "Switch source and time",
            move |s, _| s.toggle_origin(i),
        ))
}
fn screen(s: &State, cx: &Ctx) -> Node {
    let t = Theme::new(cx.system_dark, Accent::Blue);
    let q = t.tone();
    let title = match s.scene {
        76 => "Dockable workspace",
        77 => "Interactive series",
        78 => "Depth ladder",
        79 => "Event tape",
        80 => "Quote strip",
        82 => "Workspace command labels",
        83 => "Workspace bounded content",
        _ => "Synthetic station",
    };
    let content = match s.scene {
        76 | 82 => workspace_view(s, &t, false),
        83 => bounded_workspace(s, &t),
        77 => chart_view(s, 0, &t),
        78 => depth_view(s, &t),
        79 => tape_view(s, &t),
        80 => quotes(s, &t),
        _ => col()
            .w_full()
            .gap(tok::SPACE.m)
            .child(quotes(s, &t))
            .child(workspace_view(s, &t, true)),
    };
    let mut body = col()
        .w_full()
        .gap(tok::SPACE.m)
        .child(
            text(title)
                .role(Role::Heading)
                .style(tok::TYPE.large_title)
                .color(q.text),
        )
        .child(caption(
            &t,
            "Sync Labs UI - synthetic local data only - provisional candidate",
        ))
        .child(content)
        .child(caption(&t, s.message.clone()));
    if matches!(s.scene, 76 | 81 | 82 | 83) {
        body = body.on_layout(|root: &mut super::State, rect| {
            let s = &mut root.market;
            if rect.w > 0. {
                let width = rect.w.max(180.);
                let compact = rect.w < 700.;
                if (width - s.bounds.w).abs() > 1. || compact != s.compact {
                    let b = bounds(width, s.scene);
                    if let Ok(layout) = apply_layout_edit(&s.layout, WorkspaceEdit::FitBounds, b) {
                        s.bounds = b;
                        s.layout = layout;
                        s.compact = compact;
                        s.preview = None;
                    }
                }
            }
        })
    }
    let base = col()
        .w_full()
        .h_full()
        .fill(q.page)
        .pad(tok::SPACE.m)
        .child(col().w_full().grow(1.).shrink().scroll_y().child(body));
    let mut layer = vec![];
    if let Some(action) = &s.pending {
        let (id, suffix, label) = match action {
            PresetAction::Restore { id } => (id.as_str(), "restore", "Restore selected preset?"),
            PresetAction::Delete { id } => (id.as_str(), "delete", "Delete selected preset?"),
            _ => ("", "", "Confirm"),
        };
        Dialog::new("preset-confirm", label)
            .opener(format!("ws-preset-{id}-{suffix}"))
            .body(caption(
                &t,
                "Local sample layout only. No files or external effect.",
            ))
            .footer(
                row()
                    .w_full()
                    .wrap_children()
                    .gap(tok::SPACE.s)
                    .child(
                        Button::row("preset-cancel", "Cancel")
                            .on_press(|root: &mut super::State, tx| {
                                let s = &mut root.market;
                                s.pending = None;
                                tx.focus("ws-lock")
                            })
                            .build(&t),
                    )
                    .child(
                        Button::row("preset-apply", "Confirm")
                            .on_press(|s: &mut super::State, tx| pending_apply(&mut s.market, tx))
                            .build(&t),
                    ),
            )
            .on_close(|root: &mut super::State, _| {
                let s = &mut root.market;
                s.pending = None
            })
            .build(&t, &mut layer)
    }
    ui::root(base, layer)
}
pub(crate) fn view(s: &super::State, cx: &mut r::Cx<super::State>) -> r::El {
    let s = &s.market;
    ui::bridge::el(screen(s, &ui::bridge::ctx(cx)))
}

#[cfg(test)]
mod scene_tests {
    use super::*;
    #[test]
    fn workspace_demo_uses_reference_canvas_height_with_all_four_panels() {
        let s = State::new(76);
        assert_eq!(s.bounds.h, 420.);
        assert_eq!(s.layout.panels.len(), 4);
        assert!(
            s.layout
                .panels
                .iter()
                .all(|p| p.rect.y + p.rect.h <= s.bounds.h)
        );
        assert_eq!(State::new(81).bounds.h, 810.);
        assert_eq!(State::new(82).bounds.h, 580.);
    }

    #[test]
    fn series_scene_opens_in_line_and_station_keeps_candles() {
        let series = State::new(77);
        assert_eq!(
            [series.mode_for_test(0), series.mode_for_test(1)],
            [SupportedView::Line, SupportedView::Line]
        );
        assert_eq!(
            State::new(81).modes,
            [SupportedView::Candles, SupportedView::Line]
        );
    }
    #[test]
    fn source_control_changes_only_target_pane_metadata() {
        let mut s = State::new(81);
        s.sources[2].freshness = Freshness::Stale;
        s.sources[2].empty = true;
        let initial = s.sources.map(|v| (v.source, v.observed));
        for i in 0..5 {
            s.toggle_origin(i);
            for (j, before) in initial.iter().enumerate() {
                let actual = (s.sources[j].source, s.sources[j].observed);
                if i == j {
                    assert_ne!(actual.0, before.0);
                    assert_ne!(actual.1, before.1);
                } else {
                    assert_eq!(actual, *before);
                }
            }
            assert_eq!(s.sources[2].freshness, Freshness::Stale);
            assert!(s.sources[2].empty);
            s.toggle_origin(i);
            assert_eq!((s.sources[i].source, s.sources[i].observed), initial[i]);
        }
    }
    #[test]
    fn station_sources_and_follow_are_independent() {
        let mut s = State::new(81);
        s.sources[0].empty = true;
        s.sources[2].freshness = Freshness::Offline;
        assert!(!s.sources[1].empty && !s.sources[3].empty);
        assert_ne!(s.sources[0].source, s.sources[1].source);
        assert_ne!(s.sources[2].freshness, s.sources[3].freshness);
        s.windows[0].start = 1;
        assert_eq!(s.windows[1].start, 0);
        s.tape_selected = Some("e1".into());
        s.append_event();
        assert_eq!(s.tape_selected.as_deref(), Some("e1"));
        s.follow = true;
        s.append_event();
        assert_eq!(s.tape_selected, s.events.last().map(|e| e.id.clone()));
        s.paused = true;
        let n = s.events.len();
        s.append_event();
        assert_eq!(s.events.len(), n);
        assert!(s.follow);
        assert!(edit_presentation(
            &mut s.tape_applied,
            &mut s.tape_draft,
            PresentationEdit::Density(Density::Compact),
            &s.tape_schema
        ));
        assert_eq!(s.depth_draft.density, Density::Comfortable);
        assert!(s.paused && s.follow);
        assert!(edit_presentation(
            &mut s.tape_applied,
            &mut s.tape_draft,
            PresentationEdit::Visibility("note".into(), false),
            &s.tape_schema
        ));
        s.sources[3].empty = true;
        assert!(edit_presentation(
            &mut s.tape_applied,
            &mut s.tape_draft,
            PresentationEdit::Apply,
            &s.tape_schema
        ));
        assert!(
            s.tape_applied
                .columns
                .iter()
                .any(|v| v.id == "note" && !v.visible)
        );
        s.sources[3].empty = false;
        assert_eq!(s.tape_applied, s.tape_draft);
    }
}

impl Default for State {
    fn default() -> Self {
        Self::new(81)
    }
}
