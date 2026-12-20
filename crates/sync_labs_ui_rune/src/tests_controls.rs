use super::*;
use crate::testing::{Harness, Key};
use rune as r;
use sync_labs_ui_core::choice::Choice;
use sync_labs_ui_tokens as tok;

fn eq(a: f32, b: f32) {
    assert!((a - b).abs() <= 0.5, "{a} != {b}")
}
fn theme(cx: &Ctx) -> Theme {
    Theme::new(cx.system_dark, Accent::Blue)
}
#[test]
fn button_press_runs_once_and_springs() {
    let mut h = Harness::new(
        0,
        |_, cx| {
            col().child(
                Button::accent_round("button", &icons::MAIS, "Nova")
                    .on_press(|s: &mut i32, _| *s += 1)
                    .build(&theme(cx)),
            )
        },
        (100., 100.),
        false,
    );
    h.pointer_move(16., 16.);
    h.pointer_down(16., 16.);
    h.frame(0.05);
    let scale = h.inspect("button").unwrap().scale;
    assert!(scale > 0.949 && scale < 0.999, "press scale {scale}");
    assert_eq!(*h.state(), 0);
    h.pointer_up(16., 16.);
    h.frame(0.05);
    assert_eq!(*h.state(), 1);
    h.frame(1.);
    eq(h.inspect("button").unwrap().scale, 1.);
    h.pointer_down(16., 16.);
    h.frame(0.05);
    h.window_focus(false);
    h.pointer_up(16., 16.);
    h.frame(0.1);
    assert_eq!(*h.state(), 1);
    h.window_focus(true);
    h.reduced_motion(true);
    h.pointer_down(16., 16.);
    h.frame(0.05);
    assert!((h.inspect("button").unwrap().scale - 1.).abs() < 0.01);
    h.pointer_up(16., 16.);
    h.frame(0.1);
    assert_eq!(*h.state(), 2);
}
/// c.1b: press and release follow the accepted calm spring (SPRING.press, no bounce).
#[test]
fn button_press_uses_calm_spring() {
    let mut h = Harness::new(
        0,
        |_, cx| {
            col().child(
                Button::accent_round("button", &icons::MAIS, "Nova")
                    .on_press(|s: &mut i32, _| *s += 1)
                    .build(&theme(cx)),
            )
        },
        (100., 100.),
        false,
    );
    let calm = crate::theme::spring(tok::SPRING.press);
    let scale = |h: &Harness<i32>| h.inspect("button").unwrap().scale;
    h.pointer_move(16., 16.);
    h.pointer_down(16., 16.);
    h.frame(0.05);
    // rune-motion spring.rs:103 closed form, from rest at 1 toward .95.
    let want = calm.sample(1., 0., 0.95, 0.05).0;
    let got = scale(&h);
    assert!(
        (got - want).abs() < 1e-4,
        "down at 0.05 s: {got}, calm spring {want}"
    );
    // No bounce on the way down: the scale never dips below the .95 target.
    let mut low = got;
    for _ in 0..120 {
        h.frame(1. / 120.);
        low = low.min(scale(&h));
    }
    assert!(low >= 0.95 - 1e-4, "press undershoots: low {low}");
    assert!((scale(&h) - 0.95).abs() < 1e-4, "press settles at .95");
    h.pointer_up(16., 16.);
    h.frame(0.05);
    let want = calm.sample(0.95, 0., 1., 0.05).0;
    let got = scale(&h);
    assert!(
        (got - want).abs() < 1e-4,
        "up at 0.05 s: {got}, calm spring {want}"
    );
    let mut peak = got;
    for _ in 0..120 {
        h.frame(1. / 120.);
        peak = peak.max(scale(&h));
    }
    assert!(peak <= 1. + 1e-6, "release overshoots: peak {peak}");
    assert!((scale(&h) - 1.).abs() < 1e-4);
    assert_eq!(*h.state(), 1);
    h.reduced_motion(true);
    h.pointer_down(16., 16.);
    h.frame(1. / 60.);
    assert_eq!(scale(&h), 1., "reduced motion: no press scale");
    h.pointer_up(16., 16.);
    h.frame(1. / 60.);
    assert_eq!(scale(&h), 1.);
    assert_eq!(*h.state(), 2);
}
#[test]
fn button_variants_measure_the_tokens() {
    let mut h = Harness::new(
        0,
        |_, cx| {
            let t = theme(cx);
            col()
                .gap(4.)
                .child(
                    Button::accent_round("round", &icons::MAIS, "Nova")
                        .on_press(|s: &mut i32, _| *s += 1)
                        .build(&t),
                )
                .child(Button::icon("icon", &icons::BUSCAR, "Buscar").build(&t))
                .child(
                    Button::row("row", "Hoje")
                        .leading_icon(&icons::HOJE)
                        .build(&t),
                )
                .child(
                    Button::icon("disabled", &icons::AJUSTES, "Disabled")
                        .disabled(true)
                        .on_press(|s: &mut i32, _| *s += 100)
                        .build(&t),
                )
        },
        (200., 200.),
        false,
    );
    for k in ["round", "icon"] {
        let n = h.inspect(k).unwrap();
        assert_eq!(n.rect[2..], [32., 32.]);
        eq(n.radius, tok::RADIUS.pill);
        assert_eq!(n.role, "button");
    }
    h.key(Key::Tab);
    h.frame(0.01);
    assert!(h.find("round").unwrap().focus_visible);
    h.key(Key::Enter);
    h.frame(0.1);
    assert_eq!(*h.state(), 1);
    h.press("disabled");
    assert_eq!(*h.state(), 1);
    assert!(!h.inspect("disabled").unwrap().focusable);
}
#[derive(Clone, Copy)]
struct SegState {
    n: usize,
    width: f32,
    pad: f32,
    selected: usize,
    tint: bool,
    accent: bool,
}
fn seg_view(s: &SegState, cx: &Ctx) -> Node {
    let t = theme(cx);
    let labels = ["A", "B", "C", "D", "E"];
    let mut seg = Segmented::new("seg", &labels[..s.n], s.selected)
        .width(s.width)
        .label("Options")
        .on_pick(|s: &mut SegState, i, _| s.selected = i);
    if s.tint {
        let tone = t.tone();
        seg = if s.accent {
            seg.tint(tone.accent, tone.on_accent)
        } else {
            seg.tint(tone.orange, tone.on_status)
        }
    } else {
        // Preserve and exercise the historical R1 underline, alongside the v2 track tests below.
        seg = seg.underline();
    }
    col().child(seg.build_with_pad(&t, s.pad))
}
#[test]
fn segmented_thumb_follows_choice() {
    for n in 2..=5 {
        for width in [220., 340.] {
            for pad in [2., 3.] {
                let s = SegState {
                    n,
                    width,
                    pad,
                    selected: 0,
                    tint: false,
                    accent: false,
                };
                let mut h = Harness::new(s, seg_view, (400., 100.), false);
                let check = |h: &Harness<SegState>, selected| {
                    let rect = h.find("seg-indicator").unwrap().rect;
                    let root = h.find("seg").unwrap().rect;
                    let (x, w) = Choice { len: n, selected }.thumb(width, pad);
                    eq(rect.x - root.x, x);
                    eq(rect.w, w);
                    eq(rect.h, 3.);
                };
                check(&h, 0);
                h.press("seg-option-1");
                h.frame(0.05);
                assert_eq!(h.state().selected, 1);
                let x = h.find("seg-indicator").unwrap().rect.x - h.find("seg").unwrap().rect.x;
                let (end, _) = Choice {
                    len: n,
                    selected: 1,
                }
                .thumb(width, pad);
                assert!(x > pad && x < end);
                h.frame(1.);
                check(&h, 1);
                h.reduced_motion(true);
                h.press("seg-option-0");
                h.frame(0.01);
                check(&h, 0);
            }
        }
    }
}
#[test]
fn segmented_keyboard_and_roles() {
    let s = SegState {
        n: 3,
        width: 220.,
        pad: 2.,
        selected: 1,
        tint: false,
        accent: false,
    };
    let mut h = Harness::new(s, seg_view, (300., 100.), false);
    assert_eq!(h.inspect("seg").unwrap().role, "radiogroup");
    for i in 0..3 {
        let n = h.inspect(&format!("seg-option-{i}")).unwrap();
        assert_eq!(n.role, "radio");
        assert_eq!(n.item_selected, i == 1);
    }
    h.key(Key::Tab);
    h.frame(0.01);
    assert!(h.find("seg-option-1").unwrap().focused);
    h.key(Key::Right);
    h.frame(0.01);
    assert_eq!(h.state().selected, 2);
    h.key(Key::Right);
    h.frame(0.01);
    assert_eq!(h.state().selected, 0);
    h.key(Key::Left);
    h.frame(0.01);
    assert_eq!(h.state().selected, 2);
}
#[test]
fn segmented_status_tint() {
    for dark in [false, true] {
        {
            let s = SegState {
                n: 2,
                width: 220.,
                pad: 2.,
                selected: 0,
                tint: false,
                accent: false,
            };
            let h = Harness::new(s, seg_view, (300., 100.), dark);
            let q = Theme::new(dark, Accent::Blue).tone();
            assert_eq!(
                h.inspect("seg").unwrap().fill,
                r::Color::TRANSPARENT,
                "track"
            );
            assert_eq!(
                h.inspect("seg-indicator").unwrap().fill,
                theme::colour(q.accent)
            );
            assert_eq!(
                h.inspect("seg-label-0").unwrap().text_color,
                Some(theme::colour(q.accent_text))
            );
            assert_eq!(
                h.inspect("seg-label-1").unwrap().text_color,
                Some(theme::colour(q.text2))
            );
        }
        for accent in [false, true] {
            let s = SegState {
                n: 2,
                width: 220.,
                pad: 2.,
                selected: 0,
                tint: true,
                accent,
            };
            let h = Harness::new(s, seg_view, (300., 100.), dark);
            let t = Theme::new(dark, Accent::Blue);
            let q = t.tone();
            let (fill, ink) = if accent {
                (q.accent, q.on_accent)
            } else {
                (q.orange, q.on_status)
            };
            assert_eq!(
                h.inspect("seg-indicator").unwrap().fill,
                theme::colour(fill)
            );
            assert_eq!(
                h.inspect("seg-label-0").unwrap().text_color,
                Some(theme::colour(ink))
            );
            assert_eq!(
                h.inspect("seg-label-1").unwrap().text_color,
                Some(theme::colour(q.text))
            );
        }
    }
}
#[test]
fn switch_48x28_toggles() {
    let mut h = Harness::new(
        false,
        |s, cx| {
            col().child(
                Switch::new("sw", *s, "Enabled")
                    .on_toggle(|s: &mut bool, _| *s = !*s)
                    .build(&theme(cx)),
            )
        },
        (100., 100.),
        false,
    );
    let n = h.inspect("sw").unwrap();
    assert_eq!(n.role, "switch");
    assert_eq!(n.rect[2..], [48., 28.]);
    let k = h.inspect("sw-knob").unwrap();
    assert_eq!(k.rect[2..], [22., 22.]);
    eq(k.rect[0], 3.);
    h.press("sw");
    h.frame(0.05);
    assert!(*h.state());
    let x = h.inspect("sw-knob").unwrap().rect[0];
    assert!(x > 3. && x < 23.);
    h.frame(1.);
    eq(h.inspect("sw-knob").unwrap().rect[0], 23.);
    h.reduced_motion(true);
    h.key(Key::Tab);
    h.frame(0.01);
    h.key(Key::Space);
    h.frame(0.01);
    assert!(!*h.state());
    eq(h.inspect("sw-knob").unwrap().rect[0], 3.);
}
#[test]
fn check_circle_and_check_box() {
    for dark in [false, true] {
        let mut h = Harness::new(
            (false, false),
            |s, cx| {
                let t = theme(cx);
                col()
                    .gap(12.)
                    .child(
                        CheckCircle::new("circle", s.0, "Done")
                            .on_press(|s: &mut (bool, bool), _| s.0 = !s.0)
                            .build(&t),
                    )
                    .child(
                        CheckBox::new("box", s.1, "Checked")
                            .on_toggle(|s: &mut (bool, bool), _| s.1 = !s.1)
                            .build(&t),
                    )
            },
            (100., 100.),
            dark,
        );
        for (k, visual_key, size, role, radius) in [
            ("circle", "circle", 24., "button", tok::RADIUS.pill),
            ("box", "box-visual", 20., "checkbox", tok::RADIUS.check),
        ] {
            let n = h.inspect(k).unwrap();
            assert_eq!(n.role, role);
            assert_eq!(n.rect[2..], [24., 24.]);
            let visual = h.inspect(visual_key).unwrap();
            assert_eq!(visual.rect[2..], [size, size]);
            eq(visual.radius, radius);
            h.press(k);
            h.frame(0.05);
            let mark = h.inspect(&format!("{k}-mark")).unwrap();
            assert!(mark.scale > 0. && mark.scale < 1.);
            h.frame(1.);
            let tone = Theme::new(dark, Accent::Blue).tone();
            assert_eq!(
                h.inspect(&format!("{k}-mark")).unwrap().text_color,
                Some(theme::colour(tone.on_status))
            );
            assert_eq!(
                h.inspect(visual_key).unwrap().fill,
                theme::colour(tone.live)
            );
        }
    }
}
#[test]
fn controls_reachable_by_tab() {
    let mut h = Harness::new(
        (),
        |_, cx| {
            let t = theme(cx);
            col()
                .gap(8.)
                .child(
                    Button::icon("button", &icons::MAIS, "Add")
                        .on_press(|_: &mut (), _| {})
                        .build(&t),
                )
                .child(
                    Segmented::new("seg", &["A", "B"], 0)
                        .width(220.)
                        .on_pick(|_: &mut (), _, _| {})
                        .build(&t),
                )
                .child(
                    Switch::new("switch", false, "Enable")
                        .on_toggle(|_: &mut (), _| {})
                        .build(&t),
                )
                .child(
                    CheckCircle::new("circle", false, "Done")
                        .on_press(|_: &mut (), _| {})
                        .build(&t),
                )
                .child(
                    CheckBox::new("box", false, "Checked")
                        .on_toggle(|_: &mut (), _| {})
                        .build(&t),
                )
        },
        (300., 300.),
        false,
    );
    for k in ["button", "seg-option-0", "switch", "circle", "box"] {
        h.key(Key::Tab);
        h.frame(0.01);
        assert!(h.find(k).unwrap().focused, "{k}");
    }
}

