use sync_labs_ui_rune::{Accent, Button, Ctx, Node, Theme, bridge, col, icons, text};
use sync_labs_ui_tokens as tokens;

#[derive(Default)]
pub struct State {
    pub raw: u32,
    pub facade: u32,
}

pub fn mixed(s: &State, cx: &Ctx) -> Node {
    let theme = Theme::new(cx.system_dark, Accent::Blue);
    let tone = theme.tone();
    let raw = rune::row()
        .key("raw")
        .role("button")
        .label("Native action")
        .focusable(true)
        .focus_ring(3., 2., bridge::color(tone.accent_text))
        .press_on_return()
        .center()
        .w(144.)
        .h(44.)
        .fill(bridge::color(tone.accent))
        .radius(tokens::RADIUS.pill)
        .on_press(|s: &mut State| s.raw += 1)
        .child(
            rune::text("Native action")
                .font(bridge::text_style(tokens::TYPE.ui))
                .color(bridge::color(tone.on_accent))
                .a11y_hidden(),
        );
    let ready = Button::accent_round("facade", &icons::MAIS, "Facade action")
        .on_press(|s: &mut State, _| s.facade += 1)
        .build(&theme);
    col()
        .w_full()
        .h_full()
        .pad(24.)
        .gap(16.)
        .fill(tone.page)
        .child(bridge::node(raw))
        .child(bridge::node(rune::col().child(bridge::el(ready))))
        .child(text(format!("Native: {} · Facade: {}", s.raw, s.facade)).color(tone.text))
}

#[cfg(not(test))]
fn main() {
    rune::run(rune::AppSpec::<State> {
        fonts: &sync_labs_ui_rune::FONTS,
        families: ("Inter", "JetBrains Mono"),
        scenes: &[("composition", |_| {})],
        ..rune::AppSpec::new(
            "Mixed composition",
            (480., 320.),
            State::default,
            |s, cx| bridge::el(mixed(s, &bridge::ctx(cx))),
        )
    });
}
