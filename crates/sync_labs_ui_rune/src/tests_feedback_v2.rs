use super::*;
use crate::testing::{Harness, Key};
use sync_labs_ui_core::date::CivilDate;

fn theme(cx: &Ctx) -> Theme {
    Theme::new(cx.system_dark, Accent::Blue)
}
#[test]
fn v2_48_closed_content_does_not_take_focus() {
    let mut h = Harness::new(
        false,
        |s, cx| {
            Accordion::new("acc", "Section", text("Inner").key("inner").focusable(true))
                .open(*s)
                .on_toggle(|s: &mut bool, v, _| *s = v)
                .build(&theme(cx))
        },
        (360., 400.),
        false,
    );
    assert!(h.find("inner").is_none());
    h.key(Key::Tab);
    h.frame(0.);
    h.key(Key::Enter);
    h.frame(0.);
    assert!(*h.state());
    assert!(h.find("inner").is_some());
    h.press("acc-heading");
    assert!(!*h.state());
    assert!(h.find("inner").is_none());
    assert_eq!(h.a11y("acc-heading").unwrap()["name"], "Section");
}
#[test]
fn v2_49_empty_has_no_phantom_action() {
    let h = Harness::new(
        (),
        |_, cx| {
            EmptyState::new("empty", "Tudo em dia")
                .description("Nenhum item")
                .build(&theme(cx))
        },
        (360., 300.),
        false,
    );
    assert_eq!(h.a11y("empty").unwrap()["name"], "Tudo em dia");
    assert!(h.all().iter().all(|n| !n.focused));
    assert!(h.find("empty-action").is_none());
}
#[test]
fn v2_50_61_loading_no_false_progress() {
    let mut h = Harness::new(
        (),
        |_, cx| {
            let t = theme(cx);
            col()
                .child(
                    Skeleton::new("sk", "Carregando dados")
                        .variant(SkeletonVariant::Avatar)
                        .size(f32::NAN, 24.)
                        .reduced_motion(cx.reduced_motion)
                        .build(&t),
                )
                .child(
                    Spinner::new("spinner", "Carregando")
                        .size(32.)
                        .phase(0.5)
                        .reduced_motion(cx.reduced_motion)
                        .build(&t),
                )
        },
        (360., 180.),
        false,
    );
    assert_eq!(h.a11y("sk").unwrap()["role"], "status");
    assert!(h.a11y("spinner").unwrap()["range"].is_null());
    assert!(h.find("sk-shape").unwrap().rect.w.is_finite());
    h.reduced_motion(true);
    h.frame(0.);
    assert!(h.a11y("spinner-arc").is_none());
}
#[test]
fn v2_51_calendar_leap_and_month_events() {
    let feb = CivilDate::new(2024, 2, 1).unwrap();
    let leap = CivilDate::new(2024, 2, 29).unwrap();
    let mut h = Harness::new(
        (feb, None::<CivilDate>, String::new()),
        |s, cx| {
            let leap = CivilDate::new(2024, 2, 29).unwrap();
            AgendaCalendar::new(
                "agenda",
                s.0,
                &[
                    AgendaEvent::new(leap, "a", "First"),
                    AgendaEvent::new(leap, "b", "Second"),
                ],
            )
            .selected(s.1)
            .on_month(|s: &mut (CivilDate, Option<CivilDate>, String), d, _| {
                s.0 = d;
                s.1 = None;
            })
            .on_pick(|s: &mut (CivilDate, Option<CivilDate>, String), d, _| s.1 = Some(d))
            .on_event(|s: &mut (CivilDate, Option<CivilDate>, String), id, _| s.2 = id)
            .build(&theme(cx))
        },
        (360., 600.),
        false,
    );
    let first = h.find("agenda-day-1").unwrap().rect;
    let sunday = h.find("agenda-day-4").unwrap().rect;
    assert!(sunday.x < first.x && sunday.y > first.y);
    h.press("agenda-day-22");
    h.key(Key::Down);
    h.frame(0.);
    assert!(h.find("agenda-day-29").unwrap().focused);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().1, Some(leap));
    h.press("agenda-event-b");
    assert_eq!(h.state().2, "b");
    h.press("agenda-next");
    assert_eq!(h.state().0, CivilDate::new(2024, 3, 1).unwrap());
}
#[test]
fn v2_60_inline_alert_kind_and_explicit_action() {
    let mut h = Harness::new(
        0u32,
        |_, cx| {
            let t = theme(cx);
            col()
                .child(
                    InlineAlert::new("info", "Informação", InlineAlertKind::Info)
                        .body("Teste")
                        .build(&t),
                )
                .child(
                    InlineAlert::new("err", "Erro", InlineAlertKind::Error)
                        .action(
                            Button::row("retry", "Tentar")
                                .on_press(|s: &mut u32, _| *s += 1)
                                .build(&t),
                        )
                        .build(&t),
                )
        },
        (360., 300.),
        false,
    );
    assert_eq!(h.a11y("info").unwrap()["role"], "status");
    assert_eq!(h.a11y("err").unwrap()["role"], "alert");
    h.press("retry");
    assert_eq!(*h.state(), 1);
}
#[test]
fn v2_62_tooltip_focus_and_escape() {
    let mut h = Harness::new(
        PreviewState::default(),
        |s, cx| {
            let t = theme(cx);
            let mut layer = Vec::new();
            let anchor = Tooltip::new("tip", "Texto auxiliar", text("Ajuda"))
                .anchor_label("Ajuda")
                .open(s.showing())
                .on_toggle(|s: &mut PreviewState, event, _| s.apply(event))
                .build(&t, &mut layer);
            root(col().child(anchor), layer)
        },
        (360., 300.),
        false,
    );
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.state().showing());
    assert!(h.find("tip").is_some());
    let tip = h.find("tip").unwrap().rect;
    h.pointer_move(tip.x + 4., tip.y + 4.);
    h.frame(0.);
    assert!(h.state().showing());
    h.key(Key::Escape);
    h.frame(0.);
    assert!(!h.state().showing());
    assert!(h.find("tip-anchor").unwrap().focused);
    h.pointer_move(350., 290.);
    h.frame(0.);
    assert!(!h.state().showing());
}
#[test]
fn v2_67_bottom_sheet_traps_and_returns() {
    let mut h = Harness::new(
        false,
        |s, cx| {
            let t = theme(cx);
            let mut layer = Vec::new();
            let base = Button::row("open", "Abrir")
                .on_press(|s: &mut bool, _| *s = true)
                .build(&t);
            if *s {
                BottomSheet::new("sheet", "Menu")
                    .opener("open")
                    .body(text("Body"))
                    .reduced_motion(true)
                    .on_close(|s: &mut bool, _| *s = false)
                    .build(&t, &mut layer);
            }
            root(base, layer)
        },
        (360., 500.),
        false,
    );
    h.press("open");
    assert!(*h.state());
    let r = h.find("sheet").unwrap().rect;
    assert!(r.x >= 0. && r.x + r.w <= 360.5 && r.y > 0.);
    h.key(Key::Escape);
    h.frame(0.);
    assert!(!*h.state());
    assert!(h.find("open").unwrap().focused);
}
#[test]
fn v2_68_hover_card_focus_inside_and_escape() {
    let mut h = Harness::new(
        PreviewState::default(),
        |s, cx| {
            let t = theme(cx);
            let mut layer = Vec::new();
            let anchor = HoverCard::new(
                "card",
                text("Projeto"),
                Button::row("inside", "Detalhe")
                    .on_press(|_: &mut PreviewState, _| {})
                    .build(&t),
            )
            .anchor_label("Projeto")
            .show(s.showing())
            .on_toggle(|s: &mut PreviewState, event, _| s.apply(event))
            .build(&t, &mut layer);
            root(col().child(anchor), layer)
        },
        (360., 300.),
        false,
    );
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.state().showing());
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.state().showing());
    assert!(h.find("card-close").unwrap().focused);
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.state().showing());
    assert!(h.find("inside").unwrap().focused);
    h.key(Key::Escape);
    h.frame(0.);
    assert!(!h.state().showing());
    assert!(h.find("card-anchor").unwrap().focused);
    let bounds = h.find("card-anchor").unwrap().rect;
    assert!(
        290. > bounds.y + bounds.h,
        "pointer must be outside: {bounds:?}"
    );
    h.pointer_move(350., 290.);
    h.frame(0.);
    assert!(!h.state().showing());
    h.press("card-anchor");
    assert!(h.state().showing());
    h.press("card-close");
    assert!(!h.state().showing());
    assert!(h.find("card-anchor").unwrap().focused);
}
#[test]
fn v2_69_confirm_cancel_default_and_one_explicit_callback() {
    let mut h = Harness::new(
        (false, 0u32, 0u32),
        |s, cx| {
            let t = theme(cx);
            let mut layer = Vec::new();
            let base = Button::row("opener", "Open")
                .on_press(|s: &mut (bool, u32, u32), _| s.0 = true)
                .build(&t);
            if s.0 {
                ConfirmDestructive::new("confirm", "Confirmação", "Ação fictícia")
                    .opener("opener")
                    .on_cancel(|s: &mut (bool, u32, u32), _| {
                        s.0 = false;
                        s.1 += 1;
                    })
                    .on_confirm(|s: &mut (bool, u32, u32), _| {
                        s.0 = false;
                        s.2 += 1;
                    })
                    .build(&t, &mut layer);
            }
            root(base, layer)
        },
        (500., 500.),
        false,
    );
    h.press("opener");
    assert!(h.find("confirm-cancel").unwrap().focused);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(*h.state(), (false, 1, 0));
    h.press("opener");
    h.press("confirm-do");
    assert_eq!(*h.state(), (false, 1, 1));
}
#[test]
fn v2_69_missing_cancel_does_not_mount_trap() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = theme(cx);
            let mut layer = Vec::new();
            ConfirmDestructive::new("unsafe-prompt", "Confirm", "Fictício")
                .on_confirm(|_: &mut (), _| panic!("must not invoke"))
                .build(&t, &mut layer);
            root(
                Button::row("accessible", "Available")
                    .on_press(|_: &mut (), _| {})
                    .build(&t),
                layer,
            )
        },
        (360., 400.),
        false,
    );
    assert!(h.find("unsafe-prompt").is_none());
    assert!(h.a11y("accessible").is_some());
}
#[test]
fn v2_69_confirm_respects_host_focus_after_callback() {
    let mut h = Harness::new(
        false,
        |s, cx| {
            let t = theme(cx);
            let mut layer = Vec::new();
            let base = col()
                .child(
                    Button::row("opener", "Open")
                        .on_press(|s: &mut bool, _| *s = true)
                        .build(&t),
                )
                .child(
                    Button::row("restore", "Restore")
                        .on_press(|_: &mut bool, _| {})
                        .build(&t),
                );
            if *s {
                ConfirmDestructive::new("confirm", "Confirm", "Fictício")
                    .opener("opener")
                    .on_cancel(|s: &mut bool, _| *s = false)
                    .on_confirm(|s: &mut bool, tx| {
                        *s = false;
                        tx.focus("restore");
                    })
                    .build(&t, &mut layer);
            }
            root(base, layer)
        },
        (360., 400.),
        false,
    );
    h.press("opener");
    h.press("confirm-do");
    assert!(!*h.state());
    assert!(h.find("restore").unwrap().focused);
}
#[test]
fn v2_49_empty_kind_decorations_are_distinct() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = theme(cx);
            col()
                .child(
                    EmptyState::new("done", "All done")
                        .kind(EmptyStateKind::Success)
                        .build(&t),
                )
                .child(EmptyState::new("none", "No results").build(&t))
                .child(
                    EmptyState::new("fail", "Unavailable")
                        .kind(EmptyStateKind::Unavailable)
                        .build(&t),
                )
        },
        (360., 600.),
        false,
    );
    assert_eq!(h.find("done-symbol").unwrap().text, "✓");
    assert_eq!(h.find("none-symbol").unwrap().text, "—");
    assert_eq!(h.find("fail-symbol").unwrap().text, "!");
}
#[test]
fn v2_62_clicked_tooltip_closes_after_pointer_leave_and_tab() {
    let mut h = Harness::new(
        PreviewState::default(),
        |s, cx| {
            let t = theme(cx);
            let mut layer = Vec::new();
            let tip = Tooltip::new("pinned-tip", "Help", text("Trigger"))
                .anchor_label("Trigger")
                .open(s.showing())
                .on_toggle(|s: &mut PreviewState, event, _| s.apply(event))
                .build(&t, &mut layer);
            root(
                col().gap(80.).child(tip).child(
                    Button::row("outside", "Outside")
                        .on_press(|_: &mut PreviewState, _| {})
                        .build(&t),
                ),
                layer,
            )
        },
        (360., 300.),
        false,
    );
    h.press("pinned-tip-anchor");
    h.frame(0.);
    assert!(h.state().showing());
    h.pointer_move(350., 290.);
    h.frame(0.);
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("outside").unwrap().focused);
    assert!(!h.state().showing());
    assert!(h.find("pinned-tip").is_none());
    h.press("pinned-tip-anchor");
    h.frame(0.);
    assert!(h.state().showing());
    h.press("outside");
    h.frame(0.);
    assert!(!h.state().showing());
}

