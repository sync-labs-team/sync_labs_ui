use crate::testing::{Harness, Key};
use crate::{Accent, Ctx, Node, Theme, Tree, TreeLoadState, TreeNode, col};
use std::cell::Cell;

thread_local! {
    static VIEW_BUILDS: Cell<usize> = const { Cell::new(0) };
}

struct State {
    nodes: Vec<TreeNode>,
    expanded: Vec<String>,
    selected: String,
    picks: Vec<String>,
    toggles: Vec<(String, bool)>,
    height: Option<f32>,
    lazy: Option<TreeLoadState>,
}

fn state(n: usize) -> State {
    State {
        nodes: vec![
            TreeNode::new("root", "Root").children(
                (0..n)
                    .map(|i| TreeNode::new(format!("r{i:05}"), format!("Item {i:05}")))
                    .collect(),
            ),
            TreeNode::new("tail", "Tail"),
        ],
        expanded: vec!["root".into()],
        selected: "root".into(),
        picks: vec![],
        toggles: vec![],
        height: Some(220.),
        lazy: None,
    }
}

fn view(s: &State, cx: &Ctx) -> Node {
    VIEW_BUILDS.with(|builds| builds.set(builds.get() + 1));
    let mut tree = Tree::new("tree", "Records", &s.nodes)
        .expanded(&s.expanded)
        .selected(Some(&s.selected))
        .on_pick(|s: &mut State, id, _| {
            s.selected = id.clone();
            s.picks.push(id);
        })
        .on_toggle(|s: &mut State, id, open, _| {
            s.toggles.push((id.clone(), open));
            if open {
                if !s.expanded.contains(&id) {
                    s.expanded.push(id);
                }
            } else {
                s.expanded.retain(|expanded| expanded != &id);
            }
        });
    if let Some(height) = s.height {
        tree = tree.virtual_rows::<State>(height);
    }
    if let Some(lazy) = &s.lazy {
        tree = tree.lazy_branch("root", lazy.clone());
    }
    col()
        .w_full()
        .h_full()
        .child(tree.build(&Theme::new(cx.system_dark, Accent::Blue)))
}

fn settle(h: &mut Harness<State>) {
    for _ in 0..40 {
        h.frame(1. / 60.);
    }
}
fn key(id: &str) -> String {
    format!("tree-row-{}-{id}", id.len())
}
fn mounted(h: &Harness<State>) -> usize {
    h.all()
        .iter()
        .filter(|n| n.role == "treeitem" && n.key.starts_with("tree-row-"))
        .count()
}
fn press_key(h: &mut Harness<State>, k: Key) {
    h.key(k);
    settle(h);
}

fn assert_active(h: &Harness<State>, id: &str) {
    assert!(h.find("tree").unwrap().focused);
    assert!(!h.find(&key(id)).unwrap().focused);
    assert!(h.inspect(&key(id)).unwrap().item_selected);
    assert_eq!(
        h.a11y("tree").unwrap()["activeDescendant"].as_str(),
        Some(key(id).as_str())
    );
}

fn assert_idle(h: &mut Harness<State>) {
    let before = VIEW_BUILDS.with(Cell::get);
    settle(h);
    assert_eq!(VIEW_BUILDS.with(Cell::get), before, "idle rebuild loop");
}

#[test]
fn virtual_tree_10k_rows_bounded_mount_ax_and_wheel() {
    let mut h = Harness::new(state(10_000), view, (360., 300.), false);
    settle(&mut h);
    let start = mounted(&h);
    assert!(start > 3 && start < 40, "mounted rows: {start}");
    assert_eq!(h.find("tree").unwrap().role, "tree");
    assert_eq!(h.find("tree-viewport").unwrap().rect.h, 220.);
    let root = h.inspect(&key("root")).unwrap();
    assert_eq!(root.level, Some(1));
    assert_eq!(root.expanded, Some(true));
    assert!(root.item_selected);
    let child = h.inspect(&key("r00000")).unwrap();
    assert_eq!(child.level, Some(2));
    assert_eq!(child.expanded, None);
    let root_ax = h.a11y(&key("root")).unwrap();
    let child_ax = h.a11y(&key("r00000")).unwrap();
    assert_eq!(root_ax["position"], 1);
    assert_eq!(root_ax["setSize"], 2);
    assert_eq!(child_ax["position"], 1);
    assert_eq!(child_ax["setSize"], 10_000);
    assert!(h.a11y(&key("r09999")).is_none());
    h.wheel("tree-viewport", -100_000.);
    settle(&mut h);
    let later = mounted(&h);
    assert!(later > 0 && later < 40, "distant mounted rows: {later}");
    assert!(h.find(&key("root")).is_none());
    assert!(
        h.all()
            .iter()
            .any(|n| n.role == "treeitem" && n.key != key("root"))
    );
    assert!(h.state().picks.is_empty());
    assert!(h.state().toggles.is_empty());
    assert_eq!(h.state().selected, "root");
    eprintln!("virtual tree logical=10002 mounted {start}->{later}");
}

