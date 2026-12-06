//! Synthetic headless visibility fixture. Not a product screen.
use rune as r;
use sync_labs_ui_rune::FONTS;
use sync_labs_ui_tokens as tok;

fn color(tok::Rgba(r, g, b, a): tok::Rgba) -> r::Color {
    r::color::hex(&format!("#{r:02X}{g:02X}{b:02X}{a:02X}")).unwrap()
}

fn view(_: &(), _: &mut r::Cx<()>) -> r::El {
    let paint = color(tok::PALETTE.live.dark);
    let child = |key, x, w| r::el().key(key).absolute(x, 0.).size(w, 20.).fill(paint);
    r::el()
        .key("clip-probe-root")
        .w_full()
        .h_full()
        .fill(color(tok::PALETTE.page.dark))
        // Still visibly out of the viewport; no ancestor clip may hide the defect.
        .child(
            r::el()
                .key("unclipped-overflow")
                .absolute(1260., 40.)
                .size(60., 20.)
                .fill(paint),
        )
        .child(
            r::el()
                .key("clip-inside")
                .absolute(1200., 100.)
                .size(70., 40.)
                .clip_rounded(2.)
                .child(child("partial-inside", 50., 80.))
                .child(child("fully-clipped", 80., 60.)),
        )
        // Clipping alone is not enough: visible pixels still extend beyond the viewport.
        .child(
            r::el()
                .key("clip-outside")
                .absolute(1250., 180.)
                .size(60., 40.)
                .clip_rounded(2.)
                .child(child("partial-overflow", 10., 90.)),
        )
}

fn main() {
    r::run(r::AppSpec::<()> {
        scenes: &[("clip-probe", |_| {})],
        fonts: &FONTS,
        families: ("Inter", "JetBrains Mono"),
        ..r::AppSpec::new("clip-probe", (1280., 800.), || (), view)
    });
}
