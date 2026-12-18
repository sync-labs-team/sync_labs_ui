//! L7: Avatar (R2 option 3), Surface (R2 option 1) and Live (R2 option 2).
use super::*;
use crate::testing::{Harness, Key};
use rune as r;
use sync_labs_ui_core::avatar::index;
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

/// Full `ElementInfo` of every element, text children included (the avatar has no key of its
/// own, so its initial is reached through `parent`, which `Harness` does not expose).
fn elements<S: 'static>(
    state: S,
    view: fn(&S, &mut r::Cx<S>) -> r::El,
    dark: bool,
) -> Vec<r::ElementInfo> {
    let mut rt = r::Runtime::with_text(
        state,
        view,
        (900., 700.),
        r::Env::new(dark, 1.),
        r::text::TextSystem::new(&FONTS, ("Inter", "JetBrains Mono")),
    );
    rt.frame(0.);
    rt.elements()
}
fn by_key<'a>(all: &'a [r::ElementInfo], key: &str) -> (usize, &'a r::ElementInfo) {
    all.iter()
        .enumerate()
        .find(|(_, e)| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing key {key}"))
}
fn text_child(all: &[r::ElementInfo], parent: usize) -> &r::ElementInfo {
    all.iter()
        .find(|e| e.parent == Some(parent) && e.text.is_some())
        .unwrap_or_else(|| panic!("no text under {}", all[parent].path))
}

fn avatar_view(_: &(), cx: &mut r::Cx<()>) -> r::El {
    let t = Theme::new(cx.system_dark(), Accent::Blue);
    let line = |kind: AvatarKind, prefix: &str, id: &str, name: &str| {
        row().gap(4.).children(tok::SIZE.avatar.iter().map(|&s| {
            Avatar::new(id, name, kind, s)
                .build(&t)
                .key(format!("{prefix}-{s}"))
        }))
    };
    bridge::el(
        col()
            .gap(8.)
            .child(line(AvatarKind::Person, "p", "p1", "Ana"))
            .child(line(AvatarKind::Agent, "a", "a1", "Agente Alfa"))
            .child(
                row()
                    .gap(4.)
                    .child(
                        Avatar::new("me", "Você", AvatarKind::Person, 36.)
                            .me()
                            .active(true)
                            .build(&t)
                            .key("me"),
                    )
                    .child(
                        Avatar::new("empty", "", AvatarKind::Person, 36.)
                            .label("Sem nome")
                            .build(&t)
                            .key("vazio"),
                    )
                    .child(
                        Avatar::new("p1", "Ana", AvatarKind::Person, 36.)
                            .label("Ana · Pessoa")
                            .build(&t)
                            .key("rot"),
                    ),
            ),
    )
}

/// a.1
#[test]
fn avatar_shapes_colors_and_initial() {
    for dark in [false, true] {
        let tone = Theme::new(dark, Accent::Blue).tone();
        let all = elements((), avatar_view, dark);
        for &s in &tok::SIZE.avatar {
            for (prefix, name) in [("p", "Ana"), ("a", "Agente Alfa")] {
                let (i, av) = by_key(&all, &format!("{prefix}-{s}"));
                eq(av.rect[2], s);
                eq(av.rect[3], s);
                assert_eq!(av.role, "img", "{prefix}-{s} role");
                assert_eq!(av.label.as_deref(), Some(name), "{prefix}-{s} label");
                eq(av.radius, s / 2.);
                let id = if prefix == "p" { "p1" } else { "a1" };
                ceq(av.fill, tone.avatar[index(id, 5)], "avatar fill");
                let ini = text_child(&all, i);
                assert_eq!(ini.text.as_deref(), Some("A"));
                let st = ini.text_style.as_ref().unwrap();
                eq(st.size, (s * 0.55).min(12.));
                eq(st.weight, 700.);
                ceq(
                    ini.text_color.unwrap(),
                    tok::Rgba(255, 255, 255, 255),
                    "initial",
                );
            }
        }
        let (_, me) = by_key(&all, "me");
        ceq(me.fill, tone.me, "me fill");
        let (me_idx, _) = by_key(&all, "me");
        let status = all
            .iter()
            .find(|e| e.parent == Some(me_idx) && e.text.is_none())
            .unwrap();
        eq(status.rect[2], 10.);
        eq(status.rect[3], 10.);
        ceq(status.fill, tone.live, "active status");
        let (i, vazio) = by_key(&all, "vazio");
        assert_eq!(text_child(&all, i).text.as_deref(), Some("—"));
        assert_eq!(vazio.label.as_deref(), Some("Sem nome"));
        ceq(vazio.fill, tone.fill2, "blank avatar fill");
        ceq(
            text_child(&all, i).text_color.unwrap(),
            tone.text,
            "blank initial",
        );
        let (_, rot) = by_key(&all, "rot");
        assert_eq!(rot.label.as_deref(), Some("Ana · Pessoa"));
    }
}

/// Review B3: an unnamed avatar without `.label` still has an accessible name, the "—" it shows.
#[test]
fn avatar_without_name_or_label_is_named_by_its_dash() {
    fn view(_: &(), cx: &mut r::Cx<()>) -> r::El {
        let t = Theme::new(cx.system_dark(), Accent::Blue);
        bridge::el(
            row()
                .child(
                    Avatar::new("e", "", AvatarKind::Person, 36.)
                        .build(&t)
                        .key("e"),
                )
                .child(
                    Avatar::new("b", "  ", AvatarKind::Agent, 36.)
                        .build(&t)
                        .key("b"),
                ),
        )
    }
    let all = elements((), view, false);
    for k in ["e", "b"] {
        let (i, av) = by_key(&all, k);
        assert_eq!(text_child(&all, i).text.as_deref(), Some("—"), "{k} shows");
        assert_eq!(av.label.as_deref(), Some("—"), "{k} accessible name");
    }
}

#[test]
fn v2_avatar_explicit_key_and_blank_label_are_readable() {
    let h = Harness::new(
        (),
        |_, cx| {
            Avatar::new("synthetic", "  áurea ", AvatarKind::Agent, 36.)
                .key("agent-avatar")
                .label("  ")
                .me()
                .active(true)
                .build(&theme(cx))
        },
        (200., 100.),
        false,
    );
    let found = h.find("agent-avatar").unwrap();
    assert_eq!(found.role, "img");
    assert_eq!(found.label, "áurea");
    assert!(!found.focused);
    let a = h.a11y("agent-avatar").unwrap();
    assert_eq!(a["name"], "áurea");
    assert_eq!(a["description"], "Agente · Você · Ativo");
}

#[test]
fn v2_surface_glass_is_opaque_without_transparency_and_passive() {
    for dark in [false, true] {
        let mut h = Harness::new(
            (),
            |_, cx| {
                Surface::glass("glass", text("Conteúdo longo de exemplo").wrap())
                    .reduced_transparency(cx.reduced_transparency)
                    .build(&theme(cx))
            },
            (360., 160.),
            dark,
        );
        let tone = Theme::new(dark, Accent::Blue).tone();
        let original = h.inspect("glass").unwrap();
        ceq(original.fill, tone.glass, "normal glass");
        assert!(original.backdrop_blur > 0.);
        assert!(!original.focusable);
        h.reduced_transparency(true);
        h.frame(0.);
        let tok::Rgba(r, g, b, _) = tone.glass;
        let opaque = h.inspect("glass").unwrap();
        ceq(opaque.fill, tok::Rgba(r, g, b, 255), "C6 glass");
        eq(opaque.backdrop_blur, 0.);
        assert!(!opaque.focusable);
    }
}

#[test]
fn v2_live_explicit_reduced_motion_omits_decorative_loops() {
    let mut h = Harness::new(
        (),
        |_, cx| {
            let t = theme(cx);
            col()
                .child(live_dot_with_motion(
                    "dot",
                    t.tone().live,
                    true,
                    cx.reduced_motion,
                ))
                .child(live_strip_with_motion(
                    &t,
                    "strip",
                    t.tone().accent,
                    cx.reduced_motion,
                ))
        },
        (360., 160.),
        false,
    );
    assert!(h.find("dot-ring").is_some());
    assert!(h.find("strip-sweep").is_some());
    h.reduced_motion(true);
    h.frame(0.);
    assert!(h.find("dot-ring").is_none());
    assert!(h.find("strip-sweep").is_none());
    let segment = h
        .inspect("strip-static")
        .expect("active reduced solid segment");
    eq(segment.rect[2], h.inspect("strip").unwrap().rect[2]);
    ceq(
        segment.fill,
        Theme::new(false, Accent::Blue).tone().accent,
        "reduced segment",
    );
    assert!(!h.find("strip-static").unwrap().moving);
    assert!(h.find("dot").is_some() && h.find("strip").is_some());
    assert!(h.a11y("dot").is_none());
    assert!(h.a11y("strip").is_none());
}

fn tag_view(_: &(), cx: &mut r::Cx<()>) -> r::El {
    bridge::el(col().child(row().child(kind_tag(&theme(&bridge::ctx(cx)), "tag", "Agente"))))
}

/// The type remains visible as a pill after both avatar kinds become circular.
#[test]
fn avatar_kind_tag_measures() {
    let tone = Theme::new(false, Accent::Blue).tone();
    let all = elements((), tag_view, false);
    let (i, tag) = by_key(&all, "tag");
    eq(tag.rect[3], 29.);
    assert!(tag.radius >= 14.5, "pill radius {}", tag.radius);
    ceq(tag.fill, tone.fill, "tag fill");
    let txt = text_child(&all, i);
    assert_eq!(txt.text.as_deref(), Some("Agente"));
    ceq(txt.text_color.unwrap(), tone.text2, "tag text");
    let st = txt.text_style.as_ref().unwrap();
    eq(st.size, 12.);
    eq(st.line_height, 21.);
}

#[derive(Default)]
struct Sup {
    lifted: bool,
    opened: u32,
}
fn surface_view(s: &Sup, cx: &Ctx) -> Node {
    let t = theme(cx);
    col()
        .gap(16.)
        .pad(40.)
        .child(
            Surface::flat_card("card", col().key("card-body").child(text("Cartão")))
                .lifted(s.lifted)
                .on_lift(|s: &mut Sup, on, _| s.lifted = on)
                .action("Abrir detalhes", |s: &mut Sup, _| s.opened += 1)
                .build(&t),
        )
        .child(Surface::tile("tile", col().child(text("Bloco"))).build(&t))
}

/// s.1
#[test]
fn surface_lifts_on_hover() {
    let tone = Theme::new(false, Accent::Blue).tone();
    let mut h = Harness::new(Sup::default(), surface_view, (900., 700.), false);
    let card = h.inspect("card").unwrap();
    eq(card.radius, tok::RADIUS.field);
    ceq(card.fill, tone.card, "card fill");
    let tile = h.inspect("tile").unwrap();
    eq(tile.radius, tok::RADIUS.field);
    assert_eq!(tile.fill, r::Color::TRANSPARENT);
    let c = h.find("card").unwrap();
    let body = h.find("card-body").unwrap().rect;
    eq(body.x, c.rect.x + 14.);
    eq(body.y, c.rect.y + 14.);
    assert_eq!(c.role, "button");
    assert_eq!(c.label, "Abrir detalhes");
    let y0 = c.rect.y;
    let y = |h: &Harness<Sup>| h.find("card").unwrap().rect.y;

    // Pointer: rises 3 on the toggle spring, then settles back when it leaves.
    h.hover("card");
    h.frame(0.05);
    let mid = y(&h);
    assert!(
        y0 - 3. + 0.1 < mid && mid < y0 - 0.1,
        "mid-spring y {mid}, rest {y0}"
    );
    h.frame(1.);
    eq(y(&h), y0 - 3.);
    h.pointer_move(880., 680.);
    h.frame(1.);
    eq(y(&h), y0);

    // Keyboard: Tab lifts it too; Return, Space and a press open it once each.
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("card").unwrap().focus_visible);
    h.frame(1.);
    eq(y(&h), y0 - 3.);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().opened, 1);
    h.key(Key::Space);
    h.frame(0.);
    assert_eq!(h.state().opened, 2);
    h.press("card");
    assert_eq!(h.state().opened, 3);

    // The tile stays put and is not interactive.
    let t0 = h.find("tile").unwrap().rect.y;
    h.hover("tile");
    h.frame(1.);
    eq(h.find("tile").unwrap().rect.y, t0);
    assert!(!h.inspect("tile").unwrap().focusable);

    // Reduced motion: the lift lands on the first frame.
    let mut h = Harness::new(Sup::default(), surface_view, (900., 700.), false);
    h.reduced_motion(true);
    h.pointer_move(880., 680.);
    h.frame(1.);
    let y0 = y(&h);
    h.hover("card");
    h.frame(0.);
    eq(y(&h), y0 - 3.);
}