#[test]
fn virtual_tree_keyboard_reveals_logical_destination_and_selects_once() {
    let mut h = Harness::new(state(10_000), view, (360., 300.), true);
    settle(&mut h);
    press_key(&mut h, Key::Tab);
    assert_active(&h, "root");
    for (k, id) in [
        (Key::End, "tail"),
        (Key::Up, "r09999"),
        (Key::Home, "root"),
        (Key::Right, "r00000"),
        (Key::Left, "root"),
        (Key::Down, "r00000"),
    ] {
        let before = h.state().picks.len();
        press_key(&mut h, k);
        assert_eq!(h.state().selected, id, "destination for {k:?}");
        assert_eq!(h.state().picks.len(), before + 1, "duplicates for {k:?}");
        assert_active(&h, id);
        assert!(mounted(&h) < 40);
    }
    assert!(h.state().toggles.is_empty());
    let before = h.state().picks.len();
    press_key(&mut h, Key::Enter);
    assert_eq!(h.state().picks.len(), before + 1);
    press_key(&mut h, Key::Space);
    assert_eq!(h.state().picks.len(), before + 2);
}

#[test]
fn virtual_tree_stable_container_focus_and_keyboard_recovers() {
    let mut h = Harness::new(state(10_000), view, (360., 300.), false);
    settle(&mut h);
    press_key(&mut h, Key::Tab);
    assert_active(&h, "root");
    assert_idle(&mut h);
    h.wheel("tree-viewport", -100_000.);
    settle(&mut h);
    assert!(h.find("tree").unwrap().focused);
    assert!(h.find(&key("root")).is_none());
    assert!(h.a11y(&key("root")).is_none());
    assert!(h.a11y("tree").unwrap()["activeDescendant"].is_null());
    assert!(mounted(&h) < 40);
    assert!(h.state().picks.is_empty());
    assert_eq!(h.state().selected, "root");
    assert_idle(&mut h);
    press_key(&mut h, Key::End);
    assert_active(&h, "tail");
    assert_eq!(h.state().picks, ["tail"]);
    press_key(&mut h, Key::Down);
    assert_active(&h, "tail");
    assert_eq!(h.state().picks, ["tail"]);
    press_key(&mut h, Key::Home);
    assert_active(&h, "root");
    assert_eq!(h.state().picks, ["tail", "root"]);
    press_key(&mut h, Key::Up);
    assert_eq!(h.state().picks, ["tail", "root"]);
    // Same selected endpoint still reveals after a wheel; no duplicate pick.
    h.wheel("tree-viewport", -100_000.);
    settle(&mut h);
    assert!(h.find(&key("root")).is_none());
    press_key(&mut h, Key::Home);
    assert_active(&h, "root");
    assert_eq!(h.state().picks, ["tail", "root"]);
    // Pointer picks the row once and keeps focus on the stable tree.
    h.press(&key("r00000"));
    settle(&mut h);
    assert_active(&h, "r00000");
    assert_eq!(h.state().picks, ["tail", "root", "r00000"]);
    assert_idle(&mut h);
}

#[test]
fn virtual_tree_same_key_updates_and_collapse_keep_host_selection() {
    let mut h = Harness::new(state(10_000), view, (360., 300.), false);
    settle(&mut h);
    press_key(&mut h, Key::Tab);
    press_key(&mut h, Key::Down);
    h.update(|s, _| {
        s.nodes[0].children[0].label = "Visible updated".into();
        s.nodes[0].children[9_999].label = "Distant updated".into();
    });
    settle(&mut h);
    assert_eq!(h.find(&key("r00000")).unwrap().label, "Visible updated");
    assert!(h.inspect(&key("r00000")).unwrap().item_selected);
    press_key(&mut h, Key::End);
    press_key(&mut h, Key::Up);
    assert_eq!(h.find(&key("r09999")).unwrap().label, "Distant updated");
    let before = h.state().picks.len();
    h.update(|s, _| s.expanded.clear());
    settle(&mut h);
    assert_eq!(h.state().selected, "r09999");
    assert_eq!(h.state().picks.len(), before);
    assert!(h.inspect(&key("root")).unwrap().item_selected);
    assert!(h.find(&key("r09999")).is_none());
    h.update(|s, _| s.expanded.push("root".into()));
    settle(&mut h);
    assert_eq!(h.state().selected, "r09999");
    assert_eq!(h.state().picks.len(), before);
    h.update(|s, _| {
        s.nodes.clear();
        s.height = Some(f32::NAN);
    });
    settle(&mut h);
    assert_eq!(mounted(&h), 0);
    assert_eq!(h.state().picks.len(), before);
}

