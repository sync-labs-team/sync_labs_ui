//! Standalone shell for the P1 composition candidate scenes; the main showcase registers them
//! serially after lane integration.
#[path = "vitrine_v2/c.rs"]
mod composition;
use rune as r;
use sync_labs_ui_rune::{FONTS, bridge};

fn main() {
    r::run(r::AppSpec::<composition::State> {
        scenes: composition::SCENES,
        fonts: &FONTS,
        families: ("Inter", "JetBrains Mono"),
        poll: Some(|s, now, tx| composition::poll(s, now, &mut bridge::tx(tx))),
        ..r::AppSpec::new(
            "sync_labs_ui composition candidate",
            (900., 700.),
            composition::State::default,
            |s, cx| {
                if r::tooling::extra_args()
                    .iter()
                    .any(|arg| arg == "--reduced-motion")
                {
                    cx.reduced_motion(true);
                }
                bridge::el(composition::view::<composition::State>(s, &bridge::ctx(cx)))
            },
        )
    });
}
