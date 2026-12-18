use super::*;
use crate::testing::{Harness, Key};

fn theme(cx: &Ctx) -> Theme {
    Theme::new(cx.system_dark, Accent::Blue)
}
#[test]
fn v2_28_tabs_only_active_panel_and_keyboard() {
    let mut h = Harness::new(
        Some(0usize),
        |s, cx| {
            Tabs::new(
                "tabs",
                "Views",
                &[
                    NavItem::new("a", "Alpha"),
                    NavItem::new("b", "Beta").disabled(true),
                    NavItem::new("c", "Gamma"),
                ],
            )
            .selected(*s)
            .panel(0, text("First").key("first"))
            .panel(2, text("Third").key("third"))
            .on_pick(|s: &mut Option<usize>, i, _| *s = Some(i))
            .build(&theme(cx))
        },
        (360., 400.),
        false,
    );
    assert!(h.find("first").is_some() && h.find("third").is_none());
    assert_eq!(h.a11y("tabs-list").unwrap()["role"], "tab-list");
    h.key(Key::Tab);
    h.frame(0.);
    h.key(Key::Right);
    h.frame(0.);
    assert_eq!(*h.state(), Some(2));
    assert!(h.find("third").is_some() && h.find("first").is_none());
    h.key(Key::Home);
    h.frame(0.);
    assert_eq!(*h.state(), Some(0));
}
#[test]
fn v2_29_bottom_nav_current_disabled_and_width() {
    let mut h = Harness::new(
        0usize,
        |s, cx| {
            BottomNav::new(
                "bottom",
                "Nav",
                &[
                    NavItem::new("a", "Hoje").icon(&icons::HOJE),
                    NavItem::new("b", "Projetos de exemplo").icon(&icons::PROJETOS),
                    NavItem::new("c", "Indisponivel").disabled(true),
                ],
            )
            .selected(Some(*s))
            .on_pick(|s: &mut usize, i, _| *s = i)
            .build(&theme(cx))
        },
        (360., 150.),
        false,
    );
    h.press("bottom-b");
    assert_eq!(*h.state(), 1);
    h.press("bottom-c");
    assert_eq!(*h.state(), 1);
    for id in ["bottom-a", "bottom-b", "bottom-c"] {
        let r = h.find(id).unwrap().rect;
        assert!(r.w >= 24. && r.x + r.w <= 360.5);
    }
    assert_eq!(h.a11y("bottom-b").unwrap()["current"], "page");
}
#[test]
fn v2_30_stepper_does_not_pick_pending_or_disabled() {
    let mut h = Harness::new(
        1usize,
        |s, cx| {
            Stepper::new(
                "steps",
                "Etapas",
                &[
                    StepItem::new("a", "Inicial", StepStatus::Completed),
                    StepItem::new("b", "Atual", StepStatus::Current),
                    StepItem::new("c", "Futura", StepStatus::Pending),
                    StepItem::new("d", "Erro", StepStatus::Error).disabled(true),
                ],
                *s,
            )
            .on_pick(|s: &mut usize, i, _| *s = i)
            .build(&theme(cx))
        },
        (360., 400.),
        false,
    );
    assert!(h.find("steps-a").unwrap().rect.y < h.find("steps-b").unwrap().rect.y);
    h.press("steps-c");
    h.press("steps-d");
    assert_eq!(*h.state(), 1);
    h.press("steps-a");
    assert_eq!(*h.state(), 0);
}
#[test]
fn v2_31_pagination_limits_and_empty() {
    let mut h = Harness::new(
        1usize,
        |s, cx| {
            col()
                .child(
                    Pagination::new("pages", "Pags", *s, 12)
                        .on_pick(|s: &mut usize, i, _| *s = i)
                        .build(&theme(cx)),
                )
                .child(
                    Pagination::new("empty", "Vazio", 1, 0)
                        .on_pick(|s: &mut usize, i, _| *s = i)
                        .build(&theme(cx)),
                )
        },
        (360., 400.),
        false,
    );
    h.press("pages-prev");
    assert_eq!(*h.state(), 1);
    h.press("pages-next");
    assert_eq!(*h.state(), 2);
    h.press("pages-last");
    assert_eq!(*h.state(), 12);
    h.press("pages-next");
    assert_eq!(*h.state(), 12);
    assert!(h.find("empty-page-1").is_none());
    for id in ["first", "prev", "next", "last"] {
        assert!(h.find(&format!("empty-{id}")).is_none());
    }
    assert_eq!(h.find("empty-status").unwrap().role, "status");
}
#[test]
fn v2_32_crumbs_compact_expand_and_pick() {
    let mut h = Harness::new(
        (false, String::new()),
        |s, cx| {
            Breadcrumbs::new(
                "crumbs",
                &[
                    Crumb::new("a", "Home"),
                    Crumb::new("b", "Equipe"),
                    Crumb::new("c", "Projeto"),
                    Crumb::new("d", "Documento"),
                ],
            )
            .compact(true)
            .expanded(s.0)
            .on_expand(|s: &mut (bool, String), on, _| s.0 = on)
            .on_pick(|s: &mut (bool, String), id, _| {
                s.1 = id;
                s.0 = false;
            })
            .build(&theme(cx))
        },
        (360., 400.),
        false,
    );
    assert!(h.find("crumbs-crumb-b").is_none());
    h.press("crumbs-more");
    assert!(h.state().0);
    h.press("crumbs-crumb-b");
    assert_eq!(h.state().1, "b");
    assert_eq!(h.a11y("crumbs-crumb-d").unwrap()["current"], "location");
}
#[test]
fn v2_33_link_enter_and_disabled() {
    let mut h = Harness::new(
        0u32,
        |_, cx| {
            col()
                .child(
                    Link::new("link", "Local")
                        .on_activate(|s: &mut u32, _| *s += 1)
                        .build(&theme(cx)),
                )
                .child(
                    Link::new("off", "Off")
                        .disabled(true)
                        .on_activate(|s: &mut u32, _| *s += 10)
                        .build(&theme(cx)),
                )
        },
        (360., 160.),
        false,
    );
    assert_eq!(h.a11y("link").unwrap()["role"], "link");
    h.key(Key::Tab);
    h.frame(0.);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(*h.state(), 1);
    h.press("off");
    assert_eq!(*h.state(), 1);
}
#[test]
fn v2_34_tree_expansion_and_leaf_identity() {
    let mut h = Harness::new(
        (Vec::<String>::new(), String::new()),
        |s, cx| {
            Tree::new(
                "tree",
                "Pastas",
                &[
                    TreeNode::new("a", "A").children(vec![TreeNode::new("b", "B")]),
                    TreeNode::new("c", "C"),
                ],
            )
            .expanded(&s.0)
            .selected(Some(s.1.as_str()))
            .on_toggle(|s: &mut (Vec<String>, String), id, on, _| {
                if on {
                    s.0.push(id)
                } else {
                    s.0.retain(|x| x != &id)
                }
            })
            .on_pick(|s: &mut (Vec<String>, String), id, _| s.1 = id)
            .build(&theme(cx))
        },
        (360., 400.),
        false,
    );
    assert!(h.find("tree-row-1-b").is_none());
    h.key(Key::Tab);
    h.frame(0.);
    h.key(Key::Right);
    h.frame(0.);
    assert_eq!(h.state().0, ["a"]);
    assert!(h.find("tree-row-1-b").is_some());
    h.key(Key::Right);
    h.frame(0.);
    assert_eq!(h.state().1, "b");
    assert!(h.find("tree-row-1-b-toggle").is_none());
}