#[test]
fn segmented_return_does_not_press_default_button() {
    let mut h = Harness::new(
        (0, 0),
        |_, cx| {
            col()
                .child(
                    Segmented::new("seg", &["A", "B"], 0)
                        .on_pick(|s: &mut (i32, i32), _, _| s.0 += 1)
                        .build(&theme(cx)),
                )
                .child(Node::from_el(
                    r::row()
                        .size(32., 32.)
                        .role("button")
                        .default_button()
                        .on_press(|s: &mut (i32, i32)| s.1 += 1),
                ))
        },
        (300., 100.),
        false,
    );
    h.key(Key::Tab);
    h.frame(0.01);
    assert!(h.find("seg-option-0").unwrap().focused);
    h.key(Key::Enter);
    h.frame(0.01);
    assert_eq!(*h.state(), (1, 0));
}

/// R1 HTML button: Return presses the focused control once, ahead of a window default button;
/// a disabled control never takes Return. Counters: [button, seg, switch, circle, box, disabled].
#[test]
fn return_presses_focused_control_over_default_button() {
    type S = ([u32; 6], u32);
    let mut h = Harness::new(
        ([0u32; 6], 0u32),
        |_, cx| {
            let t = theme(cx);
            col()
                .gap(8.)
                .child(
                    Button::icon("disabled", &icons::AJUSTES, "Off")
                        .disabled(true)
                        .on_press(|s: &mut S, _| s.0[5] += 1)
                        .build(&t),
                )
                .child(
                    Button::icon("button", &icons::MAIS, "Add")
                        .on_press(|s: &mut S, _| s.0[0] += 1)
                        .build(&t),
                )
                .child(
                    Segmented::new("seg", &["A", "B"], 0)
                        .width(220.)
                        .on_pick(|s: &mut S, _, _| s.0[1] += 1)
                        .build(&t),
                )
                .child(
                    Switch::new("switch", false, "Enable")
                        .on_toggle(|s: &mut S, _| s.0[2] += 1)
                        .build(&t),
                )
                .child(
                    CheckCircle::new("circle", false, "Done")
                        .on_press(|s: &mut S, _| s.0[3] += 1)
                        .build(&t),
                )
                .child(
                    CheckBox::new("box", false, "Checked")
                        .on_toggle(|s: &mut S, _| s.0[4] += 1)
                        .build(&t),
                )
                .child(Node::from_el(
                    r::row()
                        .size(32., 32.)
                        .role("button")
                        .default_button()
                        .on_press(|s: &mut S| s.1 += 1),
                ))
        },
        (300., 400.),
        false,
    );
    // Nothing focused: Return reaches the default button, so it is live in this window.
    h.key(Key::Enter);
    h.frame(0.01);
    assert_eq!(*h.state(), ([0; 6], 1));
    for (i, k) in ["button", "seg-option-0", "switch", "circle", "box"]
        .into_iter()
        .enumerate()
    {
        h.key(Key::Tab);
        h.frame(0.01);
        assert!(h.find(k).unwrap().focused, "{k}");
        h.key(Key::Enter);
        h.frame(0.01);
        let mut want = [0; 6];
        want[..=i].fill(1);
        assert_eq!(*h.state(), (want, 1), "Return on {k}");
    }
    assert!(!h.inspect("disabled").unwrap().focusable);
}