fn live_view(_: &(), cx: &Ctx) -> Node {
    let tone = theme(cx).tone();
    col()
        .gap(16.)
        .pad(40.)
        .child(live_dot("on", tone.live, true))
        .child(live_dot("off", tone.gray, false))
}

/// l.1
#[test]
fn live_dot_pulses_and_stops_reduced() {
    let tone = Theme::new(false, Accent::Blue).tone();
    let mut h = Harness::new((), live_view, (900., 700.), false);
    let on = h.inspect("on").unwrap();
    eq(on.rect[2], 8.);
    eq(on.rect[3], 8.);
    eq(on.radius, 4.);
    ceq(on.fill, tone.live, "dot fill");
    let ring = h.inspect("on-ring").unwrap();
    eq(ring.rect[2], 16.);
    eq(ring.rect[3], 16.);
    eq(ring.rect[0], on.rect[0] - 4.);
    eq(ring.rect[1], on.rect[1] - 4.);
    ceq(
        ring.border_color.expect("ring border"),
        tone.live,
        "ring border",
    );
    assert!(ring.fill.a < 0.001, "ring is hollow");
    assert!(h.find("on-ring").unwrap().moving);
    h.frame(0.);
    let o = h.inspect("on-ring").unwrap().opacity;
    assert!((o - 0.35).abs() <= 0.05, "start opacity {o}");
    h.frame(1.5);
    let o = h.inspect("on-ring").unwrap().opacity;
    assert!(o > 0.9, "half-period opacity {o}");
    ceq(h.inspect("off").unwrap().fill, tone.gray, "idle dot");
    assert!(h.find("off-ring").is_none());

    let mut h = Harness::new((), live_view, (900., 700.), false);
    h.reduced_motion(true);
    h.frame(0.);
    assert!(!h.find("on-ring").unwrap().moving);
    h.frame(1.5);
    let o = h.inspect("on-ring").unwrap().opacity;
    assert!((o - 0.35).abs() <= 0.05, "reduced opacity {o}");
}