#[test]
fn tree_kind_labels_opt_in_and_preserve_lazy_status() {
    let h = Harness::new(
        (),
        |_, cx| {
            let items = [
                TreeNode::new("root", "Root").children(vec![TreeNode::new("leaf", "Leaf")]),
                TreeNode::new("lazy", "Lazy"),
            ];
            let t = theme(cx);
            col()
                .w_full()
                .child(Tree::new("default", "Default", &items).build(&t))
                .child(
                    Tree::new("opt", "Optional", &items)
                        .expanded(&["root".into()])
                        .kind_badges(true)
                        .lazy_branch("lazy", TreeLoadState::Loading)
                        .build(&t),
                )
        },
        (180., 400.),
        true,
    );
    assert!(h.find("default-row-4-root-kind").is_none());
    assert_eq!(h.find("opt-row-4-root-kind").unwrap().text, "Grupo");
    assert_eq!(h.find("opt-row-4-leaf-kind").unwrap().text, "Item");
    assert_eq!(h.a11y("opt-row-4-root").unwrap()["description"], "Grupo");
    assert_eq!(h.a11y("opt-row-4-leaf").unwrap()["description"], "Item");
    assert!(h.a11y("opt-row-4-leaf-kind").is_none());
    assert!(h.find("opt-row-4-lazy-kind").is_none());
    assert_eq!(
        h.a11y("opt-row-4-lazy").unwrap()["description"],
        "Carregando"
    );
}

