use super::*;
use crate::testing::Harness;

fn theme(cx: &Ctx) -> Theme {
    Theme::new(cx.system_dark, Accent::Blue)
}
#[test]
fn v2_39_table_sort_select_and_independent_settings() {
    let mut h = Harness::new(
        (String::new(), String::new()),
        |_, cx| {
            let cols = [
                Column::new("name", "Nome").mandatory(true),
                Column::new("qty", "Qtd").align(CellAlign::End),
            ];
            let rows = [
                Row::new("a", vec!["Zero".into(), "0".into()]),
                Row::new("b", vec!["B".into(), "12".into()]),
            ];
            let t = theme(cx);
            col()
                .child(
                    DataTable::new("table", &cols, &rows)
                        .selected(&["b".to_owned()])
                        .on_sort(|s: &mut (String, String), id, _, _| s.0 = id)
                        .on_select(|s: &mut (String, String), id, _| s.1 = id)
                        .build(&t),
                )
                .child(
                    DataTable::new("empty", &cols, &[])
                        .state(TableState::Loading)
                        .build(&t),
                )
        },
        (480., 600.),
        false,
    );
    h.press("table-head-name");
    assert_eq!(h.state().0, "name");
    h.press("table-row-b");
    assert_eq!(h.state().1, "b");
    assert_eq!(h.find("table-cell-a-qty").unwrap().text, "0");
    assert!(h.find("empty-row-a").is_none());
    assert!(h.a11y("empty-state").is_some());
}
#[test]
fn v2_40_board_move_by_keyboard() {
    let mut h = Harness::new(
        String::new(),
        |_, cx| {
            Board::new(
                "board",
                vec![
                    BoardColumn::new("a", "A", vec![BoardCard::new("x", "X", text("Item"))]),
                    BoardColumn::new("b", "B", vec![]),
                ],
            )
            .on_move(|s: &mut String, id, column, _, _| *s = format!("{id}:{column}"))
            .build(&theme(cx))
        },
        (560., 500.),
        false,
    );
    h.press("board-move-x-b");
    assert_eq!(h.state(), "x:b");
}
#[test]
fn v2_41_grouped_list_order_and_action() {
    let mut h = Harness::new(
        String::new(),
        |_, cx| {
            GroupedCardList::new(
                "list",
                vec![
                    Group::new(
                        "a",
                        "Alpha",
                        vec![CardListItem::new("x", "X", text("First"))],
                    ),
                    Group::new("b", "Beta", vec![]),
                ],
            )
            .on_pick(|s: &mut String, id, _| *s = id)
            .build(&theme(cx))
        },
        (360., 500.),
        false,
    );
    h.press("list-item-x");
    assert_eq!(h.state(), "x");
    assert!(h.find("list-empty-b").is_some());
}
#[test]
fn v2_42_43_zero_missing_and_freshness() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = theme(cx);
            col()
                .child(
                    Stat::new("stat", "Itens", "0")
                        .freshness(Freshness::Stale)
                        .build(&t),
                )
                .child(Stat::new("missing", "Itens", "0").missing().build(&t))
                .child(
                    StatusPill::new("status", "Fonte", StatusKind::Neutral)
                        .freshness(Freshness::Missing)
                        .value(None)
                        .origin("DEMO", "09:41")
                        .build(&t),
                )
        },
        (400., 500.),
        false,
    );
    assert_eq!(h.find("stat-value").unwrap().text, "0");
    assert_ne!(h.find("missing-value").unwrap().text, "0");
    assert!(
        h.a11y("status").unwrap()["value"]
            .as_str()
            .unwrap()
            .contains("Ausente")
    );
}
#[test]
fn v2_44_chip_independent_actions() {
    let mut h = Harness::new(
        (false, 0u32),
        |s, cx| {
            Chip::new("chip", "Filter")
                .selected(s.0)
                .on_toggle(|s: &mut (bool, u32), v, _| s.0 = v)
                .on_remove(|s: &mut (bool, u32), _| s.1 += 1)
                .build(&theme(cx))
        },
        (360., 160.),
        false,
    );
    h.press("chip-toggle");
    assert!(h.state().0);
    h.press("chip-remove");
    assert_eq!(h.state().1, 1);
}
#[test]
fn v2_45_timeline_order_and_empty() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = theme(cx);
            col()
                .child(
                    Timeline::new(
                        "times",
                        &[
                            TimelineItem::new("b", "B", "10:00"),
                            TimelineItem::new("a", "A", "09:00"),
                        ],
                    )
                    .build(&t),
                )
                .child(Timeline::new("empty-time", &[]).build(&t))
        },
        (360., 500.),
        false,
    );
    assert!(h.find("times-b").unwrap().rect.y < h.find("times-a").unwrap().rect.y);
    assert!(h.find("empty-time-empty").is_some());
}
#[test]
fn v2_46_graph_zoom_and_pick() {
    let mut h = Harness::new(
        (Viewport::default(), String::new()),
        |s, cx| {
            GraphView::new(
                "graph",
                &[
                    GraphNode::new("a", "A", 60., 60.),
                    GraphNode::new("b", "B", 180., 100.),
                ],
                &[GraphEdge::new("a", "b")],
            )
            .viewport(s.0)
            .on_viewport(|s: &mut (Viewport, String), v, _| s.0 = v)
            .on_pick(|s: &mut (Viewport, String), id, _| s.1 = id)
            .build(&theme(cx))
        },
        (360., 600.),
        false,
    );
    h.press("graph-plus");
    assert!(h.state().0.zoom > 1.);
    h.press("graph-list-a");
    assert_eq!(h.state().1, "a");
    h.press("graph-reset");
    assert_eq!(h.state().0, Viewport::default());
}
#[test]
fn v2_47_52_avatar_group_and_divider() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = theme(cx);
            col()
                .child(
                    AvatarGroup::new(
                        "avatars",
                        &[
                            AvatarMember::new("a", "Ana", AvatarKind::Person),
                            AvatarMember::new("b", "Bia", AvatarKind::Person),
                        ],
                    )
                    .max_visible(1)
                    .build(&t),
                )
                .child(
                    Divider::new("line", DividerOrientation::Horizontal)
                        .semantic(true)
                        .build(&t),
                )
        },
        (360., 160.),
        false,
    );
    assert_eq!(h.find("avatars-more").unwrap().text, "+1");
    let avatar = h.inspect("avatars-avatar-a").unwrap();
    assert!((avatar.rect[2] - 38.).abs() < 0.5);
    let more = h.inspect("avatars-more").unwrap();
    assert!(more.radius >= 14.);
    assert!(more.rect[0] >= avatar.rect[0] + avatar.rect[2] + 4.5);
    assert!(
        h.a11y("avatars").unwrap()["value"]
            .as_str()
            .unwrap()
            .contains("Bia")
    );
    let separator = h.a11y("line").unwrap();
    assert_eq!(separator["role"], "group");
    assert_eq!(separator["roleDescription"], "separator");
    assert_eq!(separator["name"], "Separador");
    assert!(!h.find("line").unwrap().focused);
    assert!(
        !separator["actions"]
            .as_array()
            .is_some_and(|a| a.iter().any(|x| x == "click" || x == "focus"))
    );
}
#[test]
fn v2_39_presentation_preview_is_scoped_to_instance() {
    let mut h = Harness::new(
        TablePresentation::default(),
        |s, cx| {
            let cols = [
                Column::new("name", "Nome").mandatory(true),
                Column::new("qty", "Qtd").align(CellAlign::End),
            ];
            let rows = [Row::new("x", vec!["Item".into(), "0".into()])];
            let t = theme(cx);
            col()
                .child(DataTable::new("independent", &cols, &rows).build(&t))
                .child(
                    DataTable::new("editable", &cols, &rows)
                        .presentation(s)
                        .presentation_controls(true)
                        .on_presentation(|s: &mut TablePresentation, e, _| {
                            let specs = [
                                ColumnSpec::new("name").mandatory(true),
                                ColumnSpec::new("qty").align(CellAlign::End),
                            ];
                            if let Ok(p) = s.clone().edited(e, &specs) {
                                *s = p;
                            }
                        })
                        .build(&t),
                )
        },
        (900., 800.),
        false,
    );
    h.press("editable-pref-scale-150");
    assert_eq!(h.state().scale_pct, 150);
    assert_eq!(h.find("editable-cell-x-qty").unwrap().text, "0");
    let first = h
        .inspect("independent-cell-x-qty")
        .unwrap()
        .text_style
        .unwrap()
        .size;
    let second = h
        .inspect("editable-cell-x-qty")
        .unwrap()
        .text_style
        .unwrap()
        .size;
    assert!((second - first * 1.5).abs() < 0.1);
    assert!(!h.state().columns.is_empty() && h.state().columns[0].visible);
}
#[derive(Default)]
struct DragBoardTest {
    interaction: BoardInteraction,
    moves: Vec<(String, String, usize)>,
}
fn drag_board_view(s: &DragBoardTest, cx: &Ctx) -> Node {
    let t = theme(cx);
    let mut layer = Vec::new();
    let board = Board::new(
        "drag-board",
        vec![
            BoardColumn::new("a", "A", vec![BoardCard::new("x", "X", text("Item"))]),
            BoardColumn::new("b", "B", vec![]),
        ],
    )
    .interaction(&s.interaction, |s: &mut DragBoardTest| &mut s.interaction)
    .on_move(|s: &mut DragBoardTest, id, dest, index, _| s.moves.push((id, dest, index)))
    .reduced_motion(true)
    .build_in(&t, &mut layer);
    root(col().pad(24.).child(text("Offset")).child(board), layer)
}
#[test]
fn v2_40_drag_preview_uses_window_layer_cancels_and_moves() {
    let mut h = Harness::app(
        DragBoardTest::default(),
        drag_board_view,
        (600., 500.),
        false,
    );
    h.reduced_motion(true);
    h.frame(0.);
    let card = h.find("drag-board-card-x").unwrap().rect;
    let dest = h.find("drag-board-column-b").unwrap().rect;
    let start = (card.x + 12., card.y + 12.);
    let target = (dest.x + 20., dest.y + 80.);
    h.pointer_down(start.0, start.1);
    h.pointer_move(target.0, target.1);
    h.frame(0.);
    let preview = h.find("drag-board-drag-preview").unwrap();
    assert!((preview.rect.x - (target.0 - 12.)).abs() < 2.);
    assert!((preview.rect.y - (target.1 - 12.)).abs() < 2.);
    let ghost = h.find("drag-board-card-x").unwrap();
    assert!(ghost.opacity < 0.5, "lifted card must dim: {ghost:?}");
    assert!(h.find("drag-board-zone-b-slot").is_some());
    h.key(crate::testing::Key::Escape);
    h.frame(0.);
    h.pointer_up(target.0, target.1);
    h.frame(0.);
    assert!(h.state().moves.is_empty());
    assert!(h.find("drag-board-drag-preview").is_none());
    h.pointer_down(start.0, start.1);
    h.pointer_move(590., 480.);
    h.frame(0.);
    h.pointer_up(590., 480.);
    h.frame(0.);
    assert!(h.state().moves.is_empty());
    h.pointer_down(start.0, start.1);
    h.pointer_move(target.0, target.1);
    h.frame(0.);
    h.pointer_up(target.0, target.1);
    h.frame(0.);
    assert_eq!(h.state().moves, [("x".to_owned(), "b".to_owned(), 0)]);
}

