//! L13: CountUp (R5 count-up 1), Ring (ring 4), Toast (toast 4) and RollClock (roll-clock 2).
use super::*;
use crate::testing::Harness;
use sync_labs_ui_core::notice::Notices;
use sync_labs_ui_core::tween::Tween;
use sync_labs_ui_tokens as tok;

fn eq(a: f32, b: f32) {
    assert!((a - b).abs() <= 0.5, "{a} != {b}")
}
fn theme(cx: &Ctx) -> Theme {
    Theme::new(cx.system_dark, Accent::Blue)
}

// ---- CountUp ----

#[derive(Default)]
struct Counts {
    now: f64,
    n: Option<Tween>,
}
fn counts_view(s: &Counts, cx: &Ctx) -> Node {
    let t = theme(cx);
    let shown = s.n.map(|n| n.value(s.now, false).round() as u64);
    let target = s.n.map_or(0, |n| n.target() as u64);
    col()
        .child(
            CountUp::new("cu-a", 108)
                .label("Concluídas")
                .build(&t)
                .key("cu-a"),
        )
        .child(CountUp::new("cu-b", 999).build(&t).key("cu-b"))
        .child(
            CountUp::new("cu-n", target)
                .shown(shown.unwrap_or(target))
                .label("Em andamento")
                .reduced_motion(cx.reduced_motion)
                .build(&t)
                .key("cu-n"),
        )
}
fn counts_poll(s: &mut Counts, now: f64, tx: &mut Tx<'_>) -> bool {
    s.now = now;
    let moving = s.n.is_some_and(|n| !n.settled(now));
    if moving {
        tx.wake_after(0.);
    }
    true
}

#[test]
fn count_up_is_tabular_and_announces_only_the_target() {
    let h = Harness::new(Counts::default(), counts_view, (400., 300.), false);
    let (a, b) = (h.inspect("cu-a").unwrap(), h.inspect("cu-b").unwrap());
    eq(a.rect[2], b.rect[2]);
    let st = a.text_style.as_ref().unwrap();
    let n = tok::TYPE.number;
    assert_eq!(
        (st.size, st.weight, st.line_height),
        (n.size, f32::from(n.weight), n.line)
    );
    assert!((st.tracking - n.tracking).abs() < 1e-3);
    assert_eq!(a.text.as_deref(), Some("108"));
    assert_eq!(a.label.as_deref(), Some("Concluídas: 108"));
    assert_eq!(b.label.as_deref(), Some("999"));
}

#[test]
fn count_up_counts_from_zero_on_open_and_from_shown_on_change() {
    let mut h =
        Harness::new(Counts::default(), counts_view, (400., 300.), false).with_poll(counts_poll);
    let d = f64::from(tok::TWEEN.count);
    h.update(|s, tx| {
        let mut n = Tween::new(0.);
        n.retarget(9., tx.clock(), d);
        s.n = Some(n);
    });
    h.frame(0.);
    let f = h.find("cu-n").unwrap();
    assert_eq!(
        (f.text.as_str(), f.label.as_str()),
        ("0", "Em andamento: 9")
    );
    h.frame(d / 2.);
    assert_eq!(h.find("cu-n").unwrap().text, "8", "9 × 0.875 rounded");
    h.frame(d / 2.);
    assert_eq!(h.find("cu-n").unwrap().text, "9");
    h.update(|s, tx| s.n.as_mut().unwrap().retarget(12., tx.clock(), d));
    h.frame(d / 4.);
    let mid: u64 = h.find("cu-n").unwrap().text.parse().unwrap();
    assert!((10..12).contains(&mid), "mid climb {mid}");
    assert_eq!(h.find("cu-n").unwrap().label, "Em andamento: 12");
}