#[test]
fn segmented_matches_r1_height() {
    for (tint, height) in [(false, 42.), (true, 41.)] {
        let s = SegState {
            n: 2,
            width: 220.,
            pad: 2.,
            selected: 0,
            tint,
            accent: false,
        };
        let h = Harness::new(s, seg_view, (300., 100.), false);
        eq(h.find("seg").unwrap().rect.h, height);
        eq(h.find("seg-option-0").unwrap().rect.h, 37.);
    }
}

/// Accepted CSS (variant 2): `.indicator{bottom:0;height:3px}` inside the padding box, so the
/// underline ends on the 1 pt hairline with no gap; the 2 pt track inset does not lift it.
#[test]
fn segmented_underline_touches_hairline() {
    for pad in [2., 3.] {
        let s = SegState {
            n: 2,
            width: 220.,
            pad,
            selected: 0,
            tint: false,
            accent: false,
        };
        let h = Harness::new(s, seg_view, (300., 100.), false);
        let root = h.find("seg").unwrap().rect;
        let line = h.find("seg-indicator").unwrap().rect;
        eq(line.h, 3.);
        eq(line.y + line.h, root.y + root.h - 1.);
    }
}

#[test]
fn check_keyboard_and_reduced_motion() {
    let mut h = Harness::new(
        (false, false),
        |s, cx| {
            let t = theme(cx);
            col()
                .gap(12.)
                .child(
                    CheckCircle::new("circle", s.0, "Done")
                        .on_press(|s: &mut (bool, bool), _| s.0 = !s.0)
                        .build(&t),
                )
                .child(
                    CheckBox::new("box", s.1, "Checked")
                        .on_toggle(|s: &mut (bool, bool), _| s.1 = !s.1)
                        .build(&t),
                )
        },
        (100., 100.),
        false,
    );
    h.reduced_motion(true);
    for (key, expected) in [("circle", (true, false)), ("box", (false, true))] {
        h.key(Key::Tab);
        h.frame(0.01);
        assert!(h.find(key).unwrap().focused);
        h.key(Key::Enter);
        h.frame(0.01);
        assert_eq!(*h.state(), expected);
        let mark = format!("{key}-mark");
        assert_eq!(h.inspect(&mark).unwrap().scale, 1.);
        assert_eq!(h.rotation(&mark), 0.);
        h.key(Key::Space);
        h.frame(0.01);
        assert_eq!(*h.state(), (false, false));
        assert_eq!(h.inspect(&mark).unwrap().scale, 0.);
        assert!((h.rotation(&mark) - (-30f32).to_radians()).abs() < 0.001);
    }
}

