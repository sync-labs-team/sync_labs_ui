#[path = "vitrine_v2/charts_media.rs"]
mod charts_media;
use rune as r;
use sync_labs_ui_rune as ui;
#[cfg_attr(test, derive(Default))]
struct State {
    charts_media: charts_media::State,
}
fn main() {
    r::run(r::AppSpec::<State> {
        scenes: &[
            ("v2-70-bar-chart", |s| {
                s.charts_media = charts_media::State::new(70)
            }),
            ("v2-71-line-area-chart", |s| {
                s.charts_media = charts_media::State::new(71)
            }),
            ("v2-72-funnel-chart", |s| {
                s.charts_media = charts_media::State::new(72)
            }),
            ("v2-73-sparkline", |s| {
                s.charts_media = charts_media::State::new(73)
            }),
            ("v2-74-donut-chart", |s| {
                s.charts_media = charts_media::State::new(74)
            }),
            ("v2-74-donut-chart-solid-pie", |s| {
                s.charts_media = charts_media::State::new(174)
            }),
            ("v2-75-heatmap", |s| {
                s.charts_media = charts_media::State::new(75)
            }),
            ("v2-94-gauge", |s| {
                s.charts_media = charts_media::State::new(94)
            }),
            ("v2-100-radial-chart", |s| {
                s.charts_media = charts_media::State::new(100)
            }),
            ("v2-99-sankey-chart", |s| {
                s.charts_media = charts_media::State::new(99)
            }),
            ("v2-97-radar-chart", |s| {
                s.charts_media = charts_media::State::new(97)
            }),
            ("v2-95-scatter-chart", |s| {
                s.charts_media = charts_media::State::new(95)
            }),
            ("v2-75-heatmap-signed", |s| {
                s.charts_media = charts_media::State::new(175)
            }),
            ("v2-16-upload", |s| {
                s.charts_media = charts_media::State::new(16)
            }),
            ("v2-16-upload-attachments", |s| {
                s.charts_media = charts_media::State::new(116)
            }),
            ("v2-18-audio-recorder", |s| {
                s.charts_media = charts_media::State::new(18)
            }),
        ],
        fonts: &ui::FONTS,
        families: ("Inter", "JetBrains Mono"),
        ..r::AppSpec::new(
            "v2-charts-media",
            (900., 700.),
            || State {
                charts_media: charts_media::State::new(70),
            },
            charts_media::view,
        )
    });
}
