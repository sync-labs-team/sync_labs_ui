use crate::testing::{Harness, Key};
use crate::{
    Accent, Accordion, Button, Ctx, Markdown, MessageBubble, Node, Theme, VirtualList,
    VirtualListItem, col, text,
};
use std::{cell::Cell, ops::Range};

struct State {
    rows: Vec<VirtualListItem>,
    visible: Vec<String>,
    visible_range: Range<usize>,
    unread: usize,
    jumps: usize,
    actions: Vec<String>,
    factories: Cell<usize>,
    range_callbacks: usize,
    follow: bool,
}

fn item(i: usize) -> VirtualListItem {
    VirtualListItem::new(format!("m{i:05}"), format!("Mensagem {i:05}"))
}

fn fixture() -> State {
    State {
        rows: (1000..3000).map(item).collect(),
        visible: vec![],
        visible_range: 0..0,
        unread: 0,
        jumps: 0,
        actions: vec![],
        factories: Cell::new(0),
        range_callbacks: 0,
        follow: true,
    }
}

fn row_key(id: &str) -> String {
    format!("messages-item-{}-{id}", id.len())
}

fn view(s: &State, cx: &Ctx) -> Node {
    let t = Theme::new(cx.system_dark, Accent::Blue);
    let list = VirtualList::new(
        "messages",
        "Historico",
        &s.rows,
        300.,
        110.,
        move |s: &State, row: &VirtualListItem| {
            s.factories.set(s.factories.get() + 1);
            let n: usize = row.id[1..].parse().unwrap();
            let body = format!(
                "**Mensagem {n}**. {}",
                "Texto de amostra com quebra de linha.\n\n".repeat(n % 4 + 1)
            );
            let id = row.id.clone();
            let action = Button::row(format!("message-action-{id}"), format!("Conferir {id}"))
                .on_press(move |s: &mut State, _| s.actions.push(id.clone()))
                .build(&t);
            MessageBubble::new(
                format!("bubble-{}", row.id),
                "Ana",
                Markdown::new(format!("body-{}", row.id), &body).build(&t),
            )
            .time("09:42")
            .action(action)
            .build(&t)
        },
    )
    .auto_height()
    .follow_end(s.follow)
    .on_visible_rows(|s: &mut State, range, ids| {
        s.range_callbacks += 1;
        let changed = s.visible_range != range || s.visible.as_slice() != ids;
        s.visible_range = range;
        s.visible = ids.to_vec();
        changed // derived caption must agree in the same commit
    })
    .build(&t);
    col()
        .w_full()
        .h_full()
        .child(
            text(format!(
                "Visiveis: {}..{}",
                s.visible_range.start, s.visible_range.end
            ))
            .key("range"),
        )
        .child(list)
        .child(text(format!("Nao lidas: {}", s.unread)).key("unread"))
        .child(
            Button::row("jump", "Ir para fim")
                .on_press(|s: &mut State, tx| {
                    s.jumps += 1;
                    s.unread = 0; // business decision in this synthetic host only
                    tx.scroll_to_bottom_instant("messages");
                })
                .build(&t),
        )
}

fn settle<S>(h: &mut Harness<S>) {
    for _ in 0..40 {
        h.frame(1. / 60.);
    }
}

fn first_visible(h: &Harness<State>) -> (String, f32) {
    let id = h
        .state()
        .visible
        .first()
        .expect("nonempty visible range")
        .clone();
    let row = h
        .inspect(&row_key(&id))
        .expect("visible row actually mounted");
    assert!(row.visible[3] > 0.);
    (id, row.rect[1])
}

fn assert_anchor(h: &Harness<State>, before: &(String, f32)) {
    let after = first_visible(h);
    assert_eq!(after.0, before.0, "reader's stable row changed");
    assert!(
        (after.1 - before.1).abs() <= 0.5,
        "first-frame anchor moved: {before:?} -> {after:?}"
    );
}