#[test]
fn accent_round_hover_darkens() {
    let mut rt = r::Runtime::new(
        (),
        |_, _| {
            r::col().child(
                Button::accent_round("button", &icons::MAIS, "Nova")
                    .on_press(|_: &mut (), _| {})
                    .build(&Theme::new(true, Accent::Blue))
                    .el,
            )
        },
        (100., 100.),
        r::Env::new(true, 1.),
    );
    rt.frame(0.);
    let fill = |rt: &r::Runtime<()>| {
        rt.instances
            .iter()
            .find(|i| i.rect[2..] == [32., 32.] && i.fill[3] > 0.99)
            .unwrap()
            .fill
    };
    let normal = fill(&rt);
    rt.pointer_move(16., 16.);
    rt.frame(0.1);
    rt.frame(1.);
    let hover = fill(&rt);
    assert!(hover[0] < normal[0] && hover[1] < normal[1] && hover[2] < normal[2]);
}

fn v2_has(node: &serde_json::Value, field: &str, value: &str) -> bool {
    node[field]
        .as_array()
        .is_some_and(|items| items.iter().any(|item| item == value))
}

#[test]
fn v2_01_button_variants_keep_actions_and_decorative_glyphs_out_of_tree() {
    let mut h = Harness::new(
        [0u32; 3],
        |s, cx| {
            let t = theme(cx);
            col()
                .gap(10.)
                .child(
                    Button::accent_round("v2-round", &icons::MAIS, "Criar tarefa")
                        .expanded(s[0] % 2 == 1)
                        .controls("v2-details")
                        .on_press(|s: &mut [u32; 3], _| s[0] += 1)
                        .build(&t),
                )
                .child(
                    Button::icon("v2-search", &icons::BUSCAR, "Buscar")
                        .on_press(|s: &mut [u32; 3], _| s[1] += 1)
                        .build(&t),
                )
                .child(
                    Button::task_row("v2-row", "Abrir revisão")
                        .leading_icon(&icons::PROJETOS)
                        .chevron(true)
                        .on_press(|s: &mut [u32; 3], _| s[2] += 1)
                        .build(&t),
                )
                .child(
                    Button::icon("v2-disabled", &icons::AJUSTES, "Indisponível")
                        .disabled(true)
                        .on_press(|s: &mut [u32; 3], _| s[0] += 100)
                        .build(&t),
                )
                .child(
                    col()
                        .key("v2-details")
                        .role(Role::Group)
                        .label("Detalhes")
                        .child(text("Projeto fictício")),
                )
        },
        (340., 260.),
        false,
    );
    let round = h.a11y("v2-round").unwrap();
    assert_eq!(round["role"], "button");
    assert_eq!(round["name"], "Criar tarefa");
    assert_eq!(round["controls"][0], "v2-details");
    assert!(v2_has(&round, "states", "collapsed"));
    for key in ["v2-round", "v2-search", "v2-row"] {
        let node = h.a11y(key).unwrap();
        assert!(
            v2_has(&node, "actions", "click") && v2_has(&node, "actions", "focus"),
            "{node}"
        );
        let glyph = format!("{key}-icon");
        assert!(h.find(&glyph).is_some());
        assert!(h.a11y(&glyph).is_none());
    }
    assert!(h.find("v2-row-chevron").is_some());
    assert!(h.a11y("v2-row-chevron").is_none());
    assert_eq!(h.inspect("v2-round").unwrap().rect[2..], [32., 32.]);
    h.key(Key::Tab);
    h.frame(0.01);
    assert!(h.find("v2-round").unwrap().focus_visible);
    h.key(Key::Enter);
    h.frame(0.01);
    assert!(v2_has(&h.a11y("v2-round").unwrap(), "states", "expanded"));
    h.key(Key::Space);
    h.frame(0.01);
    h.press("v2-round");
    h.press("v2-search");
    h.press("v2-row");
    h.press("v2-disabled");
    assert_eq!(*h.state(), [3, 1, 1]);
    let disabled = h.a11y("v2-disabled").unwrap();
    assert!(v2_has(&disabled, "states", "disabled"));
    assert!(!v2_has(&disabled, "actions", "click") && !v2_has(&disabled, "actions", "focus"));
}