fn strip_view(_: &(), cx: &Ctx) -> Node {
    let t = theme(cx);
    col()
        .pad(40.)
        .child(col().w(300.).child(live_strip(&t, "strip", t.tone().live)))
}

/// l.2
#[test]
fn shimmer_slides_across() {
    let tone = Theme::new(false, Accent::Blue).tone();
    let mut h = Harness::new((), strip_view, (900., 700.), false);
    let strip = h.inspect("strip").unwrap();
    eq(strip.rect[3], 3.);
    eq(strip.rect[2], 300.);
    ceq(strip.fill, tone.fill, "strip track");
    assert!(h.find("strip-sweep").unwrap().moving);
    let segment = h.inspect("strip-segment").expect("solid moving segment");
    eq(segment.rect[2], 105.);
    ceq(segment.fill, tone.live, "strip active segment");
    h.frame(0.6);
    let a = h.find("strip-sweep").unwrap().rect.x;
    h.frame(0.6);
    let b = h.find("strip-sweep").unwrap().rect.x;
    assert!(a < b, "sweep moves right: {a} then {b}");

    let mut h = Harness::new((), strip_view, (900., 700.), false);
    h.reduced_motion(true);
    h.frame(0.);
    assert!(!h.find("strip-sweep").unwrap().moving);
    h.frame(0.6);
    let a = h.find("strip-sweep").unwrap().rect.x;
    h.frame(0.6);
    let b = h.find("strip-sweep").unwrap().rect.x;
    eq(a, b);
    eq(a, h.find("strip").unwrap().rect.x);
}

