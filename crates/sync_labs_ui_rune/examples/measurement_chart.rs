//! Synthetic measurement chart: host owns scale, viewport and selection.
use rune as r;
use sync_labs_ui_rune as ui;
use ui::*;

struct State {
    scale: usize,
    mode: usize,
    window: ChartWindow,
    crosshair: Option<String>,
    gesture: PlotGestureState,
    tool: usize,
    draft: Option<ChartLayer>,
    annotation: Option<ChartLayer>,
    coordinates: [i64; 4],
    status: &'static str,
}

fn fixture() -> ChartData {
    let measurements = [
        Some(1.),
        Some(10.),
        Some(100.),
        Some(0.),
        Some(-1.),
        None,
        Some(10.),
    ];
    ChartData {
        series: measurements
            .into_iter()
            .enumerate()
            .map(|(i, value)| SeriesPoint {
                id: i.to_string(),
                time_label: format!("Sample {i}"),
                value,
            })
            .collect(),
        bars: [
            (1., 10., 1., 10.),
            (10., 100., 10., 100.),
            (1., 10., 0., 10.),
            (1., 0., 1., 1.),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (open, high, low, close))| OhlcBar {
            id: i.to_string(),
            time_label: format!("Range {i}"),
            open,
            high,
            low,
            close,
            volume: Some(i as f64),
        })
        .collect(),
    }
}

fn annotation(kind: LayerKind, points: [[f32; 2]; 2]) -> ChartLayer {
    ChartLayer {
        id: "sensor-annotation".into(),
        label: "Measurement annotation".into(),
        kind,
        visible: true,
        anchors: points.into_iter().map(|p| p.map(f64::from)).collect(),
    }
}
fn apply_annotation(s: &mut State, layer: ChartLayer) {
    let valid = valid_layer_anchors(layer.kind, &layer.anchors)
        && match (layer.kind, layer.anchors.as_slice()) {
            (LayerKind::Line, [a, b]) => a != b,
            (LayerKind::Rect, [a, b]) => a[0] != b[0] && a[1] != b[1],
            _ => false,
        };
    if valid {
        s.annotation = Some(layer);
        s.status = "Annotation added";
    } else {
        s.status = "Annotation ignored: choose distinct endpoints and nonzero rectangle dimensions";
    }
}
fn tool_kind(tool: usize) -> LayerKind {
    if tool == 2 {
        LayerKind::Rect
    } else {
        LayerKind::Line
    }
}
fn view(s: &State, cx: &mut r::Cx<State>) -> r::El {
    let t = Theme::new(ui::bridge::ctx(cx).system_dark, Accent::Blue);
    let scale = [ValueScale::Linear, ValueScale::Logarithmic][s.scale];
    let mode = [
        SupportedView::Line,
        SupportedView::Area,
        SupportedView::Candles,
    ][s.mode];
    let layers: Vec<_> = s
        .draft
        .as_ref()
        .or(s.annotation.as_ref())
        .cloned()
        .into_iter()
        .collect();
    ui::bridge::el(
        col()
            .w_full()
            .h_full()
            .fill(t.tone().page)
            .pad(16.)
            .gap(8.)
            .scroll_y()
            .child(
                Segmented::new("measurement-scale", &["Linear", "Logarithmic"], s.scale)
                    .label("Vertical scale")
                    .on_pick(|s: &mut State, i, _| {
                        s.scale = i;
                        if s.gesture.active() {
                            s.gesture.invalidate();
                        }
                    })
                    .build(&t),
            )
            .child(
                Segmented::new("measurement-view", &["Line", "Area", "Ranges"], s.mode)
                    .label("View")
                    .on_pick(|s: &mut State, i, _| {
                        s.mode = i;
                        if s.gesture.active() {
                            s.gesture.invalidate();
                        }
                        s.crosshair = None;
                    })
                    .build(&t),
            )
            .child(
                Segmented::new("measurement-tool", &["Pan", "Line", "Rectangle"], s.tool)
                    .label("Annotation tool")
                    .on_pick(|s: &mut State, i, _| {
                        if s.tool != i {
                            s.tool = i;
                            if s.gesture.enabled() == (i != 0) {
                                s.gesture.invalidate();
                            }
                            s.gesture.set_enabled(i != 0);
                        }
                    })
                    .build(&t),
            )
            .child(
                col()
                    .gap(4.)
                    .child(text("Annotation coordinates (% of plot)").color(t.tone().text))
                    .children(s.coordinates.iter().enumerate().map(|(i, &v)| {
                        let label = ["Start X", "Start Y", "End X", "End Y"][i];
                        col().gap(2.).child(text(label).color(t.tone().text)).child(
                            NumberField::new(format!("coord-{i}"), label, v, 0, 100, 1)
                                .on_change(move |s: &mut State, v, _| s.coordinates[i] = v)
                                .build(&t),
                        )
                    }))
                    .child(
                        Button::row("add-coordinates", "Add annotation from coordinates")
                            .on_press(|s: &mut State, _| {
                                if s.gesture.active() {
                                    s.gesture.invalidate();
                                }
                                s.draft = None;
                                let [x0, y0, x1, y1] = s.coordinates.map(|v| v as f32 / 100.);
                                apply_annotation(
                                    s,
                                    annotation(tool_kind(s.tool), [[x0, y0], [x1, y1]]),
                                );
                            })
                            .build(&t),
                    ),
            )
            .child(
                text(s.status)
                    .key("annotation-status")
                    .role(Role::Status)
                    .color(t.tone().text),
            )
            .child(
                InteractiveSeriesChart::new("measurement", "Intensity", &fixture())
                    .mode(mode)
                    .value_scale(scale)
                    .viewport(s.window)
                    .crosshair(s.crosshair.as_deref())
                    .on_crosshair(|s: &mut State, id, _| s.crosshair = Some(id))
                    .on_viewport(|s: &mut State, window, _| {
                        s.window = window;
                        if s.gesture.active() {
                            s.gesture.invalidate();
                        }
                    })
                    .layers(&layers)
                    .on_plot_gesture(
                        &s.gesture,
                        |s: &mut State| &mut s.gesture,
                        |s, event, _| match event {
                            PlotGesture::Begin(p) => {
                                s.draft = Some(annotation(tool_kind(s.tool), [p, p]))
                            }
                            PlotGesture::Update(p) => {
                                if let Some(layer) = &mut s.draft {
                                    layer.anchors[1] = p.map(f64::from);
                                }
                            }
                            PlotGesture::End(p) => {
                                if let Some(mut layer) = s.draft.take() {
                                    layer.anchors[1] = p.map(f64::from);
                                    apply_annotation(s, layer);
                                }
                            }
                            PlotGesture::Cancel => {
                                if s.draft.take().is_some() {
                                    s.status = "Annotation canceled";
                                }
                            }
                        },
                    )
                    .freshness(Freshness::Current)
                    .origin(Some("Synthetic measurement"), Some("T0"))
                    .build(&t),
            ),
    )
}