#[test]
fn v2_02_segmented_track_and_enabled_keyboard_selection() {
    let mut h = Harness::new(
        (1usize, 0u32),
        |s, cx| {
            let t = theme(cx);
            col()
                .gap(10.)
                .child(
                    Segmented::new("v2-seg", &["Quadro", "Agenda", "Lista"], s.0)
                        .label("Vista")
                        .disabled_options(&[1])
                        .width(260.)
                        .on_pick(|s: &mut (usize, u32), i, _| {
                            s.0 = i;
                            s.1 += 1;
                        })
                        .build(&t),
                )
                .child(
                    Segmented::new("v2-empty", &[] as &[&str], 99)
                        .label("Vazio")
                        .build(&t),
                )
                .child(
                    Segmented::new("v2-all-off", &["A", "B"], 0)
                        .label("Indisponível")
                        .disabled_options(&[0, 1])
                        .on_pick(|s: &mut (usize, u32), _, _| s.1 += 100)
                        .build(&t),
                )
        },
        (340., 260.),
        false,
    );
    let group = h.a11y("v2-seg").unwrap();
    assert_eq!(group["role"], "radio-group");
    assert_eq!(group["name"], "Vista");
    assert_eq!(group["value"], "Quadro");
    assert_eq!(*h.state(), (1, 0), "fallback must not mutate app state");
    assert!(v2_has(
        &h.a11y("v2-seg-option-0").unwrap(),
        "states",
        "checked"
    ));
    let off = h.a11y("v2-seg-option-1").unwrap();
    assert!(v2_has(&off, "states", "disabled") && v2_has(&off, "states", "unchecked"));
    assert!(!v2_has(&off, "actions", "click") && !v2_has(&off, "actions", "focus"));
    let t = Theme::new(false, Accent::Blue);
    assert_eq!(h.inspect("v2-seg").unwrap().fill, r::Color::TRANSPARENT);
    assert_eq!(
        h.inspect("v2-seg-indicator").unwrap().fill,
        theme::colour(t.tone().accent_text)
    );
    assert!(h.find("v2-seg-indicator").unwrap().rect.h == 3.);
    assert!(h.find("v2-empty-indicator").is_none() && h.find("v2-all-off-indicator").is_none());
    h.press("v2-seg-option-1");
    h.press("v2-all-off-option-0");
    assert_eq!(*h.state(), (1, 0));
    h.key(Key::Tab);
    h.frame(0.01);
    assert!(h.find("v2-seg-option-0").unwrap().focused);
    h.key(Key::End);
    h.frame(0.01);
    assert_eq!(*h.state(), (2, 1));
    h.key(Key::Home);
    h.frame(0.01);
    assert_eq!(*h.state(), (0, 2));
    h.key(Key::Right);
    h.frame(0.01);
    assert_eq!(*h.state(), (2, 3));
    assert_eq!(h.a11y("v2-seg").unwrap()["value"], "Lista");
    assert!(v2_has(
        &h.a11y("v2-seg-option-2").unwrap(),
        "states",
        "checked"
    ));
}

#[test]
fn v2_segmented_track_uses_legible_ink_for_inactive_and_disabled_options() {
    for dark in [false, true] {
        for base in [ColorTheme::Standard, ColorTheme::SyncLabs] {
            let t = Theme::new(dark, Accent::Blue).with_color_theme(base);
            let h = Harness::new(
                t,
                |t, _| {
                    col().fill(t.tone().card).child(
                        Segmented::new("contrast", &["Selected", "Inactive", "Disabled"], 0)
                            .disabled_options(&[2])
                            .build(t),
                    )
                },
                (400., 160.),
                dark,
            );
            for i in [1, 2] {
                assert_eq!(
                    h.inspect(&format!("contrast-label-{i}"))
                        .unwrap()
                        .text_color,
                    Some(theme::colour(t.tone().text)),
                );
            }
            assert!((h.inspect("contrast-option-2").unwrap().layer_opacity - 0.75).abs() < 0.01);
            assert!(v2_has(
                &h.a11y("contrast-option-2").unwrap(),
                "states",
                "disabled"
            ));
        }
    }
}

