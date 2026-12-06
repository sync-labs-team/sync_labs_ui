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
        220.,
        44.,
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
    );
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