fn card_y(h: &Harness<Sup>) -> f32 {
    h.find("card").unwrap().rect.y
}

/// Review fix 1: the hit area does not move with the lift.
#[test]
fn surface_stays_lifted_with_pointer_on_bottom_edge() {
    let mut h = Harness::new(Sup::default(), surface_view, (900., 700.), false);
    let c = h.find("card").unwrap().rect;
    let y0 = c.y;
    h.pointer_move(c.x + 20., c.y + c.h - 1.);
    for i in 0..40 {
        h.frame(0.05);
        assert!(h.state().lifted, "dropped at frame {i}");
    }
    eq(card_y(&h), y0 - 3.);
    // A moving pointer re-tests hover at once: the strip under the raised card still counts.
    h.pointer_move(c.x + 30., c.y + c.h - 1.);
    h.frame(1.);
    assert!(
        h.state().lifted,
        "dropped after the pointer moved along the bottom edge"
    );
}

/// Review fix 2: lifted = hovered or focus-visible.
#[test]
fn surface_stays_lifted_on_focus_after_pointer_leaves() {
    let mut h = Harness::new(Sup::default(), surface_view, (900., 700.), false);
    h.key(Key::Tab);
    h.frame(1.);
    assert!(h.state().lifted);
    h.hover("card");
    h.frame(1.);
    h.pointer_move(880., 680.);
    h.frame(1.);
    assert!(h.find("card").unwrap().focus_visible);
    assert!(h.state().lifted, "focus is still visible");
}

