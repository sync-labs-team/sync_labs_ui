use crate::testing::{Harness, Key};
use crate::{Accent, Button, Ctx, Node, Theme, VirtualList, VirtualListItem, col, text};
use std::cell::Cell;

struct State {
    rows: Vec<VirtualListItem>,
    selected: String,
    picks: Vec<String>,
    actions: Vec<String>,
    factories: Cell<usize>,
    passive: bool,
    plant_inner_action: bool,
    viewport: f32,
    row: f32,
    loading: bool,
}

fn fixture(count: usize, passive: bool) -> State {
    State {
        rows: (0..count)
            .map(|i| VirtualListItem::new(format!("r{i:05}"), format!("Item {i:05}")))
            .collect(),
        selected: "r00000".into(),
        picks: vec![],
        actions: vec![],
        factories: Cell::new(0),
        passive,
        plant_inner_action: false,
        viewport: 220.,
        row: 44.,
        loading: false,
    }
}

fn key(id: &str) -> String {
    format!("list-item-{}-{id}", id.len())
}

fn view(s: &State, cx: &Ctx) -> Node {
    let theme = Theme::new(cx.system_dark, Accent::Blue);
    let mut list = VirtualList::new(
        "list",
        "Records",
        &s.rows,
        s.viewport,
        s.row,
        move |s: &State, row: &VirtualListItem| {
            s.factories.set(s.factories.get() + 1);
            // In passive mode this row owns a distinct host action. Interactive
            // content is not hidden or wrapped in an implicit row action.
            if s.passive || s.plant_inner_action {
                let id = row.id.clone();
                Button::row(format!("action-{id}"), format!("Inspect {}", row.label))
                    .on_press(move |s: &mut State, _| s.actions.push(id.clone()))
                    .build(&theme)
            } else {
                text(row.label.clone())
                    .key(format!("body-{}", row.id))
                    .color(theme.tone().text)
                    .wrap()
            }
        },
    )
    .loading(s.loading);
    if !s.passive {
        list = list
            .selected(Some(&s.selected))
            .on_pick(|s: &mut State, id, _| {
                s.selected = id.clone();
                s.picks.push(id);
            });
    }
    col().w_full().h_full().child(list.build(&theme))
}

fn settle(h: &mut Harness<State>) {
    for _ in 0..30 {
        h.frame(1. / 60.);
    }
}
fn press(h: &mut Harness<State>, k: Key) {
    h.key(k);
    settle(h);
}
fn mounted(h: &Harness<State>, role: &str) -> usize {
    h.all()
        .iter()
        .filter(|r| r.role == role && r.key.starts_with("list-item-"))
        .count()
}
fn active(h: &Harness<State>, id: &str) {
    assert!(h.find("list").unwrap().focused);
    assert!(!h.find(&key(id)).unwrap().focused);
    assert_eq!(
        h.a11y("list").unwrap()["activeDescendant"].as_str(),
        Some(key(id).as_str())
    );
}

