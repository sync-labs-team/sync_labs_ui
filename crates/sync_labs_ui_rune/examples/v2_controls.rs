//! Standalone shell for the P1 control candidate scenes; shared with the central showcase.
#[path = "vitrine_v2/b.rs"]
mod controls;
use rune as r;
use sync_labs_ui_rune::{FONTS, bridge};

fn main() {
    r::run(r::AppSpec::<controls::State> {
        scenes: controls::SCENES,
        fonts: &FONTS,
        families: ("Inter", "JetBrains Mono"),
        poll: Some(|s, now, tx| controls::poll(s, now, &mut bridge::tx(tx))),
        ..r::AppSpec::new(
            "v2-controls",
            (1280., 800.),
            controls::State::default,
            |s, cx| bridge::el(controls::view::<controls::State>(s, &bridge::ctx(cx))),
        )
    });
}