/// Symmetric: losing focus while the pointer is still inside keeps the lift.
#[test]
fn surface_stays_lifted_on_hover_after_focus_is_lost() {
    // A second focusable below, so Tab can move focus off the card without moving the pointer.
    fn view(s: &Sup, cx: &Ctx) -> Node {
        let t = theme(cx);
        col().child(surface_view(s, cx)).child(
            Surface::tile("other", col())
                .action("Outro", |_: &mut Sup, _| {})
                .build(&t),
        )
    }
    let mut h = Harness::new(Sup::default(), view, (900., 700.), false);
    h.hover("card");
    h.key(Key::Tab);
    h.frame(1.);
    assert!(h.find("card").unwrap().focus_visible);
    h.key(Key::Tab);
    h.frame(1.);
    assert!(!h.find("card").unwrap().focused, "focus must be gone");
    assert!(h.state().lifted, "pointer is still inside");
    h.pointer_move(880., 680.);
    h.frame(1.);
    assert!(!h.state().lifted, "pointer left too");
}

/// Review B1: a card without `action` lifted by focus-visible on a control inside stays lifted
/// when the pointer enters and leaves (`:hover, :focus-within`).
#[test]
fn surface_stays_lifted_on_inner_focus_after_pointer_leaves() {
    fn view(s: &Sup, cx: &Ctx) -> Node {
        let t = theme(cx);
        col().gap(16.).pad(40.).child(
            Surface::flat_card(
                "card",
                col()
                    .child(text("C"))
                    .child(Button::row("inner", "Interno").build(&t)),
            )
            .lifted(s.lifted)
            .on_lift(|s: &mut Sup, on, _| s.lifted = on)
            .build(&t),
        )
    }
    let mut h = Harness::new(Sup::default(), view, (900., 700.), false);
    h.key(Key::Tab);
    h.frame(1.);
    assert!(
        h.find("inner").unwrap().focus_visible,
        "setup: Tab reaches the inner control"
    );
    assert!(h.state().lifted, "setup: inner focus lifts");
    h.hover("card");
    h.frame(1.);
    h.pointer_move(880., 680.);
    h.frame(1.);
    assert!(h.find("inner").unwrap().focus_visible);
    assert!(h.state().lifted, "focus is still visible inside");
    h.press_at(880., 680.);
    h.frame(1.);
    assert!(!h.find("inner").unwrap().focused);
    assert!(!h.state().lifted, "pointer outside and focus gone");
}

#[test]
fn surface_on_lift_false_when_focus_is_lost() {
    let mut h = Harness::new(Sup::default(), surface_view, (900., 700.), false);
    h.key(Key::Tab);
    h.frame(1.);
    assert!(h.state().lifted);
    h.press_at(880., 680.);
    h.frame(1.);
    assert!(!h.find("card").unwrap().focused);
    assert!(!h.state().lifted);
}

#[test]
fn surface_has_no_shadow_at_rest_or_lifted() {
    let mut h = Harness::new(Sup::default(), surface_view, (900., 700.), false);
    let got = |h: &Harness<Sup>| -> Vec<(f32, f32, f32, f32)> {
        h.shadows("card")
            .iter()
            .map(|s| (s.x, s.y, s.blur, s.spread))
            .collect()
    };
    assert!(got(&h).is_empty());
    h.hover("card");
    h.frame(1.);
    assert!(got(&h).is_empty());
}