fn initial() -> State {
    State {
        scale: 0,
        mode: 0,
        window: ChartWindow { start: 0, end: 7 },
        crosshair: None,
        gesture: PlotGestureState::default(),
        tool: 0,
        draft: None,
        annotation: None,
        coordinates: [20, 20, 80, 80],
        status: "Ready for annotation",
    }
}

fn main() {
    r::run(r::AppSpec::<State> {
        scenes: &[
            ("annotation", |s| {
                s.tool = 2;
                s.gesture.set_enabled(true);
                s.annotation = Some(annotation(LayerKind::Rect, [[0.2, 0.2], [0.8, 0.8]]));
                s.status = "Annotation added";
            }),
            ("linear", |s| s.scale = 0),
            ("logarithmic", |s| s.scale = 1),
            ("invalid", |s| {
                s.scale = 1;
                s.window = ChartWindow { start: 3, end: 6 };
            }),
        ],
        fonts: &ui::FONTS,
        families: ("Inter", "JetBrains Mono"),
        ..r::AppSpec::new("measurement-chart", (900., 900.), initial, view)
    });
}

#[test]
fn coordinate_fallback_accepts_keyboard_activation() {
    let mut rt = r::Runtime::with_text(
        initial(),
        view,
        (900., 900.),
        r::Env::new(false, 1.),
        r::text::TextSystem::new(&ui::FONTS, ("Inter", "JetBrains Mono")),
    );
    rt.frame(0.);
    rt.update(|_: &mut State, tx| tx.focus("add-coordinates", true));
    rt.frame(0.);
    rt.key(r::KeyEvent::from(r::Key::Enter));
    rt.frame(0.);
    let layer = rt
        .state
        .annotation
        .as_ref()
        .expect("keyboard creates host annotation");
    assert_eq!(layer.kind, LayerKind::Line);
    assert_eq!(layer.anchors.len(), 2);
    assert!((layer.anchors[0][0] - 0.2).abs() < 1e-6);
    assert!((layer.anchors[1][1] - 0.8).abs() < 1e-6);
}

