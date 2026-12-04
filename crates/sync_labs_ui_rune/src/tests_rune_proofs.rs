//! L8: what the pinned Rune does for the fields and the chip menu (docs/rune.md, faltas 11 to 13).
use super::*;
use crate::testing::Harness;
use rune as r;
use rune_kit as rk;
use sync_labs_ui_core::one_open::OneOpen;
use sync_labs_ui_tokens as tok;

fn eq(a: f32, b: f32) {
    assert!((a - b).abs() <= 0.5, "{a} != {b}")
}
fn theme(cx: &Ctx) -> Theme {
    Theme::new(cx.system_dark, Accent::Blue)
}
fn ceq(got: r::Color, want: tok::Rgba, what: &str) {
    let w = crate::theme::colour(want);
    let close = [(got.r, w.r), (got.g, w.g), (got.b, w.b), (got.a, w.a)]
        .iter()
        .all(|(a, b)| (a - b).abs() <= 0.002);
    assert!(close, "{what}: {got:?} != {w:?}");
}

#[derive(Default)]
struct Two {
    a: r::TextEdit,
    b: r::TextEdit,
    seen: Option<String>,
}
fn seen(s: &mut Two, _: f64, tx: &mut Tx<'_>) -> bool {
    s.seen = tx.focused().map(str::to_owned);
    false
}

/// p.1: `Tx::focused` in `poll` names the focused base field by its own key.
#[test]
fn focused_is_visible_in_poll() {
    fn view(s: &Two, _: &Ctx) -> Node {
        let style = crate::theme::text_style(tok::TYPE.body);
        Node::from_el(
            r::col()
                .gap(8.)
                .padding(8.)
                .child(
                    r::text_input(&s.a, style)
                        .key("a")
                        .w(200.)
                        .on_edit(|s: &mut Two| &mut s.a),
                )
                .child(
                    r::text_input(&s.b, style)
                        .key("b")
                        .w(200.)
                        .on_edit(|s: &mut Two| &mut s.b),
                ),
        )
    }
    let mut h = Harness::new(Two::default(), view, (900., 700.), false).with_poll(seen);
    h.press("a");
    h.poll();
    assert_eq!(h.state().seen.as_deref(), Some("a"));
    h.press("b");
    h.poll();
    assert_eq!(h.state().seen.as_deref(), Some("b"));
    h.press_at(880., 680.);
    h.poll();
    assert_eq!(h.state().seen, None);
}

/// p.1b: every kit `TextInput` keys its editor `input`, so `Tx::focused` cannot tell two kit
/// fields apart (U29). If this fails, the U29 row in docs/rune.md becomes "subir a rev".
#[test]
fn kit_text_input_focus_key_is_input() {
    fn view(s: &Two, cx: &Ctx) -> Node {
        let k = crate::theme::kit(&theme(cx));
        Node::from_el(
            r::col()
                .gap(8.)
                .padding(8.)
                .child(
                    rk::TextInput::new(&s.a)
                        .on_edit(|s: &mut Two| &mut s.a)
                        .build(k)
                        .key("k1"),
                )
                .child(
                    rk::TextInput::new(&s.b)
                        .on_edit(|s: &mut Two| &mut s.b)
                        .build(k)
                        .key("k2"),
                ),
        )
    }
    let mut h = Harness::new(Two::default(), view, (900., 700.), false).with_poll(seen);
    h.press("k1");
    h.poll();
    assert_eq!(h.state().seen.as_deref(), Some("input"));
    h.press("k2");
    h.poll();
    assert_eq!(h.state().seen.as_deref(), Some("input"));
}

/// p.2: (A) the kit `Menu` keeps its own fill, radius and checkbox rows (the accepted look
/// cannot be passed in); (B) the shell's `ChipMenu` draws the accepted surface under the chip.
#[test]
fn menu_accepts_own_look() {
    fn kit_menu(_: &(), cx: &Ctx) -> Node {
        let k = crate::theme::kit(&theme(cx));
        let mut layer = Vec::new();
        let base = rk::Menu::new("km")
            .trigger(r::text("Abrir"))
            .item(rk::MenuItem::new("Um").checked(true))
            .open(true)
            .build(k, &mut layer);
        Node::from_el(rk::root(r::col().padding(20.).child(base), layer))
    }
    let tone = Theme::new(false, Accent::Blue).tone();
    let h = Harness::new((), kit_menu, (900., 700.), false);
    let menu = h.inspect("km-menu").expect("kit menu open");
    ceq(menu.fill, tone.tile, "kit menu fill is layer_01");
    assert_ne!(menu.radius, tok::RADIUS.menu, "kit menu radius");
    assert_eq!(h.find("km-item0").unwrap().role, "menuitemcheckbox");

    fn chip(s: &OneOpen<&'static str>, cx: &Ctx) -> Node {
        let mut layer = Vec::new();
        let base = ChipMenu::new("cp", "Prioridade", &["Normal", "Alta"])
            .current(Some(0))
            .open(s.is_open(&"cp"))
            .build(&theme(cx), &mut layer);
        root(col().pad(20.).child(row().child(base)), layer)
    }
    let mut open = OneOpen::default();
    open.toggle("cp");
    let h = Harness::new(open, chip, (900., 700.), false);
    let menu = h.inspect("cp-menu").expect("chip menu open");
    ceq(menu.fill, tone.menu, "chip menu fill");
    eq(menu.radius, tok::RADIUS.group);
    let (m, c) = (h.find("cp-menu").unwrap().rect, h.find("cp").unwrap().rect);
    eq(m.w, tok::SIZE.menu);
    eq(m.y, c.y + c.h + tok::SPACE.xs);
    eq(m.x, c.x);
}