#[test]
fn surface_and_live_in_the_dark_theme() {
    let tone = Theme::new(true, Accent::Blue).tone();
    let h = Harness::new(Sup::default(), surface_view, (900., 700.), true);
    ceq(h.inspect("card").unwrap().fill, tone.card, "dark card");
    assert_eq!(h.inspect("tile").unwrap().fill, r::Color::TRANSPARENT);
    let h = Harness::new((), live_view, (900., 700.), true);
    ceq(h.inspect("on").unwrap().fill, tone.live, "dark live dot");
    ceq(h.inspect("off").unwrap().fill, tone.gray, "dark idle dot");
    ceq(
        h.inspect("on-ring").unwrap().border_color.unwrap(),
        tone.live,
        "dark ring",
    );
}

#[derive(Default)]
struct Stale {
    show: bool,
    lifted: bool,
}
fn stale_view(s: &Stale, cx: &Ctx) -> Node {
    let t = theme(cx);
    let card = if s.show {
        Surface::flat_card("card", col().child(text("C")))
            .lifted(s.lifted)
            .on_lift(|s: &mut Stale, on, _| s.lifted = on)
            .action("x", |_: &mut Stale, _| {})
            .build(&t)
    } else {
        col()
    };
    col().gap(16.).pad(40.).child(card).child(
        Surface::tile("other", col().child(text("o")))
            .action("Outro", |_: &mut Stale, _| {})
            .build(&t),
    )
}

/// A hovered card that unmounts gets no leave event: the remounted card must not stay lifted.
#[test]
fn surface_unmounted_hover_does_not_stick() {
    let st = Stale {
        show: true,
        lifted: false,
    };
    let mut h = Harness::new(st, stale_view, (900., 700.), false);
    h.hover("card");
    h.frame(1.);
    assert!(h.state().lifted, "setup: hover lifts");
    h.update(|s, _| {
        s.show = false;
        s.lifted = false;
    });
    h.frame(1.);
    h.pointer_move(880., 680.);
    h.frame(1.);
    h.update(|s, _| s.show = true);
    h.frame(1.);
    assert!(h.find("card").is_some());
    assert!(!h.state().lifted, "fresh card, pointer outside");
    h.key(Key::Tab);
    h.frame(1.);
    assert!(h.state().lifted, "focus-visible lifts");
    h.key(Key::Tab);
    h.frame(1.);
    assert!(!h.find("card").unwrap().focused);
    assert!(!h.state().lifted, "pointer outside and focus left: no lift");
}

fn row_view(_: &Sup, cx: &Ctx) -> Node {
    let t = theme(cx);
    let a = Surface::flat_card("a", col().key("a-body").child(text("A")))
        .on_lift(|s: &mut Sup, on, _| s.lifted = on)
        .action("A", |_: &mut Sup, _| {})
        .build(&t);
    let b = Surface::flat_card("b", col().child(text("Bbbbbbbbbbbb"))).build(&t);
    let tall = r::col().key("tall").h(700.);
    Node::from_el(
        r::row()
            .w(600.)
            .gap(10.)
            .child(a.el.grow(1.))
            .child(b.el)
            .child(tall),
    )
}

/// Equal-height grids: a card with `on_lift` stretches in a row exactly like one without.
#[test]
fn surface_on_lift_card_stretches_in_a_row() {
    let h = Harness::new(Sup::default(), row_view, (900., 700.), false);
    let (a, b) = (h.find("a").unwrap().rect, h.find("b").unwrap().rect);
    eq(b.h, 700.);
    eq(a.h, b.h);
    eq(a.y, b.y);
}

fn grid_col_view(_: &Sup, cx: &Ctx) -> Node {
    let t = theme(cx);
    let a = Surface::flat_card("a", col().child(text("A")))
        .on_lift(|s: &mut Sup, on, _| s.lifted = on)
        .build(&t);
    Node::from_el(r::col().child(r::col().w(300.).h(400.).child(a.el.grow(1.))))
}

/// Grown inside a column the card fills the slot.
#[test]
fn surface_on_lift_card_grows_in_a_column() {
    let h = Harness::new(Sup::default(), grid_col_view, (900., 700.), false);
    eq(h.find("a").unwrap().rect.h, 400.);
}