#[test]
fn count_up_lands_at_once_under_reduced_motion() {
    let mut h =
        Harness::new(Counts::default(), counts_view, (400., 300.), false).with_poll(counts_poll);
    h.reduced_motion(true);
    h.update(|s, tx| {
        let mut n = Tween::new(0.);
        n.retarget(9., tx.clock(), f64::from(tok::TWEEN.count));
        s.n = Some(n);
    });
    h.frame(0.);
    assert_eq!(
        h.find("cu-n").unwrap().text,
        "9",
        "final on the first frame"
    );
}

// ---- Ring ----

#[derive(Default)]
struct Rings {
    now: f64,
    week: Option<Tween>,
}
fn rings_view(s: &Rings, cx: &Ctx) -> Node {
    let t = theme(cx);
    let (shown, target) = s.week.map_or((0.64, 0.64), |w| {
        (w.value(s.now, false) as f32, w.target() as f32)
    });
    col()
        .gap(8.)
        .child(
            Ring::new("rg-l", target, RingSize::Large, "Semana")
                .shown(shown)
                .on_tile(true)
                .reduced_motion(cx.reduced_motion)
                .build(&t)
                .key("rg-l"),
        )
        .child(
            Ring::new("rg-s", 0.4, RingSize::Small, "Projeto Alfa")
                .build(&t)
                .key("rg-s"),
        )
        .child(
            Ring::new("rg-full", 1., RingSize::Large, "Cheio")
                .build(&t)
                .key("rg-full"),
        )
        .child(
            Ring::new("rg-99", 0.99, RingSize::Small, "Quase")
                .build(&t)
                .key("rg-99"),
        )
}
fn rings_poll(s: &mut Rings, now: f64, tx: &mut Tx<'_>) -> bool {
    s.now = now;
    if s.week.is_some_and(|w| !w.settled(now)) {
        tx.wake_after(0.);
    }
    true
}

#[test]
fn ring_sizes_and_range_value() {
    let h = Harness::new(Rings::default(), rings_view, (400., 600.), false);
    for (key, [s, _]) in [
        ("rg-l", tok::SIZE.ring_large),
        ("rg-s", tok::SIZE.ring_small),
    ] {
        let r = h.find(key).unwrap().rect;
        eq(r.w, s);
        eq(r.h, s);
    }
    let a = h.a11y("rg-s").unwrap();
    // ARIA progressbar is AccessKit's progress indicator.
    assert_eq!(a["role"], "progress-indicator", "{a}");
    assert_eq!(h.find("rg-s").unwrap().label, "Projeto Alfa");
    assert_eq!(h.find("rg-s-label").unwrap().text, "40%");
    assert_eq!(a["range"][0], 40.0, "reader hears the value: {a}");
    // Track and arc widths are the tokens; the arc keeps its round cap inside the value.
    let [s, w] = tok::SIZE.ring_large;
    let r = (s - w) / 2.;
    assert_eq!(ring::arc(0., r, w), None, "0%: no arc");
    let (start, sweep) = ring::arc(0.5, r, w).unwrap();
    assert!((start - (w / 2.) / r).abs() < 1e-4);
    assert!((sweep * r - (std::f32::consts::TAU * r * 0.5 - w)).abs() < 1e-3);
    let (_, s99) = ring::arc(0.99, r, w).unwrap();
    assert!(
        s99 + 2. * (w / 2.) / r < std::f32::consts::TAU,
        "99% leaves a gap"
    );
    assert_eq!(
        ring::arc(1., r, w),
        Some((0., std::f32::consts::TAU)),
        "100% closes"
    );
    let (_, tiny) = ring::arc(0.03, r, w).unwrap();
    assert!(tiny > 0., "3% still shows a dot");
}

