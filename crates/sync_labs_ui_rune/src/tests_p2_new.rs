use super::*;
use crate::testing::{Harness, Key};

#[test]
fn swatches_pick_and_disabled() {
    let mut h = Harness::new(
        Accent::Blue,
        |s, cx| {
            let t = Theme::new(cx.system_dark, *s);
            col()
                .child(
                    Swatches::new("sw", "Accent")
                        .selected(*s)
                        .on_pick(|s: &mut Accent, a, _| *s = a)
                        .build(&t),
                )
                .child(
                    Swatches::new("off", "Locked")
                        .selected(*s)
                        .disabled(true)
                        .on_pick(|s: &mut Accent, a, _| *s = a)
                        .build(&t),
                )
        },
        (600., 300.),
        false,
    );
    assert_eq!(h.find("sw").unwrap().role, "radiogroup");
    assert_eq!(h.find("sw-blue").unwrap().label, "Azul");
    assert!(h.inspect("sw-blue").unwrap().item_selected);
    h.key(Key::Tab);
    h.key(Key::Right);
    h.frame(0.);
    assert_eq!(*h.state(), Accent::Indigo);
    h.press("off-forest");
    assert_eq!(*h.state(), Accent::Indigo);
    h.press("sw-forest");
    assert_eq!(*h.state(), Accent::Forest);
}

#[test]
fn tree_branch_selects_and_toggles_by_key() {
    let mut h = Harness::new(
        (false, false),
        |s, cx| {
            TreeBranch::new("branch", "Design")
                .depth(2)
                .selected(s.0)
                .expanded(Some(s.1))
                .on_pick(|s: &mut (bool, bool), _| s.0 = true)
                .on_toggle(|s: &mut (bool, bool), open, _| s.1 = open)
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 100.),
        false,
    );
    assert_eq!(h.find("branch").unwrap().role, "treeitem");
    h.press("branch");
    assert!(h.state().0);
    h.key(Key::Right);
    h.frame(0.);
    assert!(h.state().1);
    h.key(Key::Left);
    h.frame(0.);
    assert!(!h.state().1);
}

#[test]
fn tree_branch_leaf_marker_is_centered_and_passive() {
    let mut h = Harness::new(
        false,
        |selected, cx| {
            let t = Theme::new(cx.system_dark, Accent::Blue);
            tree_group(
                "tree",
                "Workspace",
                [
                    TreeBranch::new("group", "Group")
                        .depth(1)
                        .expanded(Some(false))
                        .build(&t),
                    TreeBranch::new("leaf", "Leaf")
                        .depth(1)
                        .selected(*selected)
                        .on_pick(|s: &mut bool, _| *s = true)
                        .build(&t),
                ],
            )
        },
        (360., 180.),
        false,
    );
    let marker = h
        .find("leaf-leaf-marker")
        .expect("leaf has a visible marker")
        .rect;
    let toggle = h.find("group-toggle").unwrap().rect;
    assert_eq!((marker.w, marker.h), (4., 4.));
    assert!((marker.x + marker.w / 2. - toggle.x - toggle.w / 2.).abs() < 0.5);
    assert!(h.find("group-leaf-marker").is_none());
    assert!(h.a11y("leaf-leaf-marker").is_none());
    assert_eq!(h.a11y("leaf").unwrap()["role"], "tree-item");
    h.press("leaf");
    assert!(*h.state());
}

#[test]
fn markdown_passive_document() {
    let h = Harness::new(
        (),
        |_, cx| {
            Markdown::new(
                "md",
                "# Notes\n\n[Read](https://example.invalid)\n\n- **Task**\n\n`code`",
            )
            .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 300.),
        false,
    );
    assert_eq!(h.find("md").unwrap().role, "group");
    let words: String = h.all().iter().map(|n| n.text.as_str()).collect();
    assert!(words.contains("Read"));
    assert!(words.contains("Task"));
    assert!(words.contains("code"));
}

#[test]
fn dialog_returns_focus_without_confirming() {
    let mut h = Harness::new(
        (false, 0),
        |s, cx| {
            let t = Theme::new(cx.system_dark, Accent::Blue);
            let base = col().child(
                Button::row("open", "Open")
                    .on_press(|s: &mut (bool, i32), _| s.0 = true)
                    .build(&t),
            );
            let mut layer = vec![];
            if s.0 {
                Dialog::new("dialog", "Details")
                    .opener("open")
                    .body(text("Fictional content"))
                    .footer(
                        Button::row("confirm", "Confirm")
                            .on_press(|s: &mut (bool, i32), _| s.1 += 1)
                            .build(&t),
                    )
                    .on_close(|s: &mut (bool, i32), _| s.0 = false)
                    .build(&t, &mut layer);
            }
            root(base, layer)
        },
        (320., 230.),
        false,
    );
    h.press("open");
    h.frame(1.);
    assert_eq!(h.find("dialog").unwrap().role, "dialog");
    assert_eq!(h.find("dialog").unwrap().label, "Details");
    h.key(Key::Tab);
    h.key(Key::Escape);
    h.frame(1.);
    assert_eq!(*h.state(), (false, 0));
    assert!(h.find("open").unwrap().focused);
    h.press("open");
    h.frame(1.);
    let panel = h.inspect("dialog").unwrap();
    let [x, y, w, height] = panel.rect;
    assert!(x >= 0. && y >= 0. && x + w <= 320. && y + height <= 230.);
    let t = Theme::new(false, Accent::Blue);
    assert_eq!(panel.fill, crate::theme::colour(t.tone().card));
    assert_eq!(
        h.inspect("dialog-scrim").unwrap().fill,
        crate::theme::colour(t.tone().scrim_dialog)
    );
    assert_eq!(
        h.inspect("dialog-head").unwrap().border_color,
        Some(crate::theme::colour(t.tone().sep))
    );
    h.press_at(2., 2.);
    h.frame(1.);
    assert_eq!(*h.state(), (false, 0));
    assert!(h.find("open").unwrap().focused);
}

