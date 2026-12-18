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
