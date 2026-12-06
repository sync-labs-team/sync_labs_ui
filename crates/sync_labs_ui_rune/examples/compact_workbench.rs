//! Neutral compact workspace and configurable chart geometry proof.
use rune as r;
use sync_labs_ui_rune as ui;
use ui::*;
const BOUNDS: WorkspaceRect = WorkspaceRect {
    x: 0.,
    y: 0.,
    w: 1240.,
    h: 680.,
};
struct State {
    layout: WorkspaceLayout,
    preview: Option<WorkspaceLayout>,
    open: bool,
    condensed: bool,
    height: f32,
    preset: WorkspacePreset,
    crosshair_a: Option<String>,
    crosshair_b: Option<String>,
    gesture: PlotGestureState,
    last_event: String,
}
fn panel(id: &str, label: &str, x: f32) -> PanelFrame {
    PanelFrame::new(
        id,
        label,
        WorkspaceRect {
            x,
            y: 0.,
            w: 616.,
            h: 660.,
        },
        vec![TabMeta::new(format!("readings-{id}"), "Readings")],
    )
}
fn initial() -> State {
    let mut hidden = panel("c", "Pressure", 300.);
    hidden.hidden = true;
    let layout = WorkspaceLayout {
        panels: vec![
            panel("a", "Temperature", 0.),
            panel("b", "Humidity", 624.),
            hidden,
        ],
        active_panel: Some("a".into()),
        locked: false,
    };
    State {
        preset: WorkspacePreset {
            id: "example".into(),
            name: "Example".into(),
            layout: layout.clone(),
        },
        layout,
        preview: None,
        open: false,
        condensed: true,
        height: 250.,
        crosshair_a: Some("b".into()),
        crosshair_b: Some("b".into()),
        gesture: PlotGestureState::default(),
        last_event: "Ready".into(),
    }
}
fn samples() -> ChartData {
    ChartData {
        bars: vec![
            OhlcBar {
                id: "a".into(),
                time_label: "Interval A".into(),
                open: 1.,
                high: 4.,
                low: 1.,
                close: 3.,
                volume: Some(0.),
            },
            OhlcBar {
                id: "b".into(),
                time_label: "Interval B".into(),
                open: 3.,
                high: 7.,
                low: 2.,
                close: 5.,
                volume: Some(6.),
            },
            OhlcBar {
                id: "c".into(),
                time_label: "Interval C".into(),
                open: 5.,
                high: 8.,
                low: 4.,
                close: 6.,
                volume: None,
            },
        ],
        series: vec![
            SeriesPoint {
                id: "a".into(),
                time_label: "Sample A".into(),
                value: Some(1.),
            },
            SeriesPoint {
                id: "b".into(),
                time_label: "Sample B".into(),
                value: Some(4.),
            },
            SeriesPoint {
                id: "c".into(),
                time_label: "Sample C".into(),
                value: Some(0.),
            },
            SeriesPoint {
                id: "d".into(),
                time_label: "Sample D".into(),
                value: Some(-2.),
            },
            SeriesPoint {
                id: "e".into(),
                time_label: "Sample E".into(),
                value: None,
            },
        ],
    }
}
fn view(s: &State, cx: &mut r::Cx<State>) -> r::El {
    let t = Theme::new(ui::bridge::ctx(cx).system_dark, Accent::Blue);
    let data = samples();
    let layers = [
        ChartLayer {
            id: "interval".into(),
            label: "Selected interval".into(),
            kind: LayerKind::Rect,
            visible: true,
            anchors: vec![[0.25, 0.25], [0.75, 0.75]],
        },
        ChartLayer {
            id: "note".into(),
            label: "Measurement note".into(),
            kind: LayerKind::Text,
            visible: true,
            anchors: vec![[0.25, 0.75]],
        },
    ];
    let first = InteractiveSeriesChart::new("temperature", "Temperature observations", &data)
        .mode(SupportedView::Candles)
        .plot_height(s.height)
        .crosshair(s.crosshair_a.as_deref())
        .on_crosshair(|s: &mut State, id, _| s.crosshair_a = Some(id))
        .freshness(Freshness::Current)
        .origin(Some("Synthetic sensor"), Some("T0"))
        .build(&t);
    let second = InteractiveSeriesChart::new("humidity", "Humidity observations", &data)
        .mode(SupportedView::Area)
        .layers(&layers)
        .crosshair(s.crosshair_b.as_deref())
        .on_crosshair(|s: &mut State, id, _| s.crosshair_b = Some(id))
        .on_plot_gesture(
            &s.gesture,
            |s: &mut State| &mut s.gesture,
            |s, e, _| s.last_event = format!("{e:?}"),
        )
        .plot_height(s.height)
        .freshness(Freshness::Current)
        .origin(Some("Synthetic sensor"), Some("T0"))
        .build(&t);
    let workspace = DockableWorkspace::new("ws", "Sensors", &s.layout)
        .bounds(BOUNDS)
        .target_splits(true)
        .fit_toolbar(true)
        .content("a", "readings-a", first)
        .content("b", "readings-b", second)
        .content(
            "c",
            "readings-c",
            text("Pressure sample").color(t.tone().text),
        )
        .preview(s.preview.as_ref())
        .presets(std::slice::from_ref(&s.preset))
        .preset_name("Example")
        .on_layout_change(|s: &mut State, next, _| s.layout = next)
        .on_layout_preview(|s: &mut State, next, _| s.preview = next)
        .on_preset(|s: &mut State, action, _| s.last_event = format!("{action:?}"));
    let mut layer = vec![];
    let base = if s.condensed {
        workspace.build_condensed_toolbar(
            &t,
            &mut layer,
            "Panels and layout",
            s.open,
            |s: &mut State, open, _| s.open = open,
        )
    } else {
        workspace.build(&t)
    };
    ui::bridge::el(root(
        col()
            .w_full()
            .h_full()
            .fill(t.tone().page)
            .pad(8.)
            .scroll_y()
            .child(base)
            .child(text(&s.last_event).key("last-event").color(t.tone().text)),
        layer,
    ))
}
fn main() {
    r::run(r::AppSpec::<State> {
        scenes: &[
            ("compact", |_| {}),
            ("legacy", |s| {
                s.condensed = false;
                s.height = 180.;
            }),
            ("compact-open", |s| s.open = true),
            ("tall", |s| s.height = 310.),
            ("compact-gesture", |s| s.gesture.set_enabled(true)),
            ("many", |s| {
                s.open = true;
                for i in 3..32 {
                    let id = format!("extra-{i}");
                    s.layout
                        .panels
                        .push(panel(&id, &format!("Sensor {i}"), (i % 2) as f32 * 624.));
                }
            }),
        ],
        fonts: &ui::FONTS,
        families: ("Inter", "JetBrains Mono"),
        ..r::AppSpec::new("compact-workbench", (1280., 720.), initial, view)
    });
}