#[test]
fn v2_30_return_to_completed_step_without_skipping_pending() {
    let mut h = Harness::new(
        2usize,
        |s, cx| {
            Stepper::new(
                "steps",
                "Setup",
                &[
                    StepItem::new("a", "Initial", StepStatus::Completed),
                    StepItem::new("b", "Validated", StepStatus::Completed),
                    StepItem::new("c", "Review", StepStatus::Completed),
                    StepItem::new("d", "Pending", StepStatus::Pending),
                ],
                *s,
            )
            .on_pick(|s: &mut usize, i, _| *s = i)
            .build(&theme(cx))
        },
        (360., 400.),
        false,
    );
    h.press("steps-a");
    assert_eq!(*h.state(), 0);
    h.press("steps-c");
    assert_eq!(*h.state(), 2);
    h.press("steps-d");
    assert_eq!(*h.state(), 2);
}
#[test]
fn v2_32_full_and_compact_are_host_state_and_pick_focuses_destination() {
    let mut h = Harness::new(
        (false, false, 4usize),
        |s, cx| {
            let crumbs = [
                Crumb::new("a", "Home"),
                Crumb::new("b", "Team"),
                Crumb::new("c", "Project"),
                Crumb::new("d", "Doc"),
            ];
            col()
                .child(
                    Breadcrumbs::new("crumbs", &crumbs[..s.2])
                        .compact(s.0)
                        .expanded(s.1)
                        .on_expand(|s: &mut (bool, bool, usize), b, _| s.1 = b)
                        .on_pick(|s: &mut (bool, bool, usize), id, tx| {
                            s.2 = match id.as_str() {
                                "a" => 1,
                                "b" => 2,
                                "c" => 3,
                                _ => 4,
                            };
                            s.1 = false;
                            tx.focus("destination")
                        })
                        .build(&theme(cx)),
                )
                .child(
                    Button::row("compact", "Compact")
                        .on_press(|s: &mut (bool, bool, usize), _| s.0 = !s.0)
                        .build(&theme(cx)),
                )
                .child(text("Destination").key("destination").focusable(true))
        },
        (360., 400.),
        false,
    );
    assert!(h.find("crumbs-crumb-b").is_some());
    assert!(h.find("crumbs-more").is_none());
    h.press("compact");
    assert!(h.find("crumbs-crumb-b").is_none());
    h.press("crumbs-more");
    assert!(h.state().1, "disclosure expanded");
    h.frame(1.);
    h.press("crumbs-crumb-b");
    assert_eq!(h.state().2, 2);
    assert!(h.find("crumbs-crumb-c").is_none());
    assert!(h.find("destination").unwrap().focused);
    assert_eq!(h.a11y("crumbs-crumb-b").unwrap()["current"], "location");
}
#[test]
fn v2_29_five_labels_stay_inside_narrow_navigation() {
    let h = Harness::new(
        (),
        |_, cx| {
            BottomNav::new(
                "bottom",
                "Nav",
                &[
                    NavItem::new("a", "Home"),
                    NavItem::new("b", "Long project label"),
                    NavItem::new("c", "Tasks"),
                    NavItem::new("d", "Agents"),
                    NavItem::new("e", "Settings"),
                ],
            )
            .on_pick(|_: &mut (), _, _| {})
            .build(&theme(cx))
        },
        (360., 200.),
        false,
    );
    for id in ["a", "b", "c", "d", "e"] {
        let r = h.find(&format!("bottom-{id}")).unwrap().rect;
        assert!(r.w >= 24. && r.x + r.w <= 360.5)
    }
    assert_eq!(h.find("bottom-b").unwrap().label, "Long project label");
}
#[test]
fn v2_32_compact_without_toggle_keeps_intermediate_destinations() {
    let mut h = Harness::new(
        String::new(),
        |_, cx| {
            Breadcrumbs::new(
                "no-disclosure",
                &[
                    Crumb::new("a", "Home"),
                    Crumb::new("b", "Team"),
                    Crumb::new("c", "Project"),
                    Crumb::new("d", "Doc"),
                ],
            )
            .compact(true)
            .on_pick(|s: &mut String, id, _| *s = id)
            .build(&theme(cx))
        },
        (360., 400.),
        false,
    );
    assert!(h.find("no-disclosure-more").is_none());
    assert!(h.find("no-disclosure-crumb-b").is_some());
    assert!(h.find("no-disclosure-crumb-c").is_some());
    h.press("no-disclosure-crumb-b");
    assert_eq!(h.state(), "b");
}