#[test]
fn ring_mid_tween_between_and_reduced_final() {
    let mut h =
        Harness::new(Rings::default(), rings_view, (400., 600.), false).with_poll(rings_poll);
    let d = f64::from(tok::TWEEN.ring);
    h.update(|s, tx| {
        let mut w = Tween::new(0.4);
        w.retarget(0.7, tx.clock(), d);
        s.week = Some(w);
    });
    h.frame(0.);
    assert_eq!(h.find("rg-l-label").unwrap().text, "40%");
    h.frame(d / 2.);
    let mid: u32 = h
        .find("rg-l-label")
        .unwrap()
        .text
        .trim_end_matches('%')
        .parse()
        .unwrap();
    assert!(mid > 40 && mid < 70, "between: {mid}");
    h.frame(d / 2.);
    assert_eq!(h.find("rg-l-label").unwrap().text, "70%");

    let mut h =
        Harness::new(Rings::default(), rings_view, (400., 600.), false).with_poll(rings_poll);
    h.reduced_motion(true);
    h.update(|s, tx| {
        let mut w = Tween::new(0.);
        w.retarget(0.64, tx.clock(), d);
        s.week = Some(w);
    });
    h.frame(0.);
    assert_eq!(
        h.find("rg-l-label").unwrap().text,
        "64%",
        "final on the first frame"
    );
}

#[test]
fn ring_full_turns_live_with_check() {
    let h = Harness::new(Rings::default(), rings_view, (400., 600.), false);
    let q = Theme::new(false, Accent::Blue).tone();
    assert!(h.find("rg-full-label").is_none(), "100%: no percentage");
    let check = h.inspect("rg-full-check").unwrap();
    eq(check.rect[2], 24.);
    assert_eq!(ring::paint(q, 1., false), (q.tile, q.live, q.green_text));
    assert_eq!(ring::paint(q, 0.99, true), (q.page, q.accent, q.text));
    assert_eq!(
        ring::paint(q, 0.995, false).1,
        q.accent,
        "only actual completion turns green"
    );
    assert_eq!(ring::paint(q, 1.0, false).1, q.live);
}

// ---- Toast ----

