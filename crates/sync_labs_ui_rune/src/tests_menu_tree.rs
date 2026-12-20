use super::*;
use crate::testing::{Harness, Key};

#[derive(Default)]
struct Host {
    path: Vec<String>,
    picks: Vec<String>,
    accept: bool,
    reverse: bool,
    pop_open: bool,
    pop_actions: usize,
    pop_closes: usize,
}

fn engine_key(kind: &str, id: &str) -> String {
    let encoded: String = id.bytes().map(|b| format!("{b:02x}")).collect();
    format!("bar-{kind}-{encoded}")
}
fn trigger(id: &str) -> String {
    format!("{}-trigger", engine_key("root", id))
}
fn button(id: &str) -> String {
    format!("{}-button", engine_key("root", id))
}
fn item(id: &str) -> String {
    engine_key("item", id)
}
fn tree_view(s: &Host, cx: &Ctx) -> Node {
    let theme = Theme::new(cx.system_dark, Accent::Blue);
    let mut layer = vec![];
    let mut file = vec![
        MenuTreeItem::new("new", "New"),
        MenuTreeItem::new("readonly", "Read only").disabled(true),
        MenuTreeItem::new("share", "Share").submenu(vec![
            MenuTreeItem::new("mail", "Mail"),
            MenuTreeItem::new("cloud", "Cloud").submenu(vec![MenuTreeItem::new("drive", "Drive")]),
        ]),
        MenuTreeItem::new("save", "Save"),
        MenuTreeItem::new("save", "Duplicate"),
        MenuTreeItem::new(" ", "Blank"),
    ];
    if s.reverse {
        file.swap(0, 3);
    }
    let menu = Menubar::new(
        "bar",
        "Application menu",
        vec![
            MenuTreeItem::new("file", "File").submenu(file),
            MenuTreeItem::new("disabled-root", "Disabled")
                .disabled(true)
                .submenu(vec![MenuTreeItem::new("unreachable", "Unavailable")]),
            MenuTreeItem::new("edit", "Edit").submenu(vec![MenuTreeItem::new("undo", "Undo")]),
        ],
    )
    .open_path(&s.path)
    .on_root_change(|s: &mut Host, root, _| {
        s.path = root.into_iter().map(str::to_owned).collect();
    })
    .on_submenu_change(|s: &mut Host, path, open| {
        if open {
            s.path = path.to_vec();
        } else if s.path.starts_with(path) {
            s.path.truncate(path.len().saturating_sub(1));
        }
    })
    .on_pick(|s: &mut Host, id, _| {
        s.picks.push(id.to_owned());
        if s.accept {
            s.path.clear();
        }
    })
    .build(&theme, &mut layer);
    root(col().w_full().h_full().pad(12.).child(menu), layer)
}
fn settle(h: &mut Harness<Host>) {
    for _ in 0..4 {
        h.frame(0.05);
    }
}
fn key(h: &mut Harness<Host>, k: Key) {
    h.key(k);
    settle(h);
}

#[test]
fn menubar_nested_keyboard_routes_disabled_and_focus_returns() {
    let mut h = Harness::new(Host::default(), tree_view, (800., 600.), false);
    assert_eq!(h.find("bar").unwrap().role, "menubar");
    h.update(|_, tx| tx.focus(&trigger("file")));
    settle(&mut h);
    assert!(h.find(&button("file")).unwrap().focused);
    key(&mut h, Key::Right);
    assert!(h.find(&button("edit")).unwrap().focused);
    key(&mut h, Key::Left);
    key(&mut h, Key::Down);
    assert_eq!(h.state().path, ["file"]);
    assert!(h.find(&item("new")).unwrap().focused);
    key(&mut h, Key::Down);
    assert!(h.find(&item("share")).unwrap().focused);
    key(&mut h, Key::Right);
    assert_eq!(h.state().path, ["file", "share"]);
    assert!(h.find(&item("mail")).unwrap().focused);
    key(&mut h, Key::Left);
    assert_eq!(h.state().path, ["file"]);
    assert!(h.find(&item("share")).unwrap().focused);
    key(&mut h, Key::Right);
    key(&mut h, Key::Down);
    key(&mut h, Key::Right);
    assert_eq!(h.state().path, ["file", "share", "cloud"]);
    assert!(h.find(&item("drive")).unwrap().focused);
    key(&mut h, Key::Escape);
    assert_eq!(h.state().path, ["file", "share"]);
    key(&mut h, Key::Escape);
    assert_eq!(h.state().path, ["file"]);
    key(&mut h, Key::Escape);
    assert!(h.state().path.is_empty());
    assert!(h.find(&button("file")).unwrap().focused);
    assert!(h.state().picks.is_empty());
}