#[test]
fn accordion_controls_resolve_only_to_mounted_panel() {
    let mut h = Harness::new(
        (false, 0usize),
        |s, cx| {
            let t = theme(cx);
            Accordion::new(
                "acc",
                "Section",
                Button::row("acc-inner", "Inner action")
                    .on_press(|s: &mut (bool, usize), _| s.1 += 1)
                    .build(&t),
            )
            .open(s.0)
            .on_toggle(|s: &mut (bool, usize), open, _| s.0 = open)
            .build(&t)
        },
        (360., 400.),
        false,
    );
    let closed = |h: &Harness<(bool, usize)>| {
        let head = h.a11y("acc-heading").unwrap();
        assert!(
            head["controls"].is_null(),
            "dangling closed relationship {head}"
        );
        assert!(
            head["states"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v == "collapsed")
        );
        assert!(h.a11y("acc-body").is_none());
        assert!(h.a11y("acc-inner").is_none());
    };
    closed(&h);
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("acc-heading").unwrap().focused);
    h.key(Key::Enter);
    h.frame(0.);
    let head = h.a11y("acc-heading").unwrap();
    assert_eq!(head["controls"][0], "acc-body");
    assert!(
        head["states"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "expanded")
    );
    let panel = h.a11y("acc-body").unwrap();
    assert_eq!(panel["role"], "group");
    assert_eq!(panel["children"][0]["key"], "acc-inner");
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("acc-inner").unwrap().focused);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(*h.state(), (true, 1));
    h.key(Key::Escape);
    h.frame(0.);
    assert_eq!(*h.state(), (false, 1));
    assert!(h.find("acc-heading").unwrap().focused);
    closed(&h);
    h.press("acc-heading");
    h.frame(0.);
    assert_eq!(h.a11y("acc-heading").unwrap()["controls"][0], "acc-body");
    h.press("acc-heading");
    h.frame(0.);
    closed(&h);
}