#[test]
fn lazy_branch_explicit_host_load_state_error_retry_and_resolution() {
    for height in [None, Some(220.)] {
        let mut s = state(0);
        s.height = height;
        s.expanded.clear();
        s.lazy = Some(TreeLoadState::Unloaded);
        let mut h = Harness::new(s, view, (360., 300.), false);
        settle(&mut h);
        assert_eq!(h.inspect(&key("root")).unwrap().expanded, Some(false));
        assert!(h.state().toggles.is_empty());
        press_key(&mut h, Key::Tab);
        press_key(&mut h, Key::Right);
        assert_eq!(h.state().toggles, [("root".into(), true)]);
        assert_eq!(h.inspect(&key("root")).unwrap().expanded, Some(true));
        h.update(|s, _| s.lazy = Some(TreeLoadState::Loading));
        settle(&mut h);
        let root = h.inspect(&key("root")).unwrap();
        assert_eq!(root.label.as_deref(), Some("Root"));
        assert!(root.description.unwrap_or_default().contains("Carregando"));
        assert!(h.inspect_text("Carregando").is_some());
        assert_eq!(h.state().toggles.len(), 1);
        assert!(h.find(&key("child")).is_none());
        h.update(|s, _| s.lazy = Some(TreeLoadState::Failed("Erro da amostra".into())));
        settle(&mut h);
        assert!(
            h.inspect(&key("root"))
                .unwrap()
                .description
                .unwrap_or_default()
                .contains("Erro da amostra")
        );
        press_key(&mut h, Key::Left);
        press_key(&mut h, Key::Right);
        assert_eq!(
            h.state().toggles,
            [
                ("root".into(), true),
                ("root".into(), false),
                ("root".into(), true)
            ]
        );
        // Host result: children already available take precedence over stale status.
        h.update(|s, _| s.nodes[0].children.push(TreeNode::new("child", "Loaded")));
        settle(&mut h);
        assert!(h.find(&key("child")).is_some());
        assert!(h.inspect(&key("root")).unwrap().description.is_none());
        press_key(&mut h, Key::Right);
        assert_eq!(h.state().selected, "child");
        // Host resolves empty, explicitly removes lazy metadata: ordinary leaf.
        h.update(|s, _| {
            s.nodes[0].children.clear();
            s.lazy = None;
        });
        settle(&mut h);
        assert_eq!(h.inspect(&key("root")).unwrap().expanded, None);
        assert!(h.find(&format!("{}-toggle", key("root"))).is_none());
        assert_eq!(h.state().toggles.len(), 3);
    }
}

#[test]
fn lazy_branch_late_host_result_does_not_reopen_or_pick() {
    let mut s = state(0);
    s.expanded.clear();
    s.lazy = Some(TreeLoadState::Unloaded);
    let mut h = Harness::new(s, view, (360., 300.), true);
    let toggle = format!("{}-toggle", key("root"));
    h.press(&toggle);
    settle(&mut h);
    h.update(|s, _| s.lazy = Some(TreeLoadState::Loading));
    settle(&mut h);
    h.press(&toggle);
    settle(&mut h);
    assert_eq!(
        h.state().toggles,
        [("root".into(), true), ("root".into(), false)]
    );
    h.update(|s, _| s.nodes[0].children.push(TreeNode::new("child", "Loaded")));
    settle(&mut h);
    assert!(h.find(&key("child")).is_none());
    assert_eq!(h.inspect(&key("root")).unwrap().expanded, Some(false));
    assert!(h.inspect(&key("root")).unwrap().description.is_none());
    assert_eq!(h.state().toggles.len(), 2);
    assert!(h.state().picks.is_empty());
    h.press(&toggle);
    settle(&mut h);
    assert!(h.find(&key("child")).is_some());
    assert_eq!(h.state().toggles.len(), 3);
    assert!(h.state().picks.is_empty());
}

#[test]
fn virtual_tree_nonselected_chevron_toggles_without_moving_logical_cursor() {
    let mut s = state(2);
    s.selected = "tail".into();
    let mut h = Harness::new(s, view, (360., 300.), false);
    settle(&mut h);
    let toggle = format!("{}-toggle", key("root"));
    h.press(&toggle);
    settle(&mut h);
    assert_active(&h, "tail");
    assert_eq!(h.state().selected, "tail");
    assert_eq!(h.state().toggles, [("root".into(), false)]);
    assert!(h.state().picks.is_empty());
    assert_eq!(h.inspect(&key("root")).unwrap().expanded, Some(false));
    // Navigation follows the host cursor, not the toggled row. This selects
    // root from tail once; if chevron moved the cursor silently there would
    // be no destination above it.
    press_key(&mut h, Key::Up);
    assert_active(&h, "root");
    assert_eq!(h.state().picks, ["root"]);
    assert_eq!(h.state().toggles.len(), 1);
    assert_idle(&mut h);
}