#[test]
fn dialog_height_cap_keeps_footer_visible_and_body_scrollable() {
    for size in [(1280., 800.), (320., 230.)] {
        let mut h = Harness::new(
            (),
            |_, cx| {
                let t = Theme::new(cx.system_dark, Accent::Blue);
                let mut layer = vec![];
                Dialog::new("dialog", "Details")
                    .max_height(322.)
                    .body(col().gap(12.).children((0..12).map(|i| {
                        text(format!("Section {i}"))
                            .key(format!("section-{i}"))
                            .h(64.)
                    })))
                    .footer(Button::row("done", "Done").build(&t))
                    .on_close(|_: &mut (), _| {})
                    .build(&t, &mut layer);
                root(col(), layer)
            },
            size,
            true,
        );
        let panel = h.find("dialog").unwrap().rect;
        let foot = h.find("dialog-foot").unwrap().rect;
        assert!(panel.h <= 322.5 && panel.y >= 0. && panel.y + panel.h <= size.1 + 0.5);
        assert!(foot.y + foot.h <= panel.y + panel.h + 0.5);
        let first_y = h.find("section-0").unwrap().rect.y;
        h.wheel("dialog-body", -300.);
        h.frame(1.);
        assert!(h.find("section-0").unwrap().rect.y < first_y);
        assert_eq!(h.find("dialog-foot").unwrap().rect, foot);
    }
}

#[test]
fn tree_group_has_levels_and_roving_selection() {
    let mut h = Harness::new(
        1usize,
        |s, cx| {
            let t = Theme::new(cx.system_dark, Accent::Blue);
            col().child(tree_group(
                "tree",
                "Projects",
                (0..3).map(|i| {
                    TreeBranch::new(format!("node-{i}"), format!("Node {i}"))
                        .depth(i as u16)
                        .selected(*s == i)
                        .expanded((i == 0).then_some(true))
                        .on_toggle(|_: &mut usize, _, _| {})
                        .on_pick(move |s: &mut usize, _| *s = i)
                        .build(&t)
                }),
            ))
        },
        (360., 200.),
        false,
    );
    assert_eq!(h.find("tree").unwrap().role, "tree");
    assert_eq!(h.inspect("node-2").unwrap().level, Some(3));
    assert!(h.inspect("node-1").unwrap().item_selected);
    assert!(!h.inspect("node-0-toggle").unwrap().focusable);
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("node-1").unwrap().focused);
    for (key, i) in [(Key::Down, 2), (Key::Home, 0), (Key::End, 2), (Key::Up, 1)] {
        h.key(key);
        h.frame(0.);
        assert_eq!(*h.state(), i);
        assert!(h.find(&format!("node-{i}")).unwrap().focused);
    }
}

#[test]
fn swatches_wrap_and_keep_keyboard_choice_narrow() {
    let mut h = Harness::new(
        Accent::Blue,
        |s, cx| {
            let t = Theme::new(cx.system_dark, *s);
            Swatches::new("sw", "Accent")
                .selected(*s)
                .on_pick(|s: &mut Accent, a, _| *s = a)
                .build(&t)
        },
        (240., 480.),
        false,
    );
    let first = h.find("sw-blue").unwrap().rect;
    let last = h.find("sw-sync-labs").unwrap().rect;
    assert!(first.w >= 100. && last.y > first.y);
    for a in Accent::ALL {
        let r = h.find(&format!("sw-{}", a.key())).unwrap().rect;
        assert!(r.x >= 0. && r.x + r.w <= 240.5);
        let dot = h.find(&format!("sw-{}-dot", a.key())).unwrap().rect;
        assert_eq!((dot.w, dot.h), (34., 34.));
    }
    h.key(Key::Tab);
    h.key(Key::End);
    h.frame(0.);
    assert_eq!(*h.state(), Accent::SyncLabs);
    assert!(h.find("sw-sync-labs").unwrap().focused);
    assert!(h.inspect("sw-sync-labs").unwrap().item_selected);
    h.frame(1.);
    assert_eq!(
        h.inspect("sw-sync-labs").unwrap().border_color,
        Some(crate::theme::colour(
            Theme::new(false, Accent::SyncLabs).tone().accent_text
        ))
    );
}