#[test]
fn v2_03_switch_disabled_and_boolean_state_with_reduced_motion() {
    let mut h = Harness::new(
        (false, 0u32),
        |s, cx| {
            let t = theme(cx);
            col()
                .gap(12.)
                .child(
                    Switch::new("v2-switch", s.0, "Notificações")
                        .on_toggle(|s: &mut (bool, u32), _| {
                            s.0 = !s.0;
                            s.1 += 1;
                        })
                        .build(&t),
                )
                .child(
                    Switch::new("v2-switch-off", true, "Indisponível")
                        .disabled(true)
                        .on_toggle(|s: &mut (bool, u32), _| s.1 += 100)
                        .build(&t),
                )
        },
        (150., 120.),
        false,
    );
    let node = h.a11y("v2-switch").unwrap();
    assert_eq!(node["role"], "switch");
    assert_eq!(node["name"], "Notificações");
    assert_eq!(node["value"], "off");
    assert!(v2_has(&node, "states", "unchecked"));
    assert!(v2_has(&node, "actions", "click") && v2_has(&node, "actions", "focus"));
    assert!(h.a11y("v2-switch-knob").is_none());
    h.reduced_motion(true);
    h.key(Key::Tab);
    h.frame(0.01);
    assert!(h.find("v2-switch").unwrap().focus_visible);
    h.key(Key::Space);
    h.frame(0.01);
    assert_eq!(*h.state(), (true, 1));
    let node = h.a11y("v2-switch").unwrap();
    assert_eq!(node["value"], "on");
    assert!(v2_has(&node, "states", "checked"));
    let root = h.find("v2-switch").unwrap().rect;
    eq(h.find("v2-switch-knob").unwrap().rect.x - root.x, 23.);
    h.press("v2-switch-off");
    assert_eq!(*h.state(), (true, 1));
    let off = h.a11y("v2-switch-off").unwrap();
    assert!(v2_has(&off, "states", "disabled") && v2_has(&off, "states", "checked"));
    assert!(!v2_has(&off, "actions", "click") && !v2_has(&off, "actions", "focus"));
}

#[derive(Default)]
struct V2CircleState {
    timer: sync_labs_ui_core::delayed::Delayed<&'static str>,
    done: bool,
    confirmations: u32,
}

fn v2_circle_poll(s: &mut V2CircleState, now: f64, _: &mut Tx<'_>) -> bool {
    if s.timer.due(now).is_empty() {
        return false;
    }
    s.done = true;
    s.confirmations += 1;
    true
}

fn v2_circle_view(s: &V2CircleState, cx: &Ctx) -> Node {
    let t = theme(cx);
    col()
        .gap(12.)
        .child(
            CheckCircle::new("v2-circle", s.done, "Concluir tarefa")
                .pending(s.timer.is_pending(&"task"))
                .on_press(|s: &mut V2CircleState, tx| {
                    if s.done {
                        s.done = false;
                    } else if !s.timer.cancel(&"task") && s.timer.press("task", tx.clock(), 2.) {
                        tx.wake_after(2.);
                    }
                })
                .build(&t),
        )
        .child(
            CheckCircle::new("v2-circle-off", false, "Indisponível")
                .disabled(true)
                .on_press(|s: &mut V2CircleState, _| s.confirmations += 100)
                .build(&t),
        )
}

#[test]
fn v2_04_circle_pending_cancel_confirm_once_and_undo() {
    let mut h = Harness::new(
        V2CircleState::default(),
        v2_circle_view,
        (150., 120.),
        false,
    )
    .with_poll(v2_circle_poll);
    let node = h.a11y("v2-circle").unwrap();
    assert_eq!(node["role"], "button");
    assert_eq!(node["name"], "Concluir tarefa");
    assert_eq!(node["value"], "idle");
    h.press("v2-circle");
    h.frame(1.);
    assert!(!h.state().done);
    assert_eq!(h.state().confirmations, 0);
    let pending = h.a11y("v2-circle").unwrap();
    assert_eq!(pending["value"], "pending");
    assert!(v2_has(&pending, "states", "unchecked"));
    assert!(!v2_has(&pending, "states", "checked"));
    h.press("v2-circle");
    h.frame(2.1);
    assert!(!h.state().done);
    assert_eq!(h.state().confirmations, 0);
    assert_eq!(h.a11y("v2-circle").unwrap()["value"], "idle");
    h.press("v2-circle");
    h.frame(2.1);
    h.frame(2.1);
    assert!(h.state().done);
    assert_eq!(h.state().confirmations, 1);
    let committed = h.a11y("v2-circle").unwrap();
    assert_eq!(committed["value"], "done");
    assert!(v2_has(&committed, "states", "checked"));
    h.press("v2-circle");
    h.frame(2.1);
    assert!(!h.state().done);
    assert_eq!(h.state().confirmations, 1);
    h.press("v2-circle-off");
    assert_eq!(h.state().confirmations, 1);
    assert!(v2_has(
        &h.a11y("v2-circle-off").unwrap(),
        "states",
        "disabled"
    ));
}