#[test]
fn v2_40_board_slot_keeps_card_height_option_1() {
    let mut h = Harness::app(
        DragBoardTest::default(),
        drag_board_view,
        (600., 500.),
        false,
    );
    h.reduced_motion(true);
    h.frame(0.);
    let card = h.find("drag-board-card-x").unwrap().rect;
    let dest = h.find("drag-board-column-b").unwrap().rect;
    h.pointer_down(card.x + 12., card.y + 12.);
    h.pointer_move(dest.x + 20., dest.y + 80.);
    h.frame(0.);
    let slot = h.find("drag-board-zone-b-slot").expect("slot opens").rect;
    assert!(
        (slot.h - card.h).abs() < 1.,
        "board (option 1) slot keeps the card height: {} vs {}",
        slot.h,
        card.h
    );
    let info = h.inspect("drag-board-zone-b-slot").unwrap();
    let q = Theme::new(false, Accent::Blue).tone();
    assert_eq!(info.fill, crate::theme::colour(q.fill2));
    assert_eq!(info.radius, sync_labs_ui_tokens::RADIUS.card);
}
#[test]
fn v2_39_table_aria_indices_visible_and_preference_state() {
    let h = Harness::new(
        (),
        |_, cx| {
            let cols = [
                Column::new("a", "Name"),
                Column::new("b", "Hidden"),
                Column::new("c", "Quantity"),
            ];
            let p = TablePresentation {
                columns: vec![ColumnView {
                    id: "b".into(),
                    visible: false,
                    width: 120.,
                    align: CellAlign::Start,
                }],
                ..TablePresentation::default()
            };
            DataTable::new(
                "indexed",
                &cols,
                &[Row::new(
                    "x",
                    vec!["Item".into(), "Hidden".into(), "0".into()],
                )],
            )
            .presentation(&p)
            .presentation_controls(true)
            .on_presentation(|_: &mut (), _, _| {})
            .build(&theme(cx))
        },
        (900., 700.),
        false,
    );
    assert_eq!(h.a11y("indexed-table").unwrap()["rowCount"], 2);
    assert_eq!(h.a11y("indexed-table").unwrap()["columnCount"], 2);
    assert_eq!(h.a11y("indexed-header").unwrap()["rowIndex"], 1);
    assert_eq!(h.a11y("indexed-row-x").unwrap()["rowIndex"], 2);
    assert_eq!(h.a11y("indexed-cell-x-c").unwrap()["columnIndex"], 2);
    assert!(
        h.find("indexed-pref-wide-c")
            .unwrap()
            .label
            .contains("Quantity")
    );
    assert!(
        h.a11y("indexed-pref-scale-100").unwrap()["states"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "checked")
    );
}
#[test]
fn v2_45_timeline_selected_survives_empty_rerender() {
    let mut h = Harness::new(
        (false, String::new()),
        |s, cx| {
            let items = [TimelineItem::new("a", "A", "09:00")];
            Timeline::new("selected-time", if s.0 { &[] } else { &items })
                .selected(Some(&s.1))
                .on_pick(|s: &mut (bool, String), id, _| s.1 = id)
                .build(&theme(cx))
        },
        (360., 300.),
        false,
    );
    h.press("selected-time-a");
    assert_eq!(h.state().1, "a");
    h.update(|s, _| s.0 = true);
    h.frame(0.);
    assert!(h.find("selected-time-a").is_none());
    h.update(|s, _| s.0 = false);
    h.frame(0.);
    assert_eq!(h.a11y("selected-time-a").unwrap()["value"], "Selecionado");
}
#[test]
fn v2_46_invalid_geometry_preserves_textual_topology() {
    let h = Harness::new(
        (),
        |_, cx| {
            GraphView::<()>::new(
                "topology",
                &[
                    GraphNode::new("a", "A", 60., 60.),
                    GraphNode::new("b", "B", f32::NAN, 40.),
                ],
                &[GraphEdge::new("a", "b")],
            )
            .build(&theme(cx))
        },
        (360., 500.),
        false,
    );
    assert!(h.find("topology-node-b").is_none());
    assert!(h.find("topology-list-b").is_some());
    assert!(h.find("topology-edges").unwrap().text.contains("A – B"));
    assert!(h.find("topology-viewport").unwrap().text.contains("Pan"));
}
#[test]
fn v2_43_long_source_zero_and_avatar_stack_narrow() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = theme(cx);
            let members: Vec<_> = (0..20)
                .map(|i| {
                    AvatarMember::new(i.to_string(), format!("Member {i}"), AvatarKind::Person)
                })
                .collect();
            col()
                .w_full()
                .child(
                    StatusPill::new("long-pill", "Fonte", StatusKind::Warn)
                        .freshness(Freshness::Stale)
                        .value(Some("0"))
                        .origin("Origem fictícia longa com muitas palavras", "09:41")
                        .build(&t),
                )
                .child(
                    StatusPill::new("missing-pill", "Ausente", StatusKind::Neutral)
                        .freshness(Freshness::Missing)
                        .value(None)
                        .build(&t),
                )
                .child(
                    AvatarGroup::new("many-avatars", &members)
                        .max_visible(20)
                        .build(&t),
                )
        },
        (200., 400.),
        false,
    );
    let node = h.find("long-pill").unwrap().rect;
    assert!(node.x + node.w <= 200.5);
    let pill = h.find("long-pill-chip").unwrap().rect;
    assert!(pill.x + pill.w <= 200.5);
    let val = h.a11y("long-pill").unwrap()["value"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(val.contains("Atrasado") && val.contains("0") && val.contains("Origem"));
    assert!(
        h.a11y("missing-pill").unwrap()["value"]
            .as_str()
            .unwrap()
            .contains("Ausente")
    );
    let stack = h.find("many-avatars-stack").unwrap().rect;
    assert!(stack.x + stack.w <= 200.5);
}
#[test]
fn v2_41_actionable_card_has_single_focus_and_long_label() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = theme(cx);
            let content = col()
                .child(text("Um título comprido para uma área estreita").wrap())
                .child(
                    Button::row("nested", "Não deve ser ação de um cartão acionável")
                        .on_press(|_: &mut (), _| {})
                        .build(&t),
                );
            GroupedCardList::new(
                "cards",
                vec![Group::new(
                    "group",
                    "Grupo",
                    vec![CardListItem::new(
                        "x",
                        "Um título comprido para uma área estreita",
                        content,
                    )],
                )],
            )
            .selected(Some("x"))
            .on_pick(|_: &mut (), _, _| {})
            .build(&t)
        },
        (220., 350.),
        false,
    );
    assert_eq!(h.a11y("cards-item-x").unwrap()["value"], "Selecionado");
    assert!(h.a11y("nested").is_none());
    let r = h.find("cards-item-x").unwrap().rect;
    assert!(r.x + r.w <= 220.5);
}
#[test]
fn v2_41_card_description_preserves_detail_without_nested_action() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = theme(cx);
            GroupedCardList::new(
                "described",
                vec![Group::new(
                    "g",
                    "Group",
                    vec![
                        CardListItem::new(
                            "a",
                            "Title",
                            col().child(text("Meaningful detail")).child(
                                Button::row("nested-action", "Nested")
                                    .on_press(|_: &mut (), _| {})
                                    .build(&t),
                            ),
                        )
                        .description("Meaningful detail"),
                    ],
                )],
            )
            .on_pick(|_: &mut (), _, _| {})
            .build(&t)
        },
        (360., 400.),
        false,
    );
    let node = h.a11y("described-item-a").unwrap();
    assert_eq!(node["name"], "Title");
    assert_eq!(node["description"], "Meaningful detail");
    assert!(h.a11y("nested-action").is_none());
}
#[test]
fn v2_43_unbroken_values_and_source_wrap_without_losing_text() {
    let digits = "1234567890".repeat(24);
    let source = "SOURCE".repeat(58);
    let h = Harness::new(
        (digits.clone(), source.clone()),
        |s, cx| {
            let t = theme(cx);
            col().w_full().child(
                StatusPill::new("unbroken", "Long", StatusKind::Neutral)
                    .value(Some(&s.0))
                    .origin(&s.1, "09:41")
                    .build(&t),
            )
        },
        (160., 800.),
        false,
    );
    for id in [
        "unbroken",
        "unbroken-chip",
        "unbroken-value",
        "unbroken-source",
    ] {
        let r = h.find(id).unwrap().rect;
        assert!(r.x >= 0. && r.x + r.w <= 160.5, "{id}: {r:?}");
    }
    let speech = h.a11y("unbroken").unwrap()["value"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(speech.contains(&digits) && speech.contains(&source));
}

#[test]
fn sensor_table_column_layout_sticky() {
    for dark in [false, true] {
        let mut h = Harness::new(
            (
                ColumnLayout {
                    order: vec![
                        "status".into(),
                        "sensor".into(),
                        "source".into(),
                        "value".into(),
                    ],
                    pinned_left: Some("status".into()),
                },
                String::new(),
            ),
            |s, cx| {
                let cols = [
                    Column::new("sensor", "Sensor").width(180.),
                    Column::new("source", "Source").width(180.),
                    Column::new("value", "Value").width(180.),
                    Column::new("status", "Status").width(120.),
                ];
                let rows = [Row::new(
                    "a",
                    vec![
                        "Sensor A".into(),
                        "Origin with a long line of text that wraps on several lines of the table"
                            .into(),
                        "0".into(),
                        "Ready".into(),
                    ],
                )];
                DataTable::new("sensor", &cols, &rows)
                    .banded()
                    .selected(&["a".into()])
                    .column_layout(&s.0, Some(320.))
                    .on_sort(|s: &mut (ColumnLayout, String), id, _, _| s.1 = id)
                    .build(&theme(cx))
            },
            (320., 300.),
            dark,
        );
        let pin = h.find("sensor-head-status").unwrap().rect;
        let other = h.find("sensor-head-sensor").unwrap().rect;
        assert_eq!(h.find("sensor-cell-a-status").unwrap().text, "Ready");
        assert_eq!(h.find("sensor-cell-a-value").unwrap().text, "0");
        assert_eq!(h.a11y("sensor-row-a").unwrap()["name"], "Sensor A");
        h.wheel_at(200., 40., -180., 0.);
        h.frame(0.);
        let after = h.find("sensor-head-status").unwrap().rect;
        assert!(
            (after.x - pin.x).abs() < 1.,
            "sticky pin: {pin:?} vs {after:?}"
        );
        assert!(h.find("sensor-head-sensor").unwrap().rect.x < other.x - 20.);
        assert!((h.find("sensor-cell-a-status").unwrap().rect.x - pin.x).abs() < 1.);
        let cell = h.inspect("sensor-cell-a-status").unwrap();
        let row = h.inspect("sensor-row-a").unwrap();
        let backdrop = h.inspect("sensor-pinned-bg-a-status").unwrap();
        assert!(backdrop.stuck > 100.);
        assert!(
            (cell.rect[3] - row.rect[3]).abs() < 2.,
            "sticky cell height: {} vs {}",
            cell.rect[3],
            row.rect[3]
        );
        assert_eq!(backdrop.fill.a, 1.);
        h.press_at(after.x + 20., after.y + 16.);
        assert_eq!(h.state().1, "status");
        h.key(crate::testing::Key::Tab);
        h.frame(0.);
        if h.find("sensor-head-status").unwrap().focused {
            h.key(crate::testing::Key::Right);
            h.frame(0.);
        }
        let focused = h.find("sensor-head-sensor").unwrap();
        assert!(focused.focused, "{focused:?}");
        assert!(
            focused.rect.x >= after.x + after.w - 1.,
            "focused header behind pin: {focused:?}"
        );
        h.key(crate::testing::Key::Right);
        h.frame(0.);
        let focused = h.find("sensor-head-source").unwrap();
        assert!(focused.focused, "{focused:?}");
        assert!(
            focused.rect.x >= after.x + after.w - 1. && focused.rect.x + focused.rect.w <= 321.,
            "focused header behind pin/out of viewport: {focused:?}"
        );
        h.key(crate::testing::Key::Right);
        h.frame(0.);
        let last = h.find("sensor-head-value").unwrap();
        assert!(
            last.focused
                && last.rect.x >= after.x + after.w - 1.
                && last.rect.x + last.rect.w <= 321.,
            "{last:?}"
        );
        h.key(crate::testing::Key::Enter);
        h.frame(0.);
        assert_eq!(h.state().1, "value");
        h.wheel_at(200., 20., 1000., 0.);
        h.frame(0.);
        assert_eq!(h.find("sensor-head-sensor").unwrap().rect.x, other.x);
    }
}

#[test]
fn sensor_table_layout_controls_and_suspended_pin_are_instance_scoped() {
    #[derive(Default)]
    struct State {
        layout: ColumnLayout,
        p: TablePresentation,
        applied: (ColumnLayout, TablePresentation),
        width: f32,
        selected: String,
    }
    let mut h = Harness::new(
        State {
            width: 320.,
            ..Default::default()
        },
        |s, cx| {
            let cols = [
                Column::new("sensor", "Sensor").mandatory(true).width(180.),
                Column::new("source", "Source").width(180.),
                Column::new("status", "Status").width(120.),
            ];
            let specs = cols.iter().map(Column::spec).collect::<Vec<_>>();
            let rows = [Row::new(
                "a",
                vec!["Sensor A".into(), "Node A".into(), "Ready".into()],
            )];
            let t = theme(cx);
            col()
                .child(DataTable::new("independent", &cols, &rows).build(&t))
                .child(
                    col().w(s.width).child(
                        DataTable::new("editable", &cols, &rows)
                            .column_layout(&s.layout, Some(s.width))
                            .presentation(&s.p)
                            .presentation_controls(true)
                            .on_select(|s: &mut State, id, _| s.selected = id)
                            .on_column_layout_edit({
                                let specs = specs.clone();
                                move |s: &mut State, e, _| {
                                    if let Ok(l) = s.layout.edited(e, &specs, &s.p) {
                                        s.layout = l;
                                    }
                                }
                            })
                            .on_presentation(move |s: &mut State, e, _| match e {
                                PresentationEdit::Apply => {
                                    s.applied = (s.layout.clone(), s.p.clone())
                                }
                                PresentationEdit::Cancel => (s.layout, s.p) = s.applied.clone(),
                                PresentationEdit::Reset => (s.layout, s.p) = Default::default(),
                                e => {
                                    if let Ok(p) = s.p.clone().edited(e, &specs)
                                        && s.layout.validated(&specs, &p).is_ok()
                                    {
                                        s.p = p;
                                    }
                                }
                            })
                            .build(&t),
                    ),
                )
        },
        (900., 1100.),
        false,
    );
    h.reduced_motion(true);
    h.frame(0.);
    h.press("editable-pref-pin-status");
    assert_eq!(h.state().layout.pinned_left.as_deref(), Some("status"));
    for (key, state) in [
        ("editable-pref-pin-status", "checked"),
        ("editable-pref-visible-status", "disabled"),
        ("editable-pref-right-status", "disabled"),
    ] {
        assert!(
            h.a11y(key).unwrap()["states"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v == state),
            "{key}"
        );
    }
    assert_eq!(h.find("independent-head-sensor").unwrap().rect.x, 0.);
    h.update(|_, tx| tx.focus("editable-pref-right-sensor"));
    h.frame(0.);
    h.key(crate::testing::Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().layout.order, ["status", "source", "sensor"]);
    let focused = h
        .all()
        .into_iter()
        .find(|e| e.focused && e.key.starts_with("editable-pref-"))
        .expect("focus lost after move");
    assert!(
        !h.a11y(&focused.key).unwrap()["states"]
            .as_array()
            .is_some_and(|v| v.iter().any(|state| state == "disabled")),
        "focus stranded: {focused:?}"
    );
    h.press("editable-pref-apply");
    h.press("editable-pref-pin-status");
    assert!(h.state().layout.pinned_left.is_none());
    h.press("editable-pref-cancel");
    assert_eq!(h.state().layout.pinned_left.as_deref(), Some("status"));
    let first = h.find("editable-head-status").unwrap().rect;
    h.wheel_at(first.x + 130., first.y + 16., -150., 0.);
    h.frame(0.);
    assert_eq!(h.find("editable-head-status").unwrap().rect.x, first.x);
    let cell = h.find("editable-cell-a-status").unwrap().rect;
    h.press_at(cell.x + 20., cell.y + 20.);
    assert_eq!(h.state().selected, "a");
    h.update(|s, _| s.width = 150.);
    h.frame(0.);
    assert!(h.find("editable-pin-status").is_some());
    let first = h.find("editable-head-status").unwrap().rect;
    h.wheel_at(100., first.y + 16., -100., 0.);
    h.frame(0.);
    assert!(h.find("editable-head-status").unwrap().rect.x < first.x);
    h.update(|s, _| s.width = 320.);
    h.frame(0.);
    assert!(h.find("editable-pin-status").is_none());
    assert_eq!(h.state().layout.pinned_left.as_deref(), Some("status"));
    assert_eq!(h.find("editable-head-status").unwrap().rect.x, 0.);
    h.press("editable-pref-reset");
    assert!(h.state().layout.pinned_left.is_none() && h.state().layout.order.is_empty());
}

#[test]
fn sensor_table_single_wide_pin_suspends_to_preserve_its_own_content() {
    let mut h = Harness::new(
        (),
        |_, cx| {
            let columns = [Column::new("sensor", "Sensor").width(640.)];
            let layout = ColumnLayout {
                order: vec!["sensor".into()],
                pinned_left: Some("sensor".into()),
            };
            DataTable::new(
                "wide",
                &columns,
                &[Row::new("a", vec!["Long sensor field".into()])],
            )
            .column_layout(&layout, Some(320.))
            .build(&theme(cx))
        },
        (320., 300.),
        false,
    );
    assert!(h.find("wide-pin-status").is_some());
    let rect = h.find("wide-head-sensor").unwrap().rect;
    h.wheel_at(200., rect.y + 16., -260., 0.);
    h.frame(0.);
    assert!(h.find("wide-head-sensor").unwrap().rect.x < rect.x - 100.);
}

#[test]
fn graph_view_has_accent_nodes_and_contoured_pick_list() {
    for dark in [false, true] {
        let mut h = Harness::new(
            None::<String>,
            |s, cx| {
                GraphView::new(
                    "graph",
                    &[
                        GraphNode::new("a", "Node A", 60., 60.),
                        GraphNode::new("b", "Node B", 180., 100.),
                    ],
                    &[GraphEdge::new("a", "b")],
                )
                .selected(s.as_deref())
                .on_pick(|s: &mut Option<String>, id, _| *s = Some(id))
                .build(&theme(cx))
            },
            (360., 600.),
            dark,
        );
        let t = Theme::new(dark, Accent::Blue);
        let node = h.inspect("graph-node-a").unwrap();
        assert_eq!(
            node.border_color,
            Some(crate::theme::colour(t.tone().accent_text))
        );
        assert_eq!(node.radius, sync_labs_ui_tokens::RADIUS.field);
        let row = h.inspect("graph-list-a").unwrap();
        assert_eq!(row.border_color, Some(crate::theme::colour(t.tone().sep)));
        assert_eq!(row.fill, crate::theme::colour(t.tone().card));
        assert_eq!(row.rect[1], h.inspect("graph-list-b").unwrap().rect[1]);
        h.press("graph-list-b");
        assert_eq!(h.state().as_deref(), Some("b"));
        assert_eq!(h.a11y("graph-list-b").unwrap()["value"], "Selecionado");
    }
}

#[test]
fn board_headers_count_cards_after_identity_filtering() {
    let h = Harness::new(
        (),
        |_, cx| {
            Board::<()>::new(
                "board",
                vec![
                    BoardColumn::new(
                        "a",
                        "Pending",
                        vec![
                            BoardCard::new("one", "One", text("One")),
                            BoardCard::new("one", "Duplicate", text("Ignored")),
                            BoardCard::new("two", "Two", text("Two")),
                        ],
                    ),
                    BoardColumn::new(
                        "b",
                        "Ready",
                        vec![BoardCard::new("one", "Duplicate", text("Ignored"))],
                    ),
                ],
            )
            .build(&theme(cx))
        },
        (640., 500.),
        false,
    );
    assert_eq!(
        h.find("board-column-a-heading").unwrap().text,
        "Pending · 2"
    );
    assert_eq!(h.find("board-column-b-heading").unwrap().text, "Ready · 0");
}

#[test]
fn stat_kpi_trend_uses_host_direction_and_keeps_freshness_origin() {
    for dark in [false, true] {
        let h = Harness::new(
            (),
            |_, cx| {
                let t = theme(cx);
                col().children(
                    [
                        TrendDirection::Up,
                        TrendDirection::Down,
                        TrendDirection::Flat,
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(i, direction)| {
                        Stat::new(format!("stat-{i}"), "Itens", "0")
                            .trend(Some(Trend::new(direction, "Mudança")))
                            .freshness(Freshness::Current)
                            .origin("Demo", "09:41")
                            .build(&t)
                    }),
                )
            },
            (360., 800.),
            dark,
        );
        let t = Theme::new(dark, Accent::Blue);
        for (i, color) in [t.tone().green_text, t.tone().red_text, t.tone().text2]
            .into_iter()
            .enumerate()
        {
            assert_eq!(
                h.inspect(&format!("stat-{i}-trend")).unwrap().text_color,
                Some(crate::theme::colour(color))
            );
            let status = h.a11y(&format!("stat-{i}-freshness")).unwrap();
            assert_eq!(status["role"], "status");
            assert!(
                status["value"]
                    .as_str()
                    .unwrap()
                    .contains("Atual · Origem: Demo · 09:41")
            );
        }
    }
}

#[test]
fn data_table_distinct_hyphenated_cell_addresses_have_unique_keys() {
    let mut h = Harness::new(
        String::new(),
        |_, cx| {
            DataTable::new(
                "table",
                &[Column::new("b-c", "BC"), Column::new("c", "C")],
                &[
                    Row::new("a", vec!["First".into(), "Second".into()]),
                    Row::new("a-b", vec!["Third".into(), "Fourth".into()]),
                ],
            )
            .on_select(|s: &mut String, id, _| *s = id)
            .build(&theme(cx))
        },
        (760., 500.),
        false,
    );
    let cells: Vec<_> = h.all().into_iter().filter(|e| e.role == "cell").collect();
    assert_eq!(cells.len(), 4);
    for cell in &cells {
        let occurrences = cells.iter().filter(|e| e.key == cell.key).count();
        assert_eq!(
            occurrences, 1,
            "ambiguous author key {} at {}",
            cell.key, cell.path
        );
    }
    h.press("table-row-a-b");
    assert_eq!(h.state(), "a-b");
}

#[test]
fn data_table_hyphenated_addresses_keep_callbacks_in_both_windowing_paths() {
    for (virtual_cells, editable) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut h = Harness::new(
            (
                Vec::<String>::new(),
                Vec::<CellAddress>::new(),
                virtual_cells,
                editable,
            ),
            |s, cx| {
                let columns = [Column::new("b-c", "BC"), Column::new("c", "C")];
                let rows = [
                    Row::new("a", vec!["First".into(), "Second".into()]),
                    Row::new("a-b", vec!["Third".into(), "Fourth".into()]),
                ];
                let mut table = DataTable::new("table", &columns, &rows).on_select(
                    |s: &mut (Vec<String>, Vec<CellAddress>, bool, bool), id, _| s.0.push(id),
                );
                if s.2 {
                    table =
                        table.virtual_cells::<(Vec<String>, Vec<CellAddress>, bool, bool)>(160.);
                }
                if s.3 {
                    table = table.editable_columns(&["b-c", "c"]).on_edit_cell(
                        |s: &mut (Vec<String>, Vec<CellAddress>, bool, bool), address, _| {
                            s.1.push(address);
                            false
                        },
                    );
                }
                table.build(&theme(cx))
            },
            (360., 500.),
            false,
        );
        assert_eq!(
            h.find("table-column-window-status").is_some(),
            virtual_cells && editable
        );
        let cells = h
            .all()
            .into_iter()
            .filter(|e| e.role == "cell")
            .collect::<Vec<_>>();
        assert_eq!(cells.len(), 4);
        let keys = cells
            .iter()
            .map(|e| e.key.as_str())
            .collect::<std::collections::HashSet<_>>();
        assert_eq!(keys.len(), 4);
        assert!(keys.contains("table-cell@1:ab-c"));
        assert!(keys.contains("table-cell-a-b-c"));
        if editable {
            let a = CellAddress::new("a", "b-c");
            let b = CellAddress::new("a-b", "c");
            h.press(&a.edit_control_key("table"));
            h.frame(0.);
            h.press(&b.edit_control_key("table"));
            h.frame(0.);
            assert_eq!(h.state().1, [a, b]);
            assert!(h.state().0.is_empty());
        } else {
            h.press("table-cell@1:ab-c");
            h.frame(0.);
            h.press("table-cell-a-b-c");
            h.frame(0.);
            assert_eq!(h.state().0, ["a", "a-b"]);
        }
    }
}

