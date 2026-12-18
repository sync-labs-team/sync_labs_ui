use super::*;
use crate::testing::{Harness, Key};

#[derive(Default)]
struct Host {
    selected: bool,
    moves: Vec<(TransferSide, Vec<String>)>,
}

fn view(s: &Host, cx: &Ctx) -> Node {
    TransferList::new(
        "transfer",
        "Permissions",
        "Available",
        "Assigned",
        &[
            TransferItem::new("a", "Read").selected(s.selected),
            TransferItem::new("b", "Write")
                .selected(true)
                .disabled(true),
            TransferItem::new("a", "Duplicate"),
            TransferItem::new("", "Missing"),
        ],
        &[TransferItem::new("c", "Admin").selected(true)],
    )
    .on_select(|s: &mut Host, _, _, selected, _| s.selected = selected)
    .on_move(|s: &mut Host, from, ids, _| s.moves.push((from, ids.to_vec())))
    .build(&Theme::new(cx.system_dark, Accent::Blue))
}

#[test]
fn transfer_list_host_owned_selection_and_moves() {
    let mut h = Harness::new(Host::default(), view, (640., 600.), false);
    assert_eq!(h.a11y("transfer").unwrap()["name"], "Permissions");
    assert_eq!(h.a11y("transfer-left-a").unwrap()["role"], "check-box");
    assert!(
        h.a11y("transfer-left-b").unwrap()["states"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "disabled")
    );
    h.press("transfer-move-left");
    assert!(h.state().moves.is_empty());
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("transfer-left-a").unwrap().focused);
    h.key(Key::Space);
    h.frame(0.);
    assert!(h.state().selected);
    h.press("transfer-move-left");
    assert_eq!(h.state().moves, [(TransferSide::Left, vec!["a".into()])]);
    h.press("transfer-move-right");
    assert_eq!(h.state().moves[1], (TransferSide::Right, vec!["c".into()]));
    assert!(h.find("transfer-left-a").is_some());
    assert!(h.find("transfer-left-").is_none());
}

#[test]
fn transfer_list_missing_actions_and_empty_lists_are_inert() {
    let h = Harness::new(
        (),
        |_, cx| {
            TransferList::new(
                "t",
                "Permissions",
                "Available",
                "Assigned",
                &[TransferItem::new("a", "Read").selected(true)],
                &[],
            )
            .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 600.),
        true,
    );
    for key in ["t-left-a", "t-move-left", "t-move-right"] {
        let a = h.a11y(key).unwrap();
        assert!(
            a["states"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v == "disabled"),
            "{a}"
        );
    }
    assert_eq!(h.a11y("t-right").unwrap()["name"], "Assigned");
}

#[test]
fn transfer_list_long_labels_fit_narrow_viewport() {
    const LONG_ITEM: &str = "Read the detailed permission for every application and workspace";
    const LONG_DESTINATION: &str = "Assigned to the current application and all workspaces";
    let mut h = Harness::new(
        false,
        |_, cx| {
            TransferList::new(
                "n",
                "Permissions",
                "Available",
                LONG_DESTINATION,
                &[TransferItem::new("read", LONG_ITEM).selected(true)],
                &[],
            )
            .on_select(|_: &mut bool, _, _, _, _| {})
            .on_move(|moved: &mut bool, _, _, _| *moved = true)
            .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (210., 800.),
        false,
    );
    let pane = h.find("n-left").unwrap().rect;
    let row = h.find("n-left-read").unwrap().rect;
    let action = h.find("n-move-left").unwrap().rect;
    assert!(pane.x + pane.w <= 210.5, "{pane:?}");
    assert!(row.x + row.w <= pane.x + pane.w + 0.5, "{row:?} {pane:?}");
    assert!(
        action.x + action.w <= pane.x + pane.w + 0.5,
        "{action:?} {pane:?}"
    );
    let text = h.inspect_text(LONG_ITEM).unwrap().rect;
    assert!(text[0] >= row.x + 20., "{text:?} {row:?}");
    assert!(text[0] + text[2] <= row.x + row.w + 0.5, "{text:?} {row:?}");
    let action_label = format!("Mover para {LONG_DESTINATION}");
    let text = h.inspect_text(&action_label).unwrap().rect;
    assert!(
        text[0] >= action.x && text[0] + text[2] <= action.x + action.w + 0.5,
        "{text:?} {action:?}"
    );
    assert!(
        text[1] + text[3] <= action.y + action.h + 0.5,
        "{text:?} {action:?}"
    );
    h.press("n-move-left");
    assert!(*h.state());
}