#[test]
fn confirm_destructive_exposes_modal_alert_role_and_consequence() {
    let mut h = Harness::new(
        (false, 0usize, 0usize),
        |s, cx| {
            let t = theme(cx);
            let base = Button::row("opener", "Open prompt")
                .on_press(|s: &mut (bool, usize, usize), _| s.0 = true)
                .build(&t);
            let mut layer = Vec::new();
            if s.0 {
                ConfirmDestructive::new("confirm", "Confirm removal", "Remove the sample item?")
                    .opener("opener")
                    .on_cancel(|s: &mut (bool, usize, usize), _| {
                        s.0 = false;
                        s.1 += 1;
                    })
                    .on_confirm(|s: &mut (bool, usize, usize), _| {
                        s.0 = false;
                        s.2 += 1;
                    })
                    .build(&t, &mut layer);
            }
            root(base, layer)
        },
        (360., 500.),
        false,
    );
    h.press("opener");
    h.frame(0.);
    let dialog = h.a11y("confirm").unwrap();
    assert_eq!(
        dialog["role"], "alert-dialog",
        "destructive confirmation ownership: {dialog}"
    );
    assert_eq!(dialog["name"], "Confirm removal");
    assert_eq!(dialog["description"], "Remove the sample item?");
    assert!(
        dialog["states"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "modal")
    );
    assert!(h.find("confirm-cancel").unwrap().focused);
    assert!(h.a11y("opener").is_none());
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(*h.state(), (false, 1, 0));
    assert!(h.find("opener").unwrap().focused);
    h.press("opener");
    h.frame(0.);
    h.key(Key::Escape);
    h.frame(0.);
    assert_eq!(*h.state(), (false, 2, 0));
    assert!(h.find("opener").unwrap().focused);
    h.press("opener");
    h.frame(0.);
    h.press("confirm-do");
    h.frame(0.);
    assert_eq!(*h.state(), (false, 2, 1));
}

#[test]
fn generic_dialog_keeps_ordinary_modal_role() {
    let h = Harness::new(
        (),
        |_, cx| {
            let mut layer = Vec::new();
            Dialog::new("ordinary", "Details")
                .body(text("General information"))
                .on_close(|_: &mut (), _| {})
                .build(&theme(cx), &mut layer);
            root(col(), layer)
        },
        (360., 500.),
        false,
    );
    let dialog = h.a11y("ordinary").unwrap();
    assert_eq!(dialog["role"], "dialog");
    assert_eq!(dialog["name"], "Details");
    assert!(dialog["description"].is_null());
    assert!(
        dialog["states"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "modal")
    );
}