#[derive(Default)]
struct Inner {
    lifted: bool,
    hovered: bool,
    pressed: u32,
}
fn inner_view(_: &Inner, cx: &Ctx) -> Node {
    let t = theme(cx);
    let body = r::col().child(
        r::col()
            .key("in")
            .h(20.)
            .on_hover_change(|s: &mut Inner, on, _| s.hovered = on)
            .on_press(|s: &mut Inner| s.pressed += 1),
    );
    col().pad(40.).child(
        Surface::flat_card("card", Node::from_el(body))
            .on_lift(|s: &mut Inner, on, _| s.lifted = on)
            .build(&t),
    )
}

/// The hover pad sits under the content: a control inside the card keeps its hover and press.
#[test]
fn surface_on_lift_content_keeps_its_hover_and_presses() {
    let mut h = Harness::new(Inner::default(), inner_view, (900., 700.), false);
    h.hover("in");
    h.frame(1.);
    assert!(h.state().lifted);
    assert!(
        h.state().hovered,
        "the control under the pointer is hovered"
    );
    h.press("in");
    assert_eq!(h.state().pressed, 1);
}

#[derive(Default)]
struct Lay {
    on: bool,
    case: u8,
}
fn lay_card(s: &Lay, key: &str, long: bool, t: &Theme) -> r::El {
    let words = if long {
        "Um texto bem longo que precisa quebrar em varias linhas dentro do cartao estreito para variar a altura"
    } else {
        "A"
    };
    let c = Surface::flat_card(key, col().child(text(words)));
    let c = if s.on {
        c.on_lift(|_: &mut Lay, _, _| {})
    } else {
        c
    };
    c.build(t).el
}
fn lay_view(s: &Lay, cx: &Ctx) -> Node {
    let t = theme(cx);
    let card = |k: &str, long: bool| lay_card(s, k, long, &t);
    Node::from_el(match s.case {
        // Equal grow beside a plain card.
        0 => r::row().gap(10.).child(card("a", false).grow(1.)).child(
            Surface::flat_card("b", col().child(text("A")))
                .build(&t)
                .el
                .grow(1.),
        ),
        // Cross-axis centre and end beside a taller sibling.
        1 => r::row()
            .w(600.)
            .items_center()
            .child(card("a", false))
            .child(r::col().key("tall").h(400.)),
        2 => r::row()
            .items_end()
            .child(card("a", false))
            .child(r::col().key("tall").h(400.)),
        // Grow weights 1:2 in a fixed column.
        3 => r::col()
            .w(400.)
            .h(600.)
            .gap(8.)
            .child(card("a", false).grow(1.))
            .child(card("b", false))
            .child(card("c", true).grow(2.))
            .child(r::col().key("foot").h(20.)),
        // A caller's max height.
        _ => r::col()
            .w(500.)
            .gap(8.)
            .child(card("e", false).max_h(30.))
            .child(card("f", false).w_full()),
    })
}

/// A card with `on_lift` lays out exactly as the plain card (the v2 shape-token layout numbers).
#[test]
fn surface_on_lift_card_lays_out_like_a_plain_card() {
    let want: [(u8, &str, [f32; 4]); 10] = [
        (0, "a", [0., 0., 445., 800.]),
        (0, "b", [455., 0., 445., 800.]),
        (1, "a", [0., 375.5, 37.59375, 49.]),
        (2, "a", [0., 751., 37.59375, 49.]),
        (3, "a", [0., 0., 900., 245.]),
        (3, "b", [0., 253., 900., 49.]),
        (3, "c", [0., 310., 900., 462.]),
        (4, "e", [0., 0., 900., 30.]),
        (4, "f", [0., 38., 900., 49.]),
        (2, "tall", [37.59375, 400., 0., 400.]),
    ];
    let mut off = Vec::new();
    for on in [false, true] {
        for (case, key, rect) in want {
            let h = Harness::new(Lay { on, case }, lay_view, (900., 800.), false);
            let r = h.find(key).unwrap().rect;
            let got = [r.x, r.y, r.w, r.h];
            if got.iter().zip(rect).any(|(g, w)| (g - w).abs() > 0.1) {
                off.push(format!("case {case} {key} on={on}: {got:?} != {rect:?}"));
            }
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}