#[test]
fn v2_disabled_controls_keep_readable_token_paint_without_actions() {
    for dark in [false, true] {
        let h = Harness::new(
            (),
            |_, cx| {
                let t = theme(cx);
                col()
                    .child(
                        Link::new("dim-link", "Unavailable")
                            .disabled(true)
                            .on_activate(|_: &mut (), _| panic!("disabled"))
                            .build(&t),
                    )
                    .child(
                        Stepper::new(
                            "dim-step",
                            "Steps",
                            &[
                                StepItem::new("a", "Active", StepStatus::Current),
                                StepItem::new("b", "Pending", StepStatus::Pending),
                            ],
                            0,
                        )
                        .on_pick(|_: &mut (), _, _| panic!("disabled"))
                        .build(&t),
                    )
                    .child(
                        Chip::new("dim-chip", "Disabled")
                            .disabled(true)
                            .on_toggle(|_: &mut (), _, _| panic!("disabled"))
                            .build(&t),
                    )
            },
            (360., 400.),
            dark,
        );
        for (paint, control) in [
            ("dim-link", "dim-link"),
            ("dim-step-b", "dim-step-b"),
            ("dim-chip", "dim-chip-toggle"),
        ] {
            assert_eq!(
                h.inspect(paint).unwrap().layer_opacity,
                1.,
                "{paint}: use muted tokens instead of reducing entire subtree opacity"
            );
            let a = h.a11y(control).unwrap();
            assert!(
                a["states"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|v| v == "disabled")
            );
            assert!(
                !a["actions"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|v| v == "click" || v == "focus"))
            );
        }
    }
}

#[test]
fn v2_30_horizontal_steps_fit_and_preserve_host_owned_actions() {
    let view = |s: &usize, cx: &Ctx| {
        Stepper::new(
            "steps",
            "Etapas",
            &[
                StepItem::new("a", "Contexto", StepStatus::Completed),
                StepItem::new("b", "Filtros", StepStatus::Completed),
                StepItem::new("c", "Revisão", StepStatus::Pending),
                StepItem::new("d", "Resumo", StepStatus::Error).disabled(true),
            ],
            *s,
        )
        .horizontal(true)
        .on_pick(|s: &mut usize, i, _| *s = i)
        .build(&theme(cx))
    };
    for (width, columns) in [(600., 4), (360., 2), (300., 2)] {
        let h = Harness::new(1usize, view, (width, 400.), false);
        let first = h.find("steps-a").unwrap().rect;
        for (i, key) in ["steps-a", "steps-b", "steps-c", "steps-d"]
            .iter()
            .enumerate()
        {
            let rect = h.find(key).unwrap().rect;
            assert!((rect.w - first.w).abs() < 1.);
            assert!(rect.x >= 0. && rect.x + rect.w <= width + 0.5);
            assert!(rect.h >= 74.);
            if i < columns {
                assert!((rect.y - first.y).abs() < 1.);
            } else {
                assert!(rect.y >= first.y + first.h);
                if i % columns == 0 {
                    assert!((rect.x - first.x).abs() < 1.);
                }
            }
        }
    }
    let mut h = Harness::new(1usize, view, (600., 400.), false);
    let first = h.find("steps-a").unwrap().rect;
    let mut previous = first;
    for key in ["steps-b", "steps-c", "steps-d"] {
        let rect = h.find(key).unwrap().rect;
        assert!((rect.y - first.y).abs() < 1.);
        assert!(rect.x >= previous.x + previous.w && rect.x + rect.w <= 600.5);
        assert!(rect.w >= 24. && rect.h >= 74.);
        previous = rect;
    }
    assert_eq!(h.a11y("steps").unwrap()["role"], "navigation");
    assert_eq!(h.a11y("steps-b").unwrap()["current"], "step");
    assert_eq!(h.a11y("steps-a").unwrap()["value"], "Concluída");
    assert_eq!(h.a11y("steps-c").unwrap()["value"], "Pendente");
    assert_eq!(h.a11y("steps-d").unwrap()["value"], "Erro");
    h.press("steps-c");
    h.press("steps-d");
    assert_eq!(*h.state(), 1);
    h.key(Key::Tab);
    h.frame(0.);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(*h.state(), 0);
    assert_eq!(h.a11y("steps-a").unwrap()["current"], "step");
}

#[test]
fn standalone_link_shows_disclosure_without_changing_breadcrumb() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = theme(cx);
            col()
                .child(
                    Link::new("local-link", "Local")
                        .on_activate(|_: &mut (), _| {})
                        .build(&t),
                )
                .child(Link::new("off-link", "Off").disabled(true).build(&t))
                .child(
                    Breadcrumbs::new("trail", &[Crumb::new("a", "A"), Crumb::new("b", "B")])
                        .build(&t),
                )
        },
        (360., 240.),
        false,
    );
    assert!(h.find("local-link-chevron").is_some());
    assert!(h.a11y("local-link-chevron").is_none());
    assert!(h.find("off-link-chevron").is_none());
    assert!(h.find("trail-crumb-a-chevron").is_none());
}