#[test]
fn v2_05_check_box_visual_20_target_24_disabled_and_keyboard() {
    let mut h = Harness::new(
        (false, 0u32),
        |s, cx| {
            let t = theme(cx);
            col()
                .gap(12.)
                .child(
                    CheckBox::new("v2-box", s.0, "Marcar tarefa")
                        .on_toggle(|s: &mut (bool, u32), _| {
                            s.0 = !s.0;
                            s.1 += 1;
                        })
                        .build(&t),
                )
                .child(
                    CheckBox::new("v2-box-off", true, "Indisponível")
                        .disabled(true)
                        .on_toggle(|s: &mut (bool, u32), _| s.1 += 100)
                        .build(&t),
                )
        },
        (150., 120.),
        true,
    );
    assert_eq!(h.inspect("v2-box").unwrap().rect[2..], [24., 24.]);
    let visual = h.inspect("v2-box-visual").unwrap();
    assert_eq!(visual.rect[2..], [20., 20.]);
    eq(visual.radius, 6.);
    assert!(h.a11y("v2-box-visual").is_none() && h.a11y("v2-box-mark").is_none());
    let node = h.a11y("v2-box").unwrap();
    assert_eq!(node["role"], "check-box");
    assert_eq!(node["name"], "Marcar tarefa");
    assert_eq!(node["value"], "unchecked");
    assert!(v2_has(&node, "states", "unchecked"));
    h.reduced_motion(true);
    h.key(Key::Tab);
    h.frame(0.01);
    assert!(h.find("v2-box").unwrap().focus_visible);
    h.key(Key::Space);
    h.frame(0.01);
    assert_eq!(*h.state(), (true, 1));
    assert_eq!(h.inspect("v2-box-mark").unwrap().scale, 1.);
    assert_eq!(h.a11y("v2-box").unwrap()["value"], "checked");
    h.press("v2-box");
    h.press("v2-box-off");
    assert_eq!(*h.state(), (false, 2));
    let off = h.a11y("v2-box-off").unwrap();
    assert!(v2_has(&off, "states", "checked") && v2_has(&off, "states", "disabled"));
    assert!(!v2_has(&off, "actions", "click") && !v2_has(&off, "actions", "focus"));
}

#[test]
fn toggle_group_independent_host_state_and_keyboard() {
    type ToggleFixture = ([bool; 2], Vec<(String, bool)>);
    let mut h = Harness::new(
        ([true, false], Vec::<(String, bool)>::new()),
        |s, cx| {
            ToggleGroup::new(
                "filters",
                "Filters",
                &[
                    ToggleItem::new("a", "A").selected(s.0[0]),
                    ToggleItem::new("b", "B").selected(s.0[1]),
                    ToggleItem::new("c", "C").disabled(true),
                ],
            )
            .on_toggle(|host: &mut ToggleFixture, id, next, _| {
                host.1.push((id.to_owned(), next));
                host.0[usize::from(id == "b")] = next;
            })
            .build(&theme(cx))
        },
        (320., 100.),
        false,
    );
    let checked = |h: &Harness<ToggleFixture>, key| {
        h.a11y(key).unwrap()["states"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s == "checked")
    };
    assert_eq!(h.find("filters").unwrap().role, "group");
    assert_eq!(h.find("filters").unwrap().label, "Filters");
    assert!(checked(&h, "filters-a"));
    assert!(!checked(&h, "filters-b"));
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("filters-a").unwrap().focused);
    h.key(Key::Space);
    h.frame(0.);
    assert_eq!(h.state().0, [false, false]);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().0, [true, false]);
    h.press("filters-b");
    assert_eq!(h.state().0, [true, true]);
    assert!(checked(&h, "filters-b"));
    h.press("filters-c");
    assert_eq!(
        h.state().1,
        [
            ("a".to_owned(), false),
            ("a".to_owned(), true),
            ("b".to_owned(), true)
        ]
    );
}

#[test]
fn input_otp_paste_and_focus_are_host_owned() {
    let mut h = Harness::new(
        (OtpEdit::new(4, ""), 0usize),
        |s, cx| {
            col()
                .child(
                    InputOtp::new("code", "Sample code", &s.0)
                        .on_edit(|s: &mut (OtpEdit, usize)| &mut s.0, |s, _| s.1 += 1)
                        .build(&theme(cx)),
                )
                .child(
                    Button::row("after-code", "Next")
                        .on_press(|_: &mut (OtpEdit, usize), _| {})
                        .build(&theme(cx)),
                )
        },
        (400., 100.),
        false,
    );
    assert_eq!(h.find("code").unwrap().role, "group");
    assert_eq!(h.find("code").unwrap().label, "Sample code");
    assert_eq!(h.a11y("code-input").unwrap()["role"], "text-input");
    assert_eq!(h.a11y("code-input").unwrap()["name"], "Sample code");
    for i in 0..4 {
        assert!(h.a11y(&format!("code-slot-{i}")).is_none());
    }
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("code-input").unwrap().focused);
    h.paste("1a2-34");
    h.frame(0.);
    assert_eq!(h.state().0.code().as_deref(), Some("1234"));
    assert_eq!(h.state().1, 1);
    assert!(h.find("code-input").unwrap().focused);
    h.key(Key::Left);
    h.frame(0.);
    assert!(h.find("code-input").unwrap().focused);
    h.key(Key::Char('9'));
    h.frame(0.);
    assert_eq!(h.state().0.code().as_deref(), Some("1294"));
    assert_eq!(h.state().1, 2);
    assert!(h.find("code-input").unwrap().focused);
    assert_eq!(h.a11y("code-input").unwrap()["name"], "Sample code");
    h.key_raw(r::Key::Backspace);
    h.frame(0.);
    assert_eq!(h.state().0.code(), None);
    assert_eq!(h.state().0.digit(3), None);
    assert_eq!(h.state().1, 3);
    h.key_raw(r::Key::Backspace);
    h.frame(0.);
    assert!(h.find("code-input").unwrap().focused);
    assert_eq!(h.state().0.digit(2), None);
    assert_eq!(h.state().1, 4);
    h.paste("no digits");
    h.frame(0.);
    assert_eq!(h.state().1, 4);
    h.paste("8-7");
    h.frame(0.);
    assert_eq!(h.state().0.code().as_deref(), Some("1287"));
    assert_eq!(h.state().1, 5);
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("after-code").unwrap().focused);
    assert_eq!(h.state().1, 5);
}