#[test]
fn virtual_list_bounded_factory_stable_focus_and_host_selection() {
    let mut s = fixture(10_000, false);
    s.rows.push(VirtualListItem::new("r00000", "duplicate"));
    s.rows.push(VirtualListItem::new("", "empty"));
    let mut h = Harness::new(s, view, (360., 300.), false);
    settle(&mut h);
    assert_eq!(h.find("list").unwrap().role, "listbox");
    assert_eq!(h.find("list").unwrap().rect.h, 220.);
    assert!(mounted(&h, "option") > 3 && mounted(&h, "option") < 40);
    assert!(
        h.state().factories.get() < 100,
        "factory eager for 10k rows"
    );
    let first = h.a11y(&key("r00000")).unwrap();
    assert_eq!(first["position"], 1);
    // Rune reports flat list total on the listbox and each option position on the item.
    let ax = h.a11y("list").unwrap();
    assert_eq!(ax["setSize"], 10_000, "actual listbox AX: {ax}");
    assert!(
        h.a11y("list-items").is_none(),
        "layout stack must not own option semantics"
    );
    assert!(
        ax["children"]
            .as_array()
            .unwrap()
            .iter()
            .any(|n| n["key"] == key("r00000"))
    );
    assert_eq!(h.find(&key("r00000")).unwrap().label, "Item 00000");
    assert!(h.find(&key("r09999")).is_none());
    assert!(h.a11y(&key("r09999")).is_none());
    press(&mut h, Key::Tab);
    active(&h, "r00000");
    h.wheel("list", -100_000.);
    settle(&mut h);
    assert!(h.find("list").unwrap().focused);
    assert!(h.a11y(&key("r00000")).is_none());
    assert!(h.a11y("list").unwrap()["activeDescendant"].is_null());
    assert!(h.state().picks.is_empty());
    assert_eq!(h.state().selected, "r00000");
    press(&mut h, Key::End);
    active(&h, "r09999");
    assert_eq!(h.state().picks, ["r09999"]);
    assert_eq!(h.a11y(&key("r09999")).unwrap()["position"], 10_000);
    assert!(mounted(&h, "option") < 40);
    press(&mut h, Key::End); // reveal same target, no duplicate callback
    assert_eq!(h.state().picks, ["r09999"]);
    press(&mut h, Key::Home);
    active(&h, "r00000");
    press(&mut h, Key::Down);
    active(&h, "r00001");
    press(&mut h, Key::Enter);
    assert_eq!(h.state().picks, ["r09999", "r00000", "r00001", "r00001"]);
    h.update(|s, _| {
        s.rows[1].label = "Updated".into();
        s.rows.swap(1, 2);
    });
    settle(&mut h);
    assert_eq!(h.find(&key("r00001")).unwrap().label, "Updated");
    assert_eq!(h.a11y(&key("r00001")).unwrap()["position"], 3);
    assert_eq!(h.state().selected, "r00001");
    assert_eq!(h.state().picks.len(), 4);
    h.press(&key("r00002"));
    settle(&mut h);
    active(&h, "r00002");
    assert_eq!(h.state().picks.len(), 5);
    h.update(|s, _| s.rows.retain(|row| row.id != "r00002"));
    settle(&mut h);
    assert_eq!(h.state().selected, "r00002"); // host owns stale selection
    assert!(h.find("list").unwrap().focused);
    assert!(h.find(&key("r00002")).is_none());
    assert_eq!(h.state().picks.len(), 5);
}

#[test]
fn virtual_list_passive_rows_preserve_host_child_actions() {
    let mut h = Harness::new(fixture(200, true), view, (360., 300.), true);
    settle(&mut h);
    assert_eq!(h.find("list").unwrap().role, "list");
    assert!(!h.inspect("list").unwrap().focusable);
    assert_eq!(h.find(&key("r00000")).unwrap().role, "listitem");
    assert_eq!(h.find("action-r00000").unwrap().role, "button");
    assert!(mounted(&h, "listitem") < 40);
    press(&mut h, Key::Tab);
    assert!(h.find("action-r00000").unwrap().focused);
    press(&mut h, Key::Enter);
    assert_eq!(h.state().actions, ["r00000"]);
    assert!(h.state().picks.is_empty());
    h.press("action-r00001");
    settle(&mut h);
    assert_eq!(h.state().actions, ["r00000", "r00001"]);
}

#[test]
fn virtual_list_selectable_factory_inert_child_cannot_activate_or_focus() {
    let mut s = fixture(20, false);
    s.plant_inner_action = true;
    let mut h = Harness::new(s, view, (360., 300.), false);
    settle(&mut h);
    let child = h.inspect("action-r00000").expect("planted visual button");
    assert!(child.inert, "selectable body must be effectively inert");
    assert!(h.a11y("action-r00000").is_none());
    press(&mut h, Key::Tab);
    active(&h, "r00000");
    assert!(!h.find("action-r00000").unwrap().focused);
    press(&mut h, Key::Enter);
    assert_eq!(h.state().picks, ["r00000"]);
    assert!(h.state().actions.is_empty());
    let rect = h.find("action-r00001").unwrap().rect;
    h.press_at(rect.x + rect.w / 2., rect.y + rect.h / 2.);
    settle(&mut h);
    active(&h, "r00001");
    assert_eq!(h.state().picks, ["r00000", "r00001"]);
    assert!(h.state().actions.is_empty());
}

#[test]
fn virtual_list_page_keys_move_one_viewport_of_rows_and_clamp() {
    // 220pt viewport / 44pt rows: a page is 5 rows.
    let mut h = Harness::new(fixture(10_000, false), view, (360., 300.), false);
    settle(&mut h);
    press(&mut h, Key::Tab);
    press(&mut h, Key::PageDown);
    active(&h, "r00005");
    assert_eq!(h.state().picks, ["r00005"]);
    press(&mut h, Key::PageDown);
    active(&h, "r00010");
    press(&mut h, Key::PageUp);
    press(&mut h, Key::PageUp);
    active(&h, "r00000");
    press(&mut h, Key::PageUp); // already first: no duplicate callback
    active(&h, "r00000");
    assert_eq!(h.state().picks, ["r00005", "r00010", "r00005", "r00000"]);
    press(&mut h, Key::End);
    press(&mut h, Key::PageUp);
    active(&h, "r09994");
    press(&mut h, Key::PageDown);
    press(&mut h, Key::PageDown); // already last: clamped, no callback
    active(&h, "r09999");
    assert_eq!(h.state().picks[4..], ["r09999", "r09994", "r09999"]);
    assert!(mounted(&h, "option") < 40);
}