#[test]
fn menubar_host_owned_pick_stable_ids_and_invalid_duplicates() {
    let mut h = Harness::new(Host::default(), tree_view, (800., 600.), true);
    h.press(&trigger("file"));
    settle(&mut h);
    assert_eq!(h.state().path, ["file"]);
    assert_eq!(h.all().iter().filter(|n| n.key == item("save")).count(), 1);
    assert!(h.find(&item(" ")).is_none());
    h.press(&item("readonly"));
    settle(&mut h);
    assert!(h.state().picks.is_empty());
    h.press(&item("save"));
    settle(&mut h);
    assert_eq!(h.state().picks, ["save"]);
    assert_eq!(h.state().path, ["file"]);
    h.update(|s, _| {
        s.reverse = true;
        s.accept = true;
    });
    settle(&mut h);
    h.press(&item("save"));
    settle(&mut h);
    assert_eq!(h.state().picks, ["save", "save"]);
    assert!(h.state().path.is_empty());
    h.press(&trigger("disabled-root"));
    settle(&mut h);
    assert!(h.state().path.is_empty());
}

fn popover_view(s: &Host, cx: &Ctx) -> Node {
    let theme = Theme::new(cx.system_dark, Accent::Blue);
    let mut layer = vec![];
    let trigger = Button::row("pop-button", "Details")
        .on_press(|s: &mut Host, _| s.pop_open = !s.pop_open)
        .build(&theme)
        .w(110.);
    let content = col().w_full().gap(8.).child(text("Host content")).child(
        Button::row("pop-action", "Apply locally")
            .on_press(|s: &mut Host, _| s.pop_actions += 1)
            .build(&theme),
    );
    let pop = Popover::new("pop", "Details panel", trigger, content)
        .open(s.pop_open)
        .on_close(|s: &mut Host, _| {
            s.pop_open = false;
            s.pop_closes += 1;
        })
        .build(&theme, &mut layer);
    root(col().w_full().h_full().pad(12.).child(pop), layer)
}

#[test]
fn popover_arbitrary_content_action_and_escape_focus_return() {
    let mut h = Harness::new(Host::default(), popover_view, (360., 420.), false);
    assert!(h.find("pop-action").is_none());
    assert_eq!(h.a11y("pop-button").unwrap()["hasPopup"], "dialog");
    assert_eq!(h.inspect("pop-button").unwrap().expanded, Some(false));
    h.press("pop-button");
    settle(&mut h);
    assert!(h.state().pop_open);
    assert_eq!(h.inspect("pop-button").unwrap().expanded, Some(true));
    assert_eq!(
        h.a11y("pop-button").unwrap()["controls"],
        serde_json::json!(["pop-content"])
    );
    assert_eq!(h.find("pop-content").unwrap().role, "dialog");
    assert_eq!(h.find("pop-content").unwrap().label, "Details panel");
    let anchor = h.find("pop-button").unwrap().rect;
    let panel = h.find("pop-content").unwrap().rect;
    assert!(
        (panel.x - anchor.x).abs() <= 1.,
        "aligned below start: {anchor:?} {panel:?}"
    );
    h.press("pop-action");
    settle(&mut h);
    assert_eq!(h.state().pop_actions, 1);
    assert!(h.state().pop_open);
    key(&mut h, Key::Escape);
    assert!(!h.state().pop_open);
    assert_eq!(h.state().pop_closes, 1);
    assert!(h.find("pop-action").is_none());
    assert!(h.find("pop-button").unwrap().focused);
    h.press("pop-button");
    settle(&mut h);
    h.press_at(350., 410.);
    settle(&mut h);
    assert!(!h.state().pop_open);
    assert_eq!(h.state().pop_closes, 2);
}