#[cfg(test)]
fn test_runtime(mut s: State) -> r::Runtime<State> {
    s.annotation = Some(annotation(LayerKind::Line, [[0.1, 0.1], [0.9, 0.9]]));
    let mut rt = r::Runtime::with_text(
        s,
        view,
        (900., 1600.),
        r::Env::new(false, 1.),
        r::text::TextSystem::new(&ui::FONTS, ("Inter", "JetBrains Mono")),
    );
    rt.frame(0.);
    rt
}
#[test]
fn zero_length_pointer_annotation_preserves_previous() {
    let mut s = initial();
    s.tool = 1;
    s.gesture.set_enabled(true);
    let mut rt = test_runtime(s);
    let old = rt.state.annotation.clone();
    let (x, y) = rt.find("measurement-plot-gesture").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    for _ in 0..5 {
        rt.frame(0.);
    }
    assert_eq!(rt.state.annotation, old);
    assert!(rt.state.draft.is_none());
    assert!(rt.state.status.contains("ignored"));
}
#[test]
fn degenerate_coordinate_form_preserves_previous() {
    for (tool, coords) in [
        (1, [20, 20, 20, 20]),
        (2, [20, 20, 20, 80]),
        (2, [20, 20, 80, 20]),
    ] {
        let mut s = initial();
        s.tool = tool;
        s.coordinates = coords;
        let mut rt = test_runtime(s);
        let old = rt.state.annotation.clone();
        rt.update(|_, tx| tx.focus("add-coordinates", true));
        rt.frame(0.);
        rt.key(r::KeyEvent::from(r::Key::Enter));
        rt.frame(0.);
        assert_eq!(rt.state.annotation, old);
        assert!(rt.state.status.contains("ignored"));
    }
}

#[test]
fn valid_rectangle_drag_and_keyboard_form_have_equivalent_geometry() {
    let mut s = initial();
    s.tool = 2;
    s.gesture.set_enabled(true);
    let mut rt = test_runtime(s);
    let rect = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("measurement-plot-gesture"))
        .unwrap()
        .rect;
    let point = |u: f32, v: f32| {
        (
            rect[0] + rect[2] * (0.02 + 0.96 * u),
            rect[1] + rect[3] * (8. / 180. + v * (1. - 16. / 180.)),
        )
    };
    let a = point(0.2, 0.2);
    let b = point(0.8, 0.8);
    rt.pointer_down(a.0, a.1);
    rt.frame(0.);
    rt.pointer_move(b.0, b.1);
    rt.pointer_up(b.0, b.1);
    for _ in 0..5 {
        rt.frame(0.);
    }
    let drawn = rt.state.annotation.clone().unwrap();
    assert_eq!(drawn.kind, LayerKind::Rect);
    rt.update(|_, tx| tx.focus("add-coordinates", true));
    rt.frame(0.);
    rt.key(r::KeyEvent::from(r::Key::Enter));
    rt.frame(0.);
    let typed = rt.state.annotation.as_ref().unwrap();
    assert_eq!(typed.kind, drawn.kind);
    for (a, b) in typed
        .anchors
        .iter()
        .flatten()
        .zip(drawn.anchors.iter().flatten())
    {
        assert!((a - b).abs() < 0.01);
    }
}
#[test]
fn outside_cancel_retains_previous_annotation() {
    let mut s = initial();
    s.tool = 1;
    s.gesture.set_enabled(true);
    let mut rt = test_runtime(s);
    let old = rt.state.annotation.clone();
    let (x, y) = rt.find("measurement-plot-gesture").unwrap();
    rt.pointer_down(x, y);
    rt.frame(0.);
    rt.pointer_move(0., 0.);
    rt.pointer_up(0., 0.);
    for _ in 0..5 {
        rt.frame(0.);
    }
    assert_eq!(rt.state.annotation, old);
    assert!(rt.state.draft.is_none());
    assert!(rt.state.status.contains("canceled"));
}