#[derive(Default)]
struct Toasts {
    now: f64,
    notices: Notices<&'static str>,
    reverted: Vec<&'static str>,
}
fn toasts_view(s: &Toasts, cx: &Ctx) -> Node {
    let t = theme(cx);
    let mut layer = Vec::new();
    let toasts = s.notices.visible().iter().map(|n| {
        let id = n.id();
        let key = format!("t-{id}");
        let toast = if n.undone() {
            Toast::new(&key, format!("Desfeito: {} voltou", n.item()))
        } else {
            Toast::new(&key, format!("{} concluída", n.item()))
                .action("Desfazer", move |s: &mut Toasts, tx: &mut Tx<'_>| {
                    let now = tx.clock();
                    if let Some(item) = s.notices.undo(id, now).copied() {
                        s.reverted.push(item);
                    }
                })
                .remaining(n.fraction(s.now) as f32)
        };
        toast
            .on_hold(move |s: &mut Toasts, held, tx: &mut Tx<'_>| {
                let now = tx.clock();
                s.notices.hold(id, held, now)
            })
            .build(&t)
    });
    toast_stack("toasts", toasts, cx.reduced_motion, &mut layer);
    root(col().w_full().h_full(), layer)
}
fn toasts_poll(s: &mut Toasts, now: f64, tx: &mut Tx<'_>) -> bool {
    s.now = now;
    s.notices.tick(now);
    if !s.notices.visible().is_empty() {
        tx.wake_after(0.);
    }
    true
}
fn toasts(items: &[&'static str]) -> Harness<Toasts> {
    let mut h =
        Harness::new(Toasts::default(), toasts_view, (800., 600.), false).with_poll(toasts_poll);
    for &i in items {
        h.update(|s, tx| {
            s.notices.show(i, tx.clock());
        });
    }
    // Past the 0.3 s entrance: rects are at rest.
    h.frame(0.5);
    h
}

#[test]
fn toast_action_by_pointer_and_tab() {
    let mut h = toasts(&["ALF-15"]);
    let pill = h.inspect("t-1").unwrap();
    let q = Theme::new(false, Accent::Blue).tone();
    eq(pill.radius, tok::RADIUS.card);
    assert!(pill.rect[3] >= tok::SIZE.round_button + 2. * tok::SPACE.s - 0.5);
    assert_eq!(pill.fill, crate::theme::colour(q.toast_bg));
    // Centred, its foot 28 above the window's.
    eq(pill.rect[1] + pill.rect[3], 600. - tok::SIZE.toast_bottom);
    eq(pill.rect[0] + pill.rect[2] / 2., 400.);
    assert_eq!(h.find("t-1-text").unwrap().text, "ALF-15 concluída");
    let region = h.a11y("toasts").unwrap();
    assert_eq!(region["role"], "status");
    assert_eq!(region["states"][0], "live-polite", "{region}");
    h.key(crate::testing::Key::Tab);
    h.frame(0.);
    let undo = h.find("t-1-undo").unwrap();
    assert!(undo.focused && undo.focus_visible, "Desfazer by Tab");
    h.key(crate::testing::Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().reverted, ["ALF-15"]);
    assert_eq!(h.find("t-1-text").unwrap().text, "Desfeito: ALF-15 voltou");
    assert!(h.find("t-1-undo").is_none() && h.find("t-1-line").is_none());

    let mut h = toasts(&["ALF-16"]);
    h.press("t-1-undo");
    assert_eq!(h.state().reverted, ["ALF-16"], "by pointer");
}

#[test]
fn toast_pill_is_opt_in_with_named_close_and_timer() {
    let mut h = Harness::new(
        false,
        |s, cx| {
            let t = Theme::new(cx.system_dark, Accent::Blue);
            let mut layer = vec![];
            if !*s {
                let toast = Toast::new("pill", "Notice")
                    .pill(true)
                    .remaining(0.5)
                    .close("Close", |s: &mut bool, _| *s = true)
                    .build(&t);
                toast_stack("stack", [toast], true, &mut layer);
            }
            root(col(), layer)
        },
        (360., 400.),
        false,
    );
    let pill = h.inspect("pill").unwrap();
    assert!(pill.radius >= pill.rect[3] / 2.);
    assert_eq!(h.a11y("pill-close").unwrap()["name"], "Close");
    assert!(h.find("pill-line").is_some());
    h.key(crate::testing::Key::Tab);
    h.frame(0.);
    h.key(crate::testing::Key::Enter);
    h.frame(0.);
    assert!(*h.state());
}

#[test]
fn toast_pill_long_close_label_fits_narrow_view() {
    let label = "DismissThisExtremelyLongUnbrokenNotificationLabel";
    let mut h = Harness::new(
        false,
        move |_, cx| {
            let t = Theme::new(cx.system_dark, Accent::Blue);
            let mut layer = vec![];
            let toast = Toast::new("pill", "Notice")
                .pill(true)
                .close(
                    "DismissThisExtremelyLongUnbrokenNotificationLabel",
                    |s: &mut bool, _| *s = true,
                )
                .build(&t);
            toast_stack("stack", [toast], true, &mut layer);
            root(col(), layer)
        },
        (180., 400.),
        false,
    );
    let pill = h.find("pill").unwrap().rect;
    let close = h.find("pill-close").unwrap().rect;
    assert!(pill.x >= 0. && pill.x + pill.w <= 180.5);
    assert!(close.x >= pill.x && close.x + close.w <= pill.x + pill.w + 0.5);
    assert_eq!(h.a11y("pill-close").unwrap()["name"], label);
    h.press("pill-close");
    assert!(*h.state());
}

#[test]
fn toast_expires_after_4_s_with_notice() {
    let mut h = toasts(&["ALF-15"]);
    let w = h.find("t-1").unwrap().rect.w;
    h.frame(0.5);
    let line = h.inspect("t-1-line").unwrap();
    eq(line.rect[2], line.target[2]);
    eq(line.rect[2], w * 0.75);
    eq(h.find("t-1-line").unwrap().rect.h, tok::SPACE.xxs);
    h.frame(2.95);
    assert!(h.find("t-1").is_some(), "still there at 3.95 s");
    h.frame(0.1);
    assert!(h.find("t-1").is_none(), "gone at 4.05 s");
}

#[test]
fn toast_stacks_three_undo_shows_done_and_hover_pauses() {
    let mut h = toasts(&["a", "b", "c", "d"]);
    assert!(h.find("t-1").is_none(), "the fourth drops the oldest");
    let ys: Vec<f32> = (2..=4)
        .map(|i| h.find(&format!("t-{i}")).unwrap().rect.y)
        .collect();
    assert!(
        ys[0] < ys[1] && ys[1] < ys[2],
        "newest at the bottom: {ys:?}"
    );
    h.press("t-2-undo");
    assert_eq!(h.find("t-2-text").unwrap().text, "Desfeito: b voltou");
    // The pointer still rests on it (a hold); off it, "Desfeito" runs its 2 s.
    h.pointer_move(5., 5.);
    h.frame(0.);
    h.frame(1.99);
    assert!(h.find("t-2").is_some());
    h.frame(0.05);
    assert!(h.find("t-2").is_none(), "Desfeito lasts 2 s");
    // Pointer over a notice holds its time.
    h.hover("t-4");
    h.frame(10.);
    assert!(h.find("t-4").is_some(), "held while hovered");
    assert!(h.find("t-3").is_none(), "the others run");
}

#[test]
fn toast_keyboard_focus_holds_the_notice() {
    let mut h = toasts(&["a"]);
    h.key(crate::testing::Key::Tab);
    h.frame(0.);
    assert!(h.find("t-1-undo").unwrap().focus_visible, "Desfazer by Tab");
    h.frame(10.);
    assert!(h.find("t-1").is_some(), "held by keyboard focus");
}

#[test]
fn toast_undo_by_keyboard_leaves_no_focus_on_the_next_notice() {
    let mut h = toasts(&["a", "b"]);
    h.key(crate::testing::Key::Tab);
    h.frame(0.);
    assert!(h.find("t-1-undo").unwrap().focused);
    h.key(crate::testing::Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().reverted, ["a"]);
    // The accepted HTML drops focus with the button: the second notice runs out on its own.
    h.frame(6.);
    assert!(
        h.find("t-1").is_none() && h.find("t-2").is_none(),
        "both gone after 6 s"
    );
    h.key(crate::testing::Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().reverted, ["a"], "a second Return undoes nothing");
}

#[test]
fn toast_reduced_motion_has_no_travel() {
    let mut h = toasts(&[]);
    h.reduced_motion(true);
    h.update(|s, tx| {
        s.notices.show("x", tx.clock());
    });
    h.frame(0.);
    let p = h.find("t-1").unwrap();
    assert!(
        !p.moving && (p.opacity - 1.).abs() < 1e-3,
        "whole on its first frame"
    );
}

// ---- RollClock ----

struct Clock {
    secs: u64,
}
fn clock_view(s: &Clock, cx: &Ctx) -> Node {
    let t = theme(cx);
    let text = sync_labs_ui_core::mmss::format(s.secs);
    col()
        .gap(8.)
        .child(RollClock::new("ck", &text, ClockSize::Small, "trabalhando há 12 minutos").build(&t))
        .child(
            RollClock::new("ckl", &text, ClockSize::Large, "trabalhando há 12 minutos").build(&t),
        )
}
fn glyphs(h: &Harness<Clock>, key: &str, at: usize) -> Vec<crate::testing::Found> {
    let prefix = format!("{key}-g{at}.");
    h.all()
        .into_iter()
        .filter(|f| f.key.starts_with(&prefix))
        .collect()
}

#[test]
fn roll_clock_sizes_and_label_without_seconds() {
    let h = Harness::new(Clock { secs: 723 }, clock_view, (400., 300.), false);
    let q = Theme::new(false, Accent::Blue).tone();
    for (key, ty, ink) in [
        ("ck", tok::TYPE.clock, q.text2),
        ("ckl", tok::TYPE.clock_l, q.text),
    ] {
        let row = h.find(key).unwrap();
        assert_eq!(row.label, "trabalhando há 12 minutos");
        eq(row.rect.h, ty.line);
        let g = h.inspect(&glyphs(&h, key, 0)[0].key).unwrap();
        let st = g.text_style.as_ref().unwrap();
        assert_eq!((st.size, st.weight), (ty.size, f32::from(ty.weight)));
        assert_eq!(g.text_color, Some(crate::theme::colour(ink)));
        assert_eq!(g.text.as_deref(), Some("3"));
    }
    let shown: String = (0..5)
        .rev()
        .map(|i| {
            glyphs(&h, "ck", i)
                .first()
                .map_or(":".into(), |g| g.text.clone())
        })
        .collect();
    assert_eq!(shown, "12:03");
}

#[test]
fn roll_clock_boxes_each_digit() {
    let h = Harness::new(Clock { secs: 723 }, clock_view, (400., 300.), false);
    let q = Theme::new(false, Accent::Blue).tone();
    let boxes: Vec<_> = (0..5)
        .filter_map(|i| h.inspect(&format!("ckl-d{i}")))
        .collect();
    assert_eq!(boxes.len(), 4, "four digit boxes, no box on ':'");
    for b in &boxes {
        assert_eq!(b.fill, crate::theme::colour(q.fill));
        eq(b.radius, tok::RADIUS.check);
        eq(b.rect[3], tok::TYPE.clock_l.line);
    }
    // Right to left: seconds ones, seconds tens, then minutes, 2 apart.
    let (d0, d1) = (boxes[0].rect, boxes[1].rect);
    eq(d1[0] + d1[2] + tok::SPACE.xxs, d0[0]);
    let g = h.find(&glyphs(&h, "ckl", 0)[0].key).unwrap().rect;
    eq(d0[2], g.w + 2. * tok::SPACE.xxs);
}

#[test]
fn roll_clock_two_glyphs_mid_commit_and_crossfade_reduced() {
    for reduced in [false, true] {
        let mut h = Harness::new(Clock { secs: 9 }, clock_view, (400., 300.), false);
        h.reduced_motion(reduced);
        h.update(|s, _| s.secs = 10);
        h.frame(0.1);
        let mid = glyphs(&h, "ck", 0);
        assert_eq!(mid.len(), 2, "old and new glyph mid-change ({reduced})");
        let ys: Vec<f32> = mid.iter().map(|g| g.rect.y).collect();
        if reduced {
            eq(ys[0], ys[1]);
        } else {
            assert!((ys[0] - ys[1]).abs() > 1., "rolls: {ys:?}");
            // Direction: the new digit enters from below, the old one leaves through the top.
            let y_of = |t: &str| mid.iter().find(|g| g.text == t).map(|g| g.rect.y);
            assert!(y_of("0") > y_of("9"), "new glyph below old: {ys:?}");
        }
        assert_eq!(glyphs(&h, "ck", 2).len(), 0, "':' does not roll");
        h.frame(1.);
        let end = glyphs(&h, "ck", 0);
        assert_eq!(end.len(), 1);
        assert_eq!(end[0].text, "0");
        assert_eq!(glyphs(&h, "ck", 1)[0].text, "1");
    }
}

#[test]
fn count_up_long_values_fit_narrow_view_without_losing_digits() {
    let h = Harness::new(
        (),
        |_, cx| {
            col()
                .w(220.)
                .child(CountUp::new("max", u64::MAX).build(&theme(cx)))
        },
        (220., 300.),
        false,
    );
    let value = h.inspect("max").unwrap();
    assert_eq!(value.text.as_deref(), Some("18446744073709551615"));
    assert!(
        value.text_size.unwrap()[0] <= value.rect[2] + 0.5,
        "text {:?}, bounds {:?}",
        value.text_size,
        value.rect
    );
    assert!(!value.text_cut);
}