#[test]
fn input_otp_bounds_and_disabled_error_are_explicit() {
    let mut code = OtpEdit::new(300, "123456789012345");
    assert_eq!(code.length(), 12);
    assert_eq!(code.code().as_deref(), Some("123456789012"));
    code.set_code("１a2");
    assert_eq!(code.digit(0), Some('2'));
    assert_eq!(code.code(), None);
    assert_eq!(OtpEdit::new(0, "5").length(), 1);
    let mut h = Harness::new(
        (OtpEdit::new(4, "1234"), 0usize),
        |s, cx| {
            InputOtp::new("code", "Sample code", &s.0)
                .disabled(true)
                .error("Sample validation message")
                .on_edit(|s: &mut (OtpEdit, usize)| &mut s.0, |s, _| s.1 += 1)
                .build(&theme(cx))
        },
        (400., 120.),
        true,
    );
    assert_eq!(h.find("code-error").unwrap().role, "alert");
    assert!(
        h.a11y("code-input").unwrap()["states"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s == "disabled")
    );
    h.press("code-slot-0");
    h.paste("9876");
    h.frame(0.);
    assert_eq!(h.state().0.code().as_deref(), Some("1234"));
    assert_eq!(h.state().1, 0);
}

#[test]
fn input_otp_pointer_and_native_value_replacement_are_single_edit() {
    let mut h = Harness::new(
        (OtpEdit::new(4, "1234"), 0usize),
        |s, cx| {
            InputOtp::new("code", "Sample code", &s.0)
                .on_edit(|s: &mut (OtpEdit, usize)| &mut s.0, |s, _| s.1 += 1)
                .build(&theme(cx))
        },
        (400., 100.),
        false,
    );
    h.press("code-slot-1");
    h.frame(0.);
    assert!(h.find("code-input").unwrap().focused, "{:?}", h.all());
    h.key(Key::Char('9'));
    h.frame(0.);
    assert_eq!(h.state().0.code().as_deref(), Some("1934"));
    assert_eq!(h.state().1, 1);
    assert!(h.set_a11y_text("code-input", "7a8-90"));
    h.frame(0.);
    assert_eq!(h.state().0.code().as_deref(), Some("7890"));
    assert_eq!(h.state().1, 2);
    assert_eq!(h.a11y("code-input").unwrap()["value"], "7890");
    assert!(h.set_a11y_text("code-input", "12"));
    h.frame(0.);
    assert_eq!(h.state().0.digit(0), Some('1'));
    assert_eq!(h.state().0.digit(1), Some('2'));
    assert_eq!(h.state().0.digit(2), None);
    assert_eq!(h.state().0.code(), None);
    assert_eq!(h.state().1, 3);
}

#[test]
fn input_otp_wrapped_slots_fit_inside_the_real_textbox() {
    let mut h = Harness::new(
        (OtpEdit::new(12, "123456789012"), 0usize),
        |s, cx| {
            InputOtp::new("code", "Sample code", &s.0)
                .on_edit(|s: &mut (OtpEdit, usize)| &mut s.0, |s, _| s.1 += 1)
                .build(&theme(cx))
        },
        (160., 240.),
        false,
    );
    let input = h.find("code-input").unwrap().rect;
    for i in 0..12 {
        let slot = h.find(&format!("code-slot-{i}")).unwrap().rect;
        assert!(
            slot.x >= input.x && slot.x + slot.w <= input.x + input.w + 0.1,
            "{slot:?} {input:?}"
        );
        assert!(
            slot.y >= input.y && slot.y + slot.h <= input.y + input.h + 0.1,
            "{slot:?} {input:?}"
        );
    }
    h.press("code-slot-10");
    h.frame(0.);
    h.paste("12");
    h.frame(0.);
    assert_eq!(h.state().0.code().as_deref(), Some("123456789012"));
    assert_eq!(h.state().1, 0);
    h.key(Key::Home);
    h.frame(0.);
    h.paste("987654321099");
    h.frame(0.);
    assert_eq!(h.state().0.code().as_deref(), Some("987654321099"));
    assert_eq!(h.state().1, 1);
}

#[test]
fn input_otp_native_selection_replaces_and_deletes_the_selected_range() {
    let mut h = Harness::new(
        (OtpEdit::new(4, "1234"), 0usize),
        |s, cx| {
            InputOtp::new("code", "Sample code", &s.0)
                .on_edit(|s: &mut (OtpEdit, usize)| &mut s.0, |s, _| s.1 += 1)
                .build(&theme(cx))
        },
        (400., 100.),
        false,
    );
    h.key(Key::Tab);
    h.frame(0.);
    h.key(Key::Ctrl('a'));
    h.frame(0.);
    for i in 0..4 {
        assert_eq!(
            h.inspect(&format!("code-slot-{i}")).unwrap().fill,
            crate::theme::colour(Theme::new(false, Accent::Blue).tone().fill2)
        );
    }
    h.key(Key::Char('9'));
    h.frame(0.);
    assert_eq!(h.state().0.digit(0), Some('9'));
    assert_eq!(h.state().0.digit(1), None);
    assert_eq!(h.state().0.digit(3), None);
    assert_eq!(h.state().1, 1);
    h.key(Key::Ctrl('a'));
    h.frame(0.);
    h.paste("12-34");
    h.frame(0.);
    assert_eq!(h.state().0.code().as_deref(), Some("1234"));
    assert_eq!(h.state().1, 2);
    h.key(Key::Home);
    h.frame(0.);
    h.key(Key::Right);
    h.frame(0.);
    h.shifted_key(r::Key::Right);
    h.frame(0.);
    h.shifted_key(r::Key::Right);
    h.frame(0.);
    h.key(Key::Char('8'));
    h.frame(0.);
    assert_eq!(h.state().0.digit(0), Some('1'));
    assert_eq!(h.state().0.digit(1), Some('8'));
    assert_eq!(h.state().0.digit(2), None);
    assert_eq!(h.state().0.digit(3), Some('4'));
    assert_eq!(h.state().1, 3);
    h.key(Key::Ctrl('a'));
    h.frame(0.);
    h.key_raw(r::Key::Backspace);
    h.frame(0.);
    assert!((0..4).all(|i| h.state().0.digit(i).is_none()));
    assert_eq!(h.state().1, 4);
}