#[test]
fn virtual_list_heights_are_bounded_and_page_never_stalls() {
    for (viewport, row, want_viewport, want_row) in [
        (f32::NAN, f32::NAN, 320., 44.),
        (f32::INFINITY, f32::NEG_INFINITY, 320., 44.),
        (0., 0., 44., 24.),
        (-5., -5., 44., 24.),
        (5_000., 5_000., 1200., 1200.),
    ] {
        let mut s = fixture(50, false);
        s.viewport = viewport;
        s.row = row;
        let mut h = Harness::new(s, view, (360., 1400.), false);
        settle(&mut h);
        let case = format!("viewport {viewport}, row {row}");
        assert_eq!(h.find("list").unwrap().rect.h, want_viewport, "{case}");
        assert_eq!(h.find(&key("r00000")).unwrap().rect.h, want_row, "{case}");
        press(&mut h, Key::Tab);
        press(&mut h, Key::PageDown);
        // A row taller than the viewport still pages by one row.
        let step = ((want_viewport / want_row).floor() as usize).max(1);
        active(&h, &format!("r{step:05}"));
        assert_eq!(h.state().picks.len(), 1, "{case}");
    }
}

#[test]
fn virtual_list_empty_names_the_set_and_has_nothing_to_activate() {
    for passive in [false, true] {
        let mut h = Harness::new(fixture(0, passive), view, (360., 300.), false);
        settle(&mut h);
        let list = h.find("list").unwrap();
        assert_eq!(list.role, if passive { "list" } else { "listbox" });
        assert_eq!(list.label, "Records");
        assert_eq!(list.rect.h, 220.);
        let empty = h.find("list-empty").expect("empty status");
        assert_eq!(
            (empty.role.as_str(), empty.label.as_str()),
            ("status", "Sem itens")
        );
        assert!(h.a11y("list-empty").is_some());
        assert!(h.a11y("list").unwrap()["activeDescendant"].is_null());
        // Nothing to choose: the empty set is not a tab stop.
        assert!(!h.inspect("list").unwrap().focusable);
        for k in [
            Key::Tab,
            Key::Down,
            Key::PageDown,
            Key::End,
            Key::Enter,
            Key::Space,
        ] {
            press(&mut h, k);
        }
        assert!(!h.find("list").unwrap().focused);
        assert!(h.state().picks.is_empty());
        assert_eq!(mounted(&h, "option") + mounted(&h, "listitem"), 0);
    }
}

#[test]
fn virtual_list_loading_is_host_state_and_keeps_supplied_rows_usable() {
    let mut s = fixture(0, false);
    s.loading = true;
    let mut h = Harness::new(s, view, (360., 300.), false);
    settle(&mut h);
    let status = h.find("list-empty").expect("loading status");
    assert_eq!(
        (status.role.as_str(), status.label.as_str()),
        ("status", "Carregando")
    );
    assert!(!h.inspect("list").unwrap().focusable);
    // The host delivers a page while still loading more: rows work; the empty state leaves.
    h.update(|s, _| s.rows = fixture(30, false).rows);
    settle(&mut h);
    assert!(h.find("list-empty").is_none());
    press(&mut h, Key::Tab);
    press(&mut h, Key::PageDown);
    active(&h, "r00005");
    h.update(|s, _| {
        s.loading = false;
        s.rows.clear();
    });
    settle(&mut h);
    assert_eq!(h.find("list-empty").unwrap().label, "Sem itens");
}

#[test]
fn virtual_list_loading_with_rows_is_busy_and_announced_outside_the_set() {
    let mut s = fixture(30, false);
    s.loading = true;
    let mut h = Harness::new(s, view, (360., 300.), false);
    settle(&mut h);
    // Busy as the OS reader gets it (the JSON dump has it too since gap 35 closed, docs/rune.md).
    assert_eq!(
        h.os_busy("list"),
        Some(true),
        "listbox busy for the OS reader"
    );
    let status = h
        .a11y("list-loading")
        .expect("loading status while rows are shown");
    assert_eq!(
        (status["role"].as_str(), status["name"].as_str()),
        (Some("status"), Some("Carregando"))
    );
    assert!(
        status["states"]
            .as_array()
            .is_some_and(|s| s.iter().any(|v| v == "live-polite")),
        "the loading status must be announced: {status}"
    );
    let list = h.a11y("list").unwrap();
    assert!(
        list["children"]
            .as_array()
            .unwrap()
            .iter()
            .all(|n| n["key"] != "list-loading"),
        "the status is not a child of the ordered set"
    );
    press(&mut h, Key::Tab);
    press(&mut h, Key::PageDown);
    active(&h, "r00005");
    h.update(|s, _| s.loading = false);
    settle(&mut h);
    assert!(h.a11y("list-loading").is_none());
    assert_eq!(h.os_busy("list"), Some(false));
}

