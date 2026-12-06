//! Generic workspace proof fixture: no application integrations.
use rune as r;
use sync_labs_ui_rune as ui;
use ui::{
    Accent, DockableWorkspace, PanelFrame, TabMeta, Theme, WorkspaceLayout, WorkspaceRect, col,
    text,
};
const BOUNDS: WorkspaceRect = WorkspaceRect {
    x: 0.,
    y: 0.,
    w: 900.,
    h: 720.,
};
struct State {
    layout: WorkspaceLayout,
    preview: Option<WorkspaceLayout>,
    flex: bool,
}
fn initial() -> State {
    State {
        layout: WorkspaceLayout {
            panels: vec![
                PanelFrame::new(
                    "a",
                    "Temperature",
                    WorkspaceRect {
                        x: 0.,
                        y: 100.,
                        w: 300.,
                        h: 540.,
                    },
                    vec![TabMeta::new("sensor-a", "Sensor A")],
                ),
                PanelFrame::new(
                    "b",
                    "Humidity",
                    WorkspaceRect {
                        x: 350.,
                        y: 0.,
                        w: 400.,
                        h: 300.,
                    },
                    vec![TabMeta::new("sensor-b", "Sensor B")],
                ),
                PanelFrame::new(
                    "c",
                    "Pressure",
                    WorkspaceRect {
                        x: 500.,
                        y: 350.,
                        w: 350.,
                        h: 300.,
                    },
                    vec![TabMeta::new("sensor-c", "Sensor C")],
                ),
            ],
            active_panel: Some("a".into()),
            locked: false,
        },
        preview: None,
        flex: false,
    }
}
fn view(s: &State, cx: &mut r::Cx<State>) -> r::El {
    let t = Theme::new(ui::bridge::ctx(cx).system_dark, Accent::Blue);
    ui::bridge::el(
        col().w_full().h_full().scroll_y().key("scroll").child(
            DockableWorkspace::new("ws", "Sensors", &s.layout)
                .bounds(BOUNDS)
                .target_splits(s.flex)
                .preview(s.preview.as_ref())
                .content("a", "sensor-a", text("Temperature sample"))
                .content("b", "sensor-b", text("Humidity sample"))
                .content("c", "sensor-c", text("Pressure sample"))
                .on_layout_change(|s: &mut State, next, _| s.layout = next)
                .on_layout_preview(|s: &mut State, next, _| s.preview = next)
                .build(&t),
        ),
    )
}
fn main() {
    r::run(r::AppSpec::<State> {
        scenes: &[
            ("workspace-default", |s| s.flex = false),
            ("workspace-flex", |s| s.flex = true),
        ],
        fonts: &ui::FONTS,
        families: ("Inter", "JetBrains Mono"),
        ..r::AppSpec::new("workspace-flex", (1280., 900.), initial, view)
    });
}
