//! Judge self-test shell: one scene with four planted defects, each with a fixed key. Not an app screen.
//! Every colour is a token, so only the planted rules fire. See crates/sync_labs_ui_check_cli/tests/self_test.rs.

use rune as r;
use sync_labs_ui_rune::FONTS;
use sync_labs_ui_tokens as tok;

fn color(tok::Rgba(r, g, b, a): tok::Rgba) -> r::Color {
    r::color::hex(&format!("#{r:02X}{g:02X}{b:02X}{a:02X}")).unwrap()
}

fn target(key: &str, size: f32, name: Option<&str>) -> r::El {
    let mut el = r::el()
        .key(key)
        .size(size, size)
        .fill(color(tok::PALETTE.live.dark))
        .role("button")
        .focusable(true)
        .on_press(|_: &mut ()| {});
    if let Some(name) = name {
        el = el.label(name);
    }
    el
}

fn view(_: &(), _: &mut r::Cx<()>) -> r::El {
    let page = color(tok::PALETTE.page.dark);
    let stripes = r::row().children((0..16).map(|i| {
        let token = if i % 2 == 0 {
            tok::PALETTE.live
        } else {
            tok::PALETTE.text
        };
        r::el().size(40., 120.).fill(color(token.dark))
    }));
    let glass = r::el()
        .key("bad-glass")
        .size(400., 80.)
        .fill(color(tok::PALETTE.glass.dark))
        .backdrop_blur(20.)
        .absolute(0., 20.);
    r::col()
        .key("bad-root")
        .padding(tok::SPACE.xl)
        .gap(tok::SPACE.xl)
        .fill(page)
        .child(
            r::text("Texto apagado")
                .key("bad-text")
                .color(color(tok::PALETTE.toast_link.dark)),
        )
        // Touching targets: the 20x20 one has no 24 pt free circle.
        .child(
            r::row()
                .key("bad-pair")
                .child(target("bad-small", 20., Some("Pequeno")))
                .child(target("bad-big", 44., Some("Grande"))),
        )
        .child(target("bad-unnamed", 32., None))
        .child(r::el().key("bad-glass-host").child(stripes).child(glass))
}

fn main() {
    r::run(r::AppSpec::<()> {
        scenes: &[("ruim", |_| {})],
        fonts: &FONTS,
        families: ("Inter", "JetBrains Mono"),
        ..r::AppSpec::new("ui_check_bad", (1280., 800.), || (), view)
    });
}