fn assert_at_end(h: &Harness<State>, expected: &str) {
    assert_eq!(h.state().visible.last().map(String::as_str), Some(expected));
    let row = h.find(&row_key(expected)).unwrap().rect;
    let viewport = h.find("messages").unwrap().rect;
    assert!(
        (row.y + row.h - viewport.y - viewport.h).abs() <= 0.5,
        "end visibility alone does not prove bottom alignment: {row:?} {viewport:?}"
    );
}

fn assert_visible_geometry(h: &Harness<State>) {
    let viewport = h.find("messages").unwrap().rect;
    let mut rows = h
        .all()
        .into_iter()
        .filter(|e| e.key.starts_with("messages-item-"))
        .filter(|e| h.inspect(&e.key).is_some())
        .filter(|e| {
            e.rect.y + e.rect.h > viewport.y + 0.01 && e.rect.y < viewport.y + viewport.h - 0.01
        })
        .collect::<Vec<_>>();
    rows.sort_by(|a, b| a.rect.y.total_cmp(&b.rect.y));
    let ids = rows
        .iter()
        .map(|e| e.key.rsplit('-').next().unwrap().to_owned())
        .collect::<Vec<_>>();
    assert_eq!(
        ids,
        h.state().visible,
        "reported range must match independent mounted intersections"
    );
    let mut covered = viewport.y;
    for e in rows {
        let id = e.key.rsplit('-').next().unwrap();
        assert!(e.rect.y <= covered + 0.5, "gap above {id}");
        covered = covered.max(e.rect.y + e.rect.h);
        let bubble = h.find(&format!("bubble-{id}")).unwrap().rect;
        let action = h.find(&format!("message-action-{id}")).unwrap().rect;
        assert!(bubble.y >= e.rect.y - 0.5 && bubble.y + bubble.h <= e.rect.y + e.rect.h + 0.5);
        assert!(
            action.y + action.h <= bubble.y + bubble.h + 0.5,
            "row payload clipped"
        );
    }
    assert!(
        covered >= viewport.y + viewport.h - 0.5,
        "viewport has a bottom gap"
    );
}
fn assert_range_caption(h: &Harness<State>) {
    assert_visible_geometry(h);
    let expected = format!(
        "Visiveis: {}..{}",
        h.state().visible_range.start,
        h.state().visible_range.end
    );
    assert_eq!(h.find("range").unwrap().text, expected);
    assert_eq!(
        h.state().visible,
        h.state().rows[h.state().visible_range.clone()]
            .iter()
            .map(|r| r.id.clone())
            .collect::<Vec<_>>()
    );
}

