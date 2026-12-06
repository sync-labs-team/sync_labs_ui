//! Standalone shell for the shared batch D candidate scenes.
#[path = "vitrine_v2/d.rs"]
mod scenes;
use rune as r;
use sync_labs_ui_rune::{FONTS, bridge};
fn main() {
    r::run(r::AppSpec::<scenes::State> {
        scenes: scenes::SCENES,
        fonts: &FONTS,
        families: ("Inter", "JetBrains Mono"),
        poll: Some(|s, now, tx| scenes::poll(s, now, &mut bridge::tx(tx))),
        ..r::AppSpec::new(
            "v2-p2-existing",
            (1280., 800.),
            || scenes::State::new(25),
            |s, cx| bridge::el(scenes::view::<scenes::State>(s, &bridge::ctx(cx))),
        )
    });
}