#[test]
fn data_table_address_encoding_uses_full_schema_and_preserves_unambiguous_hyphens() {
    let mut h = Harness::new(
        false,
        |hidden, cx| {
            let columns = [
                Column::new("b-c", "BC"),
                Column::new("c", "C"),
                Column::new("value-0", "Legacy value"),
            ];
            let specs: Vec<_> = columns.iter().map(Column::spec).collect();
            let mut presentation = TablePresentation::default();
            if *hidden {
                presentation = presentation
                    .edited(PresentationEdit::Visibility("c".into(), false), &specs)
                    .unwrap();
            }
            DataTable::new(
                "keys",
                &columns,
                &[
                    Row::new("\u{e9}", vec!["One".into(), "Two".into(), "Legacy".into()]),
                    Row::new(
                        "\u{e9}-b",
                        vec!["Three".into(), "Four".into(), "Legacy 2".into()],
                    ),
                ],
            )
            .virtual_cells::<bool>(100.)
            .presentation(&presentation)
            .build(&theme(cx))
        },
        (760., 360.),
        false,
    );
    let encoded = "keys-cell@2:\u{e9}b-c";
    let legacy = "keys-cell-\u{e9}-value-0";
    assert_eq!(h.find(encoded).unwrap().text, "One");
    assert_eq!(h.find("keys-cell-\u{e9}-b-c").unwrap().text, "Four");
    assert_eq!(h.find(legacy).unwrap().text, "Legacy");
    h.update(|s, _| *s = true);
    h.frame(0.);
    assert_eq!(h.find(encoded).unwrap().text, "One");
    assert_eq!(h.find(legacy).unwrap().text, "Legacy");
    assert!(h.find("keys-cell-\u{e9}-b-c").is_none());

    let h = Harness::new(
        (),
        |_, cx| {
            DataTable::new(
                "invalid",
                &[Column::new("same", "A"), Column::new("same", "B")],
                &[],
            )
            .virtual_cells::<()>(100.)
            .build(&theme(cx))
        },
        (360., 220.),
        false,
    );
    assert_eq!(h.a11y("invalid-state").unwrap()["role"], "alert");
    assert!(h.find("invalid-table").is_none());
}