#[test]
fn message_scroller_append_prepend_anchor_and_explicit_unread() {
    let mut h = Harness::new(fixture(), view, (360., 800.), false);
    assert_at_end(&h, "m02999");
    assert_range_caption(&h);
    let heights = h
        .all()
        .into_iter()
        .filter(|e| e.key.starts_with("messages-item-") && h.inspect(&e.key).is_some())
        .map(|e| e.rect.h)
        .collect::<Vec<_>>();
    assert!(
        heights
            .iter()
            .any(|a| heights.iter().any(|b| (a - b).abs() > 1.0)),
        "actual mounted row heights must vary"
    );
    assert!(
        h.state().factories.get() < 100,
        "lazy factory must not mount all history"
    );
    h.update(|s, _| s.rows.push(item(3000)));
    h.frame(0.); // first frame, not a multi-frame settle or a layout callback correction
    assert_at_end(&h, "m03000");
    assert_range_caption(&h);
    assert_eq!(h.state().unread, 0);

    h.wheel("messages", 600.);
    settle(&mut h);
    let anchor = first_visible(&h);
    assert_ne!(h.state().visible.last().map(String::as_str), Some("m03000"));
    h.update(|s, _| {
        s.rows.push(item(3001));
        s.unread += 1;
    });
    h.frame(0.);
    assert_anchor(&h, &anchor);
    assert_eq!(h.state().unread, 1);
    assert_range_caption(&h);

    h.update(|s, _| {
        s.rows.splice(0..0, (940..1000).map(item));
    });
    h.frame(0.);
    assert_anchor(&h, &anchor);
    assert_range_caption(&h);
    for _ in 0..10 {
        h.frame(1. / 60.);
    }
    assert_anchor(&h, &anchor);
    assert_range_caption(&h);
    assert_eq!(h.state().unread, 1);

    h.press("jump");
    h.frame(0.);
    assert_eq!(h.state().jumps, 1);
    assert_eq!(h.state().unread, 0);
    assert_at_end(&h, "m03001");
    assert_range_caption(&h);
    settle(&mut h);
    let counts = (h.state().range_callbacks, h.state().factories.get());
    settle(&mut h);
    assert_eq!(
        counts,
        (h.state().range_callbacks, h.state().factories.get()),
        "idle callback/view loop"
    );
    h.wheel("messages", 600.);
    settle(&mut h);
    h.update(|s, tx| {
        s.unread = 2;
        tx.focus_when_shown("jump");
    });
    h.frame(0.);
    assert!(h.find("jump").unwrap().focused);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().jumps, 2);
    assert_eq!(h.state().unread, 0);
    assert_at_end(&h, "m03001");
    assert_range_caption(&h);
    assert!(h.state().actions.is_empty());
}

#[test]
fn message_scroller_visible_action_focus_survives_prepend_no_auto_action() {
    let mut h = Harness::new(fixture(), view, (1280., 800.), true);
    h.wheel("messages", 700.);
    settle(&mut h);
    let chosen = h
        .state()
        .visible
        .iter()
        .find(|id| {
            h.inspect(&format!("message-action-{id}"))
                .is_some_and(|e| e.visible[3] >= e.rect[3] - 0.5)
        })
        .expect("fully visible actionable message")
        .clone();
    let key = format!("message-action-{chosen}");
    h.press(&key);
    h.frame(0.);
    assert!(h.find(&key).unwrap().focused);
    assert_eq!(h.state().actions, std::slice::from_ref(&chosen));
    let anchor = first_visible(&h);
    h.update(|s, _| s.rows.push(item(3000)));
    h.frame(0.);
    assert_anchor(&h, &anchor);
    assert_range_caption(&h);
    let heights = h
        .all()
        .into_iter()
        .filter(|e| e.key.starts_with("messages-item-") && h.inspect(&e.key).is_some())
        .map(|e| e.rect.h)
        .collect::<Vec<_>>();
    assert!(
        heights
            .iter()
            .any(|a| heights.iter().any(|b| (a - b).abs() > 1.0)),
        "actual mounted row heights must vary"
    );
    assert!(h.find(&key).unwrap().focused);
    assert_eq!(h.state().actions, std::slice::from_ref(&chosen));
    h.update(|s, _| {
        s.rows.splice(0..0, (940..1000).map(item));
    });
    h.frame(0.);
    assert_anchor(&h, &anchor);
    assert_range_caption(&h);
    assert!(h.find(&key).unwrap().focused);
    assert_eq!(h.state().actions, std::slice::from_ref(&chosen));
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().actions, [chosen.clone(), chosen]);
    assert_eq!(h.state().jumps, 0);
}

/// Rows with an expander inside an `auto_height` list: what keeps its own motion. The turn of
/// the disclosure arrow (Accordion's own `›`, with its spring) is what a reader sees move.
struct Expander {
    open: bool,
    follow: bool,
    escape: bool,
}