#[test]
fn virtual_list_invalid_selection_keys_that_stay_on_the_cursor_do_not_pick() {
    let mut s = fixture(50, false);
    s.selected = "missing".into();
    let mut h = Harness::new(s, view, (360., 300.), false);
    settle(&mut h);
    press(&mut h, Key::Tab);
    // Focus settled on the listbox: the first row is the cursor, the host still selects nothing.
    active(&h, "r00000");
    for k in [Key::PageUp, Key::Home, Key::Up] {
        press(&mut h, k);
        active(&h, "r00000");
    }
    assert!(
        h.state().picks.is_empty(),
        "no move, no host change: {:?}",
        h.state().picks
    );
    assert_eq!(h.state().selected, "missing");
    press(&mut h, Key::Space); // explicit activation still picks the cursor
    assert_eq!(h.state().picks, ["r00000"]);
}

#[test]
fn virtual_list_draws_one_bordered_surface_with_inset_flush_rows() {
    use crate::theme::colour;
    use sync_labs_ui_tokens as tok;
    for dark in [false, true] {
        let q = Theme::new(dark, Accent::Blue).tone();
        let mut h = Harness::new(fixture(20, false), view, (360., 300.), dark);
        settle(&mut h);
        let list = h.inspect("list").unwrap();
        assert_eq!(list.fill, colour(q.card), "dark {dark}");
        assert_eq!(list.radius, tok::RADIUS.field);
        assert!(list.clips);
        // The scroll clip covers the border box: rows scrolled under the edge would paint over
        // a border of the set itself. The border is a separate edge painted above the set.
        let edge = h.inspect("list-edge").expect("edge above the set");
        assert_eq!(edge.border_color, Some(colour(q.sep)));
        assert_eq!((edge.radius, edge.fill.a), (tok::RADIUS.field, 0.));
        assert_eq!(edge.rect, list.rect);
        let parent = h.inspect_parent("list-edge").unwrap();
        assert_eq!(h.inspect_parent("list").unwrap().path, parent.path);
        assert!(h.a11y("list-edge").is_none(), "decoration only");
        let (first, second) = (
            h.inspect(&key("r00000")).unwrap(),
            h.inspect(&key("r00001")).unwrap(),
        );
        // Rows are bands of the one surface: square, no card fill, no notches between them.
        assert_eq!((first.radius, second.radius), (0., 0.));
        assert_eq!(first.fill, colour(q.fill2), "selected row");
        assert_eq!(
            second.fill.a, 0.,
            "unselected row paints no card of its own"
        );
        assert_eq!(
            second.border_color,
            Some(colour(q.sep)),
            "hairline between rows"
        );
        assert!((first.rect[1] + first.rect[3] - second.rect[1]).abs() < 0.5);
        let body = h.find("body-r00001").unwrap().rect;
        assert!(
            body.x >= second.rect[0] + tok::SPACE.l - 0.5,
            "text must not touch the edge: {body:?} in {:?}",
            second.rect
        );
    }
}

#[test]
fn virtual_list_empty_and_loading_are_centred_states() {
    for loading in [false, true] {
        let mut s = fixture(0, false);
        s.loading = loading;
        let mut h = Harness::new(s, view, (360., 300.), false);
        settle(&mut h);
        let list = h.find("list").unwrap().rect;
        let state = h.find("list-empty").unwrap();
        assert_eq!(
            state.label,
            if loading { "Carregando" } else { "Sem itens" }
        );
        let glyph = h.find("list-empty-glyph").expect("state glyph").rect;
        let (cx, cy) = (list.x + list.w / 2., list.y + list.h / 2.);
        assert!(
            (glyph.x + glyph.w / 2. - cx).abs() < 1.,
            "glyph centred: {glyph:?} in {list:?}"
        );
        assert!(
            state.rect.y > list.y + 20. && (state.rect.y + state.rect.h / 2. - cy).abs() < 1.,
            "state centred in the viewport: {:?} in {list:?}",
            state.rect
        );
        let ax = h.a11y("list-empty").unwrap();
        assert!(
            ax["states"]
                .as_array()
                .is_some_and(|s| s.iter().any(|v| v == "live-polite"))
        );
    }
}
