#[path = "vitrine_v2/market.rs"]
mod market;
use rune as r;
use sync_labs_ui_rune as ui;
struct State {
    market: market::State,
}
// Same launch-width seed as the vitrine: the requested --size, else this window's width.
fn initial_vitrine_width() -> Option<f32> {
    let width = r::tooling::Args::parse().size.map(|size| size.0);
    Some(width.filter(|w| w.is_finite() && *w > 0.).unwrap_or(1440.))
}
fn main() {
    r::run(r::AppSpec::<State> {
        scenes: &[
            ("v2-76-dockable-workspace", |s| {
                s.market = market::State::new(76)
            }),
            ("v2-76-dockable-workspace-labels", |s| {
                s.market = market::State::new(82)
            }),
            ("v2-77-interactive-series-chart", |s| {
                s.market = market::State::new(77)
            }),
            ("v2-78-depth-ladder", |s| s.market = market::State::new(78)),
            ("v2-79-event-tape", |s| s.market = market::State::new(79)),
            ("v2-80-quote-strip", |s| s.market = market::State::new(80)),
            ("v2-o4-synthetic-station", |s| {
                s.market = market::State::new(81)
            }),
        ],
        fonts: &ui::FONTS,
        families: ("Inter", "JetBrains Mono"),
        ..r::AppSpec::new(
            "v2-market-ui",
            (1440., 900.),
            || State {
                market: market::State::new(81),
            },
            market::view,
        )
    });
}