fn expander_view(s: &Expander, cx: &Ctx) -> Node {
    use crate::theme::spring;
    use sync_labs_ui_tokens as tok;
    let t = Theme::new(cx.system_dark, Accent::Blue);
    let rows = [
        VirtualListItem::new("a", "Linha A"),
        VirtualListItem::new("b", "Linha B"),
    ];
    VirtualList::new(
        "exp",
        "Lista",
        &rows,
        400.,
        60.,
        move |s: &Expander, row| {
            let arrow = rune::text("›")
                .key(format!("arrow-{}", row.id))
                .rotate(if s.open {
                    std::f32::consts::FRAC_PI_2
                } else {
                    0.
                })
                .motion(spring(tok::SPRING.slide));
            let content = col()
                .w_full()
                .child(
                    Accordion::new(
                        format!("acc-{}", row.id),
                        row.label.clone(),
                        text("Detalhe").key(format!("detail-{}", row.id)),
                    )
                    .open(s.open)
                    .on_toggle(|s: &mut Expander, open, _| s.open = open)
                    .build(&t),
                )
                .child(Node::from_el(arrow));
            if s.escape {
                Node::from_el(content.el.animated_changes())
            } else {
                content
            }
        },
    )
    .auto_height()
    .follow_end(s.follow)
    .build(&t)
}

/// Turn of the arrow 50 ms after the press that opens the expander (a quarter turn when landed).
fn arrow_turn_after_open(follow: bool, escape: bool) -> f32 {
    let s = Expander {
        open: false,
        follow,
        escape,
    };
    let mut h = Harness::new(s, expander_view, (360., 500.), false);
    settle(&mut h);
    h.press("acc-a-heading");
    h.frame(0.05);
    assert!(h.state().open);
    assert!(h.find("acc-a-body").is_some());
    h.rotation("arrow-a")
}

#[test]
fn auto_height_rows_keep_child_motion_unless_the_list_follows_the_end() {
    let landed = std::f32::consts::FRAC_PI_2;
    let mid = |turn: f32| turn > 0.05 && turn < landed - 0.05;
    // A variable-height list that does not follow the end is not a chat: its rows animate.
    let free = arrow_turn_after_open(false, false);
    assert!(mid(free), "child transform must spring: {free}");
    // A followed (chat) list lands its changes at once, so a new message never grows from 0.
    let chat = arrow_turn_after_open(true, false);
    assert!((chat - landed).abs() < 1e-3, "chat lands at once: {chat}");
    // The documented escape: a child that wants its own motion opts back in.
    let escaped = arrow_turn_after_open(true, true);
    assert!(mid(escaped), "animated_changes() escapes: {escaped}");
}

#[test]
fn auto_height_list_that_does_not_follow_keeps_the_reader_row_on_prepend() {
    let mut s = fixture();
    s.follow = false;
    let mut h = Harness::new(s, view, (360., 800.), false);
    h.wheel("messages", -1500.);
    settle(&mut h);
    let anchor = first_visible(&h);
    h.update(|s, _| s.rows.splice(0..0, (940..1000).map(item)).for_each(drop));
    h.frame(0.);
    assert_anchor(&h, &anchor);
    for _ in 0..20 {
        h.frame(1. / 60.);
        assert_anchor(&h, &anchor);
    }
    assert_range_caption(&h);
}

#[test]
fn message_rows_are_spaced_without_rules() {
    let mut h = Harness::new(fixture(), view, (360., 800.), false);
    settle(&mut h);
    let list = h.inspect("messages").unwrap();
    for id in &h.state().visible[..2] {
        let row = h.inspect(&row_key(id)).unwrap();
        // A conversation is not a table: no hairline under each message, air around it.
        assert_eq!(row.border_color, None, "{id}");
        assert!(
            row.inset[1] >= 4. && row.inset[3] >= 4.,
            "{id}: {:?}",
            row.inset
        );
        let bubble = h.find(&format!("bubble-{id}")).unwrap().rect;
        assert!(bubble.x >= list.rect[0] + 14. - 0.5, "{id}: {bubble:?}");
    }
}
