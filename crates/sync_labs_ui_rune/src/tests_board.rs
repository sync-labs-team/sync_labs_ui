//! L14: ProgressBar (R6 progress-bar 4), ContextMenu (context-menu 3) and DropZone (drop-zone 4).
use super::*;
use crate::testing::Harness;
use crate::theme::colour;
use crate::{Role, icons};
use sync_labs_ui_tokens as tok;

fn eq(a: f32, b: f32) {
    assert!((a - b).abs() <= 0.5, "{a} != {b}")
}
fn theme(cx: &Ctx) -> Theme {
    Theme::new(cx.system_dark, Accent::Blue)
}

// ---- ProgressBar ----

struct Bars {
    done: usize,
    total: usize,
}
fn bars_view(s: &Bars, cx: &Ctx) -> Node {
    let t = theme(cx);
    let spoken = format!("{} de {} itens", s.done, s.total);
    let card = ProgressBar::new(
        "pb-card",
        s.done,
        s.total,
        BarSize::Card,
        "Checklist no cartão",
    )
    .spoken(&spoken)
    .reduced_motion(cx.reduced_motion);
    let panel = ProgressBar::new(
        "pb-panel",
        s.done,
        s.total,
        BarSize::Panel,
        "Checklist no painel",
    )
    .spoken(&spoken)
    .reduced_motion(cx.reduced_motion);
    row().child(
        col()
            .w(240.)
            .gap(8.)
            .child(card.build(&t))
            .child(panel.count(&t))
            .child(panel.build(&t)),
    )
}
fn bars(done: usize) -> Harness<Bars> {
    Harness::new(Bars { done, total: 3 }, bars_view, (400., 300.), false)
}

#[test]
fn progress_bar_heights_and_range_value() {
    let h = bars(2);
    eq(h.find("pb-card").unwrap().rect.h, 4.);
    eq(h.find("pb-panel").unwrap().rect.h, 6.);
    eq(h.find("pb-panel").unwrap().rect.w, 240.);
    let a = h.a11y("pb-card").unwrap();
    assert_eq!(a["role"], "progress-indicator", "{a}");
    assert_eq!(a["range"][0], 2.0, "reader hears the done count: {a}");
    assert_eq!(a["range"][2], 3.0, "out of the total: {a}");
    assert_eq!(a["value"], "2 de 3 itens", "{a}");
    assert_eq!(h.find("pb-card").unwrap().label, "Checklist no cartão");
    assert_eq!(h.find("pb-card-text").unwrap().text, "2/3");
    assert_eq!(h.find("pb-panel-count-text").unwrap().text, "2/3");
    // The fill is the share done of the track, in the accent, the track in `tile`.
    let track = h.find("pb-card").unwrap().rect;
    let fill = h.inspect("pb-card-fill").unwrap();
    eq(fill.rect[2], track.w * 2. / 3.);
    let q = Theme::new(false, Accent::Blue).tone();
    assert_eq!(fill.fill, colour(q.accent));
    assert_eq!(h.inspect("pb-card").unwrap().fill, colour(q.tile));
    // Label at the right of the card bar, 8 apart; caption, tabular, text2.
    let label = h.inspect("pb-card-text").unwrap();
    eq(label.rect[0], track.x + track.w + tok::SPACE.s);
    let st = label.text_style.as_ref().unwrap();
    assert_eq!(
        (st.size, st.weight),
        (tok::TYPE.caption.size, f32::from(tok::TYPE.caption.weight))
    );
    assert_eq!(label.text_color, Some(colour(q.text2)));
    let panel = h.inspect("pb-panel-count-text").unwrap();
    assert_eq!(
        panel.text_style.as_ref().unwrap().weight,
        f32::from(tok::TYPE.caption_strong.weight)
    );
}

#[test]
fn progress_bar_mid_spring_between_and_reduced_final() {
    let mut h = bars(1);
    let w = h.find("pb-card").unwrap().rect.w;
    h.update(|s, _| s.done = 2);
    h.frame(0.);
    h.frame(f64::from(tok::SPRING.fill.duration) / 4.);
    let mid = h.find("pb-card-fill").unwrap().rect.w;
    assert!(
        mid > w / 3. + 1. && mid < w * 2. / 3. - 1.,
        "between: {mid}"
    );
    h.frame(1.);
    eq(h.find("pb-card-fill").unwrap().rect.w, w * 2. / 3.);
    // Back down too.
    h.update(|s, _| s.done = 0);
    h.frame(0.);
    h.frame(f64::from(tok::SPRING.fill.duration) / 4.);
    let down = h.find("pb-card-fill").unwrap().rect.w;
    assert!(
        down > 1. && down < w * 2. / 3. - 1.,
        "between going down: {down}"
    );

    let mut h = bars(1);
    h.reduced_motion(true);
    h.update(|s, _| s.done = 3);
    h.frame(0.);
    // The count grows a check at 3/3, so the track is a little shorter.
    let full = h.find("pb-card").unwrap().rect.w;
    eq(h.find("pb-card-fill").unwrap().rect.w, full);
    let q = Theme::new(false, Accent::Blue).tone();
    assert_eq!(
        h.inspect("pb-card-fill").unwrap().fill,
        colour(q.live),
        "colour lands too"
    );
}

#[test]
fn progress_bar_full_turns_live_with_green_check() {
    let h = bars(3);
    let q = Theme::new(false, Accent::Blue).tone();
    assert_eq!(h.inspect("pb-card-fill").unwrap().fill, colour(q.live));
    assert_eq!(
        h.inspect("pb-card-text").unwrap().text_color,
        Some(colour(q.green_text))
    );
    let check = h.inspect("pb-card-check").unwrap();
    eq(check.rect[2], 14.);
    assert_eq!(check.text_color, Some(colour(q.green_text)));
    assert!(
        h.find("pb-panel-count-check").is_some(),
        "the panel count too"
    );
    let h = bars(2);
    assert!(h.find("pb-card-check").is_none(), "no check before 3/3");
    let h = Harness::new(Bars { done: 0, total: 0 }, bars_view, (400., 300.), false);
    assert_ne!(
        h.inspect("pb-card-fill").unwrap().fill,
        colour(q.live),
        "nothing to do is not done"
    );
}

// ---- ContextMenu ----

const STATUS: [&str; 5] = [
    "Backlog",
    "A fazer",
    "Em andamento",
    "Em revisão",
    "Concluídas",
];

struct Board {
    cols: [Vec<&'static str>; 5],
    urgent: Vec<&'static str>,
    mine: Vec<&'static str>,
    opened: Vec<&'static str>,
    menu: Option<(&'static str, [f32; 2])>,
    by_keys: bool,
    person: bool,
}
impl Default for Board {
    fn default() -> Self {
        Board {
            cols: [
                vec!["BET-3"],
                vec!["ALF-12"],
                vec!["ALF-15"],
                vec!["ALF-16"],
                vec!["ALF-9"],
            ],
            urgent: Vec::new(),
            mine: Vec::new(),
            opened: Vec::new(),
            menu: None,
            by_keys: false,
            person: true,
        }
    }
}
impl Board {
    fn status(&self, id: &str) -> Option<usize> {
        self.cols.iter().position(|c| c.contains(&id))
    }
    fn take(&mut self, id: &str) {
        for c in &mut self.cols {
            c.retain(|x| *x != id);
        }
    }
}
fn board_view(s: &Board, cx: &Ctx) -> Node {
    let t = theme(cx);
    let q = t.tone();
    let colours = [q.gray, q.accent, q.orange, q.purple, q.live];
    let base = row()
        .gap(12.)
        .pad(16.)
        .children(s.cols.iter().enumerate().map(|(i, c)| {
            col()
                .key(format!("col-{i}"))
                .w(150.)
                .gap(10.)
                .children(c.iter().map(|&id| {
                    row()
                        .key(format!("card-{id}"))
                        .role(Role::Button)
                        .label(id)
                        .focusable(true)
                        .h(60.)
                        .w_full()
                        .fill(q.card)
                        .on_secondary_press(move |s: &mut Board, p, tx| {
                            s.menu = Some((id, p));
                            s.by_keys = tx.by_keys();
                        })
                        .child(text(id))
                }))
        }));
    let mut layer = Vec::new();
    if let Some((id, at)) = s.menu {
        let cur = s.status(id).unwrap_or(0);
        let mut status = MenuStatus::new(format!("Status de {id}"), "Status", cur).on_pick(
            move |s: &mut Board, i, _| {
                s.take(id);
                s.cols[i].push(id);
            },
        );
        for (name, c) in STATUS.iter().zip(colours) {
            status = status.option(*name, c);
        }
        let assign = if s.person {
            MenuItem::new("assign", "Atribuir a mim").on_pick(move |s: &mut Board, _| {
                s.mine.push(id);
                s.menu = None;
            })
        } else {
            // The app wires the pick even when the row is off: the menu must not run it.
            MenuItem::new("assign", "Atribuir a mim")
                .disabled("Sem pessoa definida no app")
                .on_pick(move |s: &mut Board, _| {
                    s.mine.push(id);
                    s.menu = None;
                })
        };
        ContextMenu::new("ctx", format!("Ações de {id}"), at)
            .from(format!("card-{id}"))
            .title(format!("{id} · Revisar material de lançamento"))
            .status(status)
            .separator()
            .item(
                MenuItem::new("open", "Abrir")
                    .icon(&icons::TAREFAS)
                    .on_pick(move |s: &mut Board, _| {
                        s.opened.push(id);
                        s.menu = None;
                    }),
            )
            .item(assign.icon(&icons::AGENTES))
            .item(
                MenuItem::new("urgent", "Urgente")
                    .dot(q.red)
                    .checked(s.urgent.contains(&id))
                    .on_pick(move |s: &mut Board, _| {
                        if s.urgent.contains(&id) {
                            s.urgent.retain(|x| *x != id);
                        } else {
                            s.urgent.push(id);
                        }
                        s.menu = None;
                    }),
            )
            .separator()
            .item(
                MenuItem::new("cancel", "Cancelar tarefa")
                    .icon_turned(&icons::MAIS)
                    .danger()
                    .leaves()
                    .on_pick(move |s: &mut Board, _| {
                        s.take(id);
                        s.menu = None;
                    }),
            )
            .opened_by_keys(s.by_keys)
            .reduced_transparency(cx.reduced_transparency)
            .on_close(|s: &mut Board, _| s.menu = None)
            .build(&t, &mut layer);
    }
    root(base, layer)
}
fn board() -> Harness<Board> {
    Harness::new(Board::default(), board_view, (900., 700.), false)
}
fn focused<S>(h: &Harness<S>) -> Option<String> {
    h.all().into_iter().find(|f| f.focused).map(|f| f.key)
}
/// Focus `card` from the keyboard and press `k` (Menu or Shift+F10).
fn open_by_key(h: &mut Harness<Board>, id: &str, k: crate::testing::Key) {
    let card = format!("card-{id}");
    h.update(|_, tx| tx.focus(&card));
    h.frame(0.);
    h.key(k);
    h.frame(0.);
    h.frame(1.);
}

#[test]
fn context_menu_opens_at_point_and_by_menu_key() {
    use crate::testing::Key;
    let mut h = board();
    let card = h.find("card-ALF-15").unwrap().rect;
    h.secondary_press("card-ALF-15");
    h.frame(1.);
    let m = h.find("ctx").expect("right click opens the menu");
    assert_eq!(m.role, "menu");
    assert_eq!(m.label, "Ações de ALF-15");
    eq(m.rect.x, card.x + card.w / 2.);
    eq(m.rect.y, card.y + card.h / 2.);
    eq(m.rect.w, tok::SIZE.menu);
    assert_eq!(
        focused(&h).as_deref(),
        Some("ctx"),
        "a pointer open holds focus on the menu, no row lit"
    );
    h.key(Key::Escape);
    h.frame(0.);
    assert!(h.find("ctx").is_none(), "Escape closes");
    for k in [Key::ContextMenu, Key::ShiftF10] {
        open_by_key(&mut h, "ALF-15", k);
        let m = h
            .find("ctx")
            .unwrap_or_else(|| panic!("{k:?} opens the menu"));
        // Rune puts the keyboard anchor at the card's bottom-left corner.
        eq(m.rect.x, card.x);
        eq(m.rect.y, card.y + card.h);
        assert_eq!(
            focused(&h).as_deref(),
            Some("ctx-status-option-2"),
            "{k:?}: the first stop, the checked status, is focused"
        );
        h.key(Key::Escape);
        h.frame(0.);
    }
}

#[test]
fn context_menu_flips_near_right_and_bottom_edges() {
    let mut h = board();
    h.update(|s, _| s.menu = Some(("ALF-9", [880., 680.])));
    h.frame(0.);
    h.frame(1.);
    let m = h.find("ctx").unwrap().rect;
    assert!(m.x >= 0. && m.y >= 0., "{m:?}");
    assert!(
        m.x + m.w <= 900. && m.y + m.h <= 700.,
        "inside the window: {m:?}"
    );
    eq(m.x + m.w, 880.);
    eq(m.y + m.h, 680.);
}

#[test]
fn context_menu_keyboard_wraps_status_left_right_esc_and_tab_return_focus() {
    use crate::testing::Key;
    let mut h = board();
    open_by_key(&mut h, "ALF-15", Key::ContextMenu);
    let mut walk = Vec::new();
    for _ in 0..5 {
        h.key(Key::Down);
        h.frame(0.);
        walk.push(focused(&h).unwrap_or_default());
    }
    assert_eq!(
        walk,
        [
            "ctx-open",
            "ctx-assign",
            "ctx-urgent",
            "ctx-cancel",
            "ctx-status-option-2"
        ],
        "down walks the status and the rows and wraps"
    );
    h.key(Key::Up);
    h.frame(0.);
    assert_eq!(focused(&h).as_deref(), Some("ctx-cancel"), "up wraps back");
    h.key(Key::Home);
    h.frame(0.);
    assert_eq!(focused(&h).as_deref(), Some("ctx-status-option-2"));
    h.key(Key::End);
    h.frame(0.);
    assert_eq!(focused(&h).as_deref(), Some("ctx-cancel"));
    // Right on the status moves the card at once; the menu stays, on the new status.
    h.key(Key::Home);
    h.frame(0.);
    h.key(Key::Right);
    h.frame(0.);
    assert_eq!(h.state().status("ALF-15"), Some(3));
    assert!(h.find("ctx").is_some(), "the menu stays open");
    assert_eq!(focused(&h).as_deref(), Some("ctx-status-option-3"));
    assert_eq!(h.find("ctx-status-current").unwrap().text, "Em revisão");
    h.key(Key::Right);
    h.frame(0.);
    h.key(Key::Right);
    h.frame(0.);
    assert_eq!(
        h.state().status("ALF-15"),
        Some(4),
        "stops at the last status"
    );
    assert_eq!(focused(&h).as_deref(), Some("ctx-status-option-4"));
    for _ in 0..5 {
        h.key(Key::Left);
        h.frame(0.);
    }
    assert_eq!(
        h.state().status("ALF-15"),
        Some(0),
        "stops at the first status"
    );
    h.key(Key::Escape);
    h.frame(0.);
    assert!(h.find("ctx").is_none());
    assert_eq!(
        focused(&h).as_deref(),
        Some("card-ALF-15"),
        "Escape returns focus"
    );
    open_by_key(&mut h, "ALF-15", Key::ShiftF10);
    h.key(Key::Tab);
    h.frame(0.);
    h.frame(0.);
    assert!(h.find("ctx").is_none(), "Tab closes");
    assert_eq!(
        focused(&h).as_deref(),
        Some("card-ALF-15"),
        "Tab returns focus"
    );
    // A row that is off is reached, read with its hint, and chooses nothing.
    h.update(|s, _| s.person = false);
    open_by_key(&mut h, "ALF-15", Key::ContextMenu);
    h.key(Key::Down);
    h.frame(0.);
    h.key(Key::Down);
    h.frame(0.);
    assert_eq!(focused(&h).as_deref(), Some("ctx-assign"));
    assert_eq!(
        h.find("ctx-assign-hint").unwrap().text,
        "Sem pessoa definida no app"
    );
    h.key(Key::Enter);
    h.frame(0.);
    assert!(
        h.state().mine.is_empty() && h.find("ctx").is_some(),
        "off: nothing"
    );
}

#[test]
fn one_context_menu_at_a_time() {
    let mut h = board();
    h.secondary_press("card-ALF-12");
    h.frame(0.);
    h.secondary_press("card-ALF-9");
    h.frame(1.);
    let menus: Vec<_> = h.all().into_iter().filter(|f| f.role == "menu").collect();
    assert_eq!(menus.len(), 1, "one menu: {menus:?}");
    assert_eq!(menus[0].label, "Ações de ALF-9", "moved to the other card");
    // Near the right edge it turns: its right side on the point.
    let card = h.find("card-ALF-9").unwrap().rect;
    eq(menus[0].rect.x + menus[0].rect.w, card.x + card.w / 2.);
    // A press outside closes it.
    h.press_at(450., 650.);
    h.frame(0.);
    assert!(h.find("ctx").is_none(), "outside press closes");
}

#[test]
fn context_menu_glass_and_reduced_transparency_is_opaque() {
    let q = Theme::new(false, Accent::Blue).tone();
    let mut h = board();
    h.secondary_press("card-ALF-15");
    h.frame(1.);
    let m = h.inspect("ctx").unwrap();
    assert_eq!(m.backdrop_blur, 30., "glass blurs 30 (v5:454)");
    assert_eq!(m.fill, colour(q.glass));
    eq(m.radius, tok::RADIUS.menu);
    // Status dots: each in its colour, the picked one in the ink on the status fill.
    assert_eq!(h.find("ctx-status-option-0").unwrap().label, "Backlog");
    assert_eq!(h.inspect("ctx-status-dot-0").unwrap().fill, colour(q.gray));
    assert_eq!(
        h.inspect("ctx-status-dot-2").unwrap().fill,
        colour(q.on_status)
    );
    assert_eq!(
        h.inspect("ctx-status-indicator").unwrap().fill,
        colour(q.orange)
    );
    eq(
        h.find("ctx-status").unwrap().rect.h,
        tok::SIZE.round_button + 4.,
    );
    // Danger row in red_text, the checked row heavier with the check.
    assert_eq!(
        h.inspect("ctx-cancel-label").unwrap().text_color,
        Some(colour(q.red_text))
    );
    assert!(h.find("ctx-urgent-check").is_none());
    h.key(crate::testing::Key::Escape);
    h.frame(0.);
    h.update(|s, _| s.urgent.push("ALF-15"));
    h.secondary_press("card-ALF-15");
    h.frame(0.);
    assert!(
        h.find("ctx-urgent-check").is_some(),
        "Urgente on shows the check"
    );
    assert_eq!(
        h.inspect("ctx-urgent-label")
            .unwrap()
            .text_style
            .unwrap()
            .weight,
        600.
    );
    h.key(crate::testing::Key::Escape);
    h.frame(0.);
    // No transparency effects: Rune drops the blur, the glass turns opaque.
    h.reduced_transparency(true);
    h.secondary_press("card-ALF-15");
    h.frame(1.);
    let m = h.inspect("ctx").unwrap();
    assert_eq!(m.backdrop_blur, 0., "Rune drops the blur");
    let tok::Rgba(r, g, b, _) = q.glass;
    assert_eq!(
        m.fill,
        colour(tok::Rgba(r, g, b, 255)),
        "the glass is opaque"
    );
    h.key(crate::testing::Key::Escape);
    h.frame(0.);
    // Reduced motion: whole on its first frame.
    h.reduced_motion(true);
    h.secondary_press("card-ALF-15");
    let m = h.inspect("ctx").unwrap();
    assert!(
        (m.scale - 1.).abs() < 1e-3 && (m.opacity - 1.).abs() < 1e-3,
        "{} {}",
        m.scale,
        m.opacity
    );
}

#[test]
fn context_menu_picks_keep_focus_on_own_card() {
    use crate::testing::Key;
    let mut h = board();
    open_by_key(&mut h, "ALF-15", Key::ContextMenu);
    for _ in 0..3 {
        h.key(Key::Down);
        h.frame(0.);
    }
    assert_eq!(focused(&h).as_deref(), Some("ctx-urgent"));
    h.key(Key::Enter);
    h.frame(0.);
    h.frame(0.);
    assert_eq!(h.state().urgent, ["ALF-15"]);
    assert!(h.find("ctx").is_none());
    assert_eq!(
        focused(&h).as_deref(),
        Some("card-ALF-15"),
        "back on its own card"
    );
    open_by_key(&mut h, "ALF-15", Key::ContextMenu);
    h.key(Key::Down);
    h.frame(0.);
    h.key(Key::Down);
    h.frame(0.);
    h.key(Key::Space);
    h.frame(0.);
    h.frame(0.);
    assert_eq!(h.state().mine, ["ALF-15"]);
    assert_eq!(focused(&h).as_deref(), Some("card-ALF-15"));
    // Cancelling takes the card away: focus goes to no other card.
    open_by_key(&mut h, "ALF-16", Key::ContextMenu);
    h.key(Key::End);
    h.frame(0.);
    h.key(Key::Enter);
    h.frame(0.);
    h.frame(0.);
    assert_eq!(h.state().status("ALF-16"), None);
    let f = focused(&h);
    assert!(
        !f.as_deref().is_some_and(|k| k.starts_with("card-")),
        "focus fell on {f:?}"
    );
    // Pointer pick.
    h.secondary_press("card-ALF-12");
    h.frame(0.);
    h.press("ctx-open");
    h.frame(0.);
    assert_eq!(h.state().opened, ["ALF-12"]);
    assert!(h.find("ctx").is_none());
}

fn ring(h: &Harness<Board>, key: &str) -> Option<bool> {
    h.find(key).map(|f| f.focus_visible)
}

#[test]
fn context_menu_opened_by_key_after_a_mouse_click_lights_the_first_stop() {
    use crate::testing::Key;
    for k in [Key::ContextMenu, Key::ShiftF10] {
        let mut h = board();
        h.press("card-ALF-15");
        h.frame(0.);
        assert_eq!(
            ring(&h, "card-ALF-15"),
            Some(false),
            "the click hid the ring"
        );
        h.key(k);
        h.frame(0.);
        h.frame(1.);
        assert!(h.find("ctx").is_some(), "{k:?} opens");
        assert_eq!(focused(&h).as_deref(), Some("ctx-status-option-2"), "{k:?}");
        assert_eq!(ring(&h, "ctx-status-option-2"), Some(true), "{k:?}");
    }
}

#[test]
fn context_menu_opened_by_pointer_after_keys_holds_the_surface() {
    use crate::testing::Key;
    let mut h = board();
    h.key(Key::Tab);
    h.frame(0.);
    h.secondary_press("card-ALF-15");
    h.frame(1.);
    assert_eq!(focused(&h).as_deref(), Some("ctx"), "no row lit");
}

#[test]
fn context_menu_up_and_down_from_the_surface_of_a_pointer_open() {
    use crate::testing::Key;
    let mut h = board();
    h.secondary_press("card-ALF-15");
    h.frame(1.);
    h.key(Key::Up);
    h.frame(0.);
    assert_eq!(focused(&h).as_deref(), Some("ctx-cancel"), "Up: the last");
    h.key(Key::Escape);
    h.frame(0.);
    h.secondary_press("card-ALF-15");
    h.frame(1.);
    h.key(Key::Down);
    h.frame(0.);
    assert_eq!(
        focused(&h).as_deref(),
        Some("ctx-status-option-2"),
        "Down: the first"
    );
}

#[test]
fn context_menu_keys_move_focus_with_the_ring() {
    use crate::testing::Key;
    let mut h = board();
    open_by_key(&mut h, "ALF-15", Key::ContextMenu);
    for (k, at) in [(Key::Down, "ctx-open"), (Key::End, "ctx-cancel")] {
        h.key(k);
        h.frame(0.);
        assert_eq!(ring(&h, at), Some(true), "{k:?} lights {at}");
    }
}

#[test]
fn context_menu_off_row_with_a_pick_chooses_nothing_by_any_input() {
    use crate::testing::Key;
    let mut h = board();
    h.update(|s, _| s.person = false);
    open_by_key(&mut h, "ALF-15", Key::ContextMenu);
    h.key(Key::Down);
    h.frame(0.);
    h.key(Key::Down);
    h.frame(0.);
    assert_eq!(focused(&h).as_deref(), Some("ctx-assign"));
    for k in [Key::Enter, Key::Space] {
        h.key(k);
        h.frame(0.);
        assert!(
            h.state().mine.is_empty() && h.find("ctx").is_some(),
            "{k:?}"
        );
    }
    h.press("ctx-assign");
    h.frame(0.);
    assert!(
        h.state().mine.is_empty() && h.find("ctx").is_some(),
        "click"
    );
}

#[test]
fn context_menu_pick_by_pointer_returns_focus_without_the_ring_and_by_key_with_it() {
    use crate::testing::Key;
    let mut h = board();
    h.secondary_press("card-ALF-15");
    h.frame(1.);
    h.press("ctx-urgent");
    h.frame(0.);
    h.frame(0.);
    assert_eq!(h.state().urgent, ["ALF-15"]);
    assert_eq!(focused(&h).as_deref(), Some("card-ALF-15"));
    assert_eq!(
        ring(&h, "card-ALF-15"),
        Some(false),
        "pointer pick: no ring"
    );
    open_by_key(&mut h, "ALF-15", Key::ContextMenu);
    h.key(Key::End);
    h.frame(0.);
    h.key(Key::Up);
    h.frame(0.);
    h.key(Key::Enter);
    h.frame(0.);
    h.frame(0.);
    assert_eq!(focused(&h).as_deref(), Some("card-ALF-15"));
    assert_eq!(ring(&h, "card-ALF-15"), Some(true), "key pick: ring");
}

// ---- DropZone ----

/// Rune's `DRAG_THRESHOLD` on Windows and macOS (`rune/src/drag_out/mod.rs:45`): a press that
/// travels less opens the card (1b 5.11).
const DRAG_START: f32 = 4.;

#[derive(Clone, Copy)]
struct Grab {
    id: &'static str,
    from: usize,
    moved: bool,
    grab: [f32; 2],
    at: [f32; 2],
    over: Option<usize>,
    index: usize,
}
#[derive(Default)]
struct Dz {
    cols: [Vec<&'static str>; 3],
    rects: std::collections::HashMap<String, [f32; 4]>,
    drag: Option<Grab>,
    sent: Vec<(&'static str, usize, usize)>,
    opened: Vec<&'static str>,
    /// The card last released with nowhere to land, and how many times.
    back: Option<(&'static str, u32)>,
    backs: u32,
}
fn dz_board() -> Dz {
    Dz {
        cols: [vec!["A1", "A2"], vec!["B1", "B2"], vec![]],
        ..Dz::default()
    }
}
fn dz_card(id: &'static str, q: &Tone) -> Node {
    row()
        .key(format!("dzc-{id}"))
        .label(id)
        .focusable(true)
        .h(60.)
        .w_full()
        .fill(q.card)
        .child(text(id))
}
fn dz_drag(s: &mut Dz, id: &'static str, d: &crate::Drag, tx: &mut Tx<'_>) {
    let p = d.window_point();
    match d.phase {
        crate::Phase::Down => {
            let r = s.rects[&format!("dzc-{id}")];
            let from = s.cols.iter().position(|c| c.contains(&id)).unwrap();
            s.drag = Some(Grab {
                id,
                from,
                moved: false,
                grab: [p[0] - r[0], p[1] - r[1]],
                at: p,
                over: None,
                index: 0,
            });
        }
        crate::Phase::Move => {
            let Some(g) = s.drag.as_mut() else { return };
            if !g.moved && d.dx.hypot(d.dy) < DRAG_START {
                return;
            }
            g.moved = true;
            g.at = p;
            // Rune lands a drag's Move commits at once unless asked: the slot's neighbours slide.
            tx.animated();
            let cols: Vec<[f32; 4]> = (0..3).map(|i| s.rects[&format!("dz-col-{i}")]).collect();
            g.over = sync_labs_ui_core::drag::drop_to(
                g.from,
                sync_labs_ui_core::drag::slot_at(p, &cols),
            );
            g.index = g.over.map_or(0, |o| {
                let centres: Vec<f32> = s.cols[o]
                    .iter()
                    .filter(|&&c| c != id)
                    .map(|c| {
                        let r = s.rects[&format!("dzc-{c}")];
                        r[1] + r[3] / 2.
                    })
                    .collect();
                sync_labs_ui_core::drag::index_at(p[1], &centres)
            });
        }
        crate::Phase::Up => {
            let Some(g) = s.drag.take() else { return };
            let landed = !d.cancelled() && g.over.is_some();
            if g.moved && !landed {
                s.backs += 1;
                s.back = Some((id, s.backs));
            }
            if d.cancelled() {
                return;
            }
            if !g.moved {
                s.opened.push(id);
            } else if let Some(to) = g.over {
                for c in &mut s.cols {
                    c.retain(|x| *x != id);
                }
                let at = g.index.min(s.cols[to].len());
                s.cols[to].insert(at, id);
                s.sent.push((id, to, at));
            }
        }
    }
}
fn dz_view(s: &Dz, cx: &Ctx) -> Node {
    let t = theme(cx);
    let q = t.tone();
    let lifted = s.drag.filter(|g| g.moved).map(|g| g.id);
    let back = s.back.map(|(id, n)| (format!("dzc-{id}"), n));
    let base = row()
        .gap(12.)
        .pad(16.)
        .children(s.cols.iter().enumerate().map(|(i, c)| {
            let mut zone = DropZone::new(format!("dz-{i}"))
                .lifted(lifted.map(|id| format!("dzc-{id}")).as_deref())
                .reduced_motion(cx.reduced_motion)
                .released(back.as_ref().map(|(k, n)| (k.as_str(), *n)));
            if let Some(g) = s.drag.filter(|g| g.moved && g.over == Some(i)) {
                zone = zone.slot(Some(g.index), 60.);
            }
            for &id in c {
                zone = zone.card(
                    format!("dzc-{id}"),
                    dz_card(id, q)
                        .on_layout(move |s: &mut Dz, r| {
                            s.rects.insert(format!("dzc-{id}"), [r.x, r.y, r.w, r.h]);
                        })
                        .on_drag(move |s: &mut Dz, d, tx| dz_drag(s, id, d, tx)),
                );
            }
            col()
                .key(format!("dz-col-{i}"))
                .w(150.)
                .min_h(400.)
                .on_layout(move |s: &mut Dz, r| {
                    s.rects.insert(format!("dz-col-{i}"), [r.x, r.y, r.w, r.h]);
                })
                .child(zone.build::<Dz>(&t))
        }));
    let mut layer = Vec::new();
    if let Some(g) = s.drag.filter(|g| g.moved) {
        let key = format!("dzc-{}", g.id);
        let w = s.rects.get(&key).map_or(150., |r| r[2]);
        drag_copy(
            &key,
            dz_card(g.id, q),
            [g.at[0] - g.grab[0], g.at[1] - g.grab[1], w],
            &t,
            &mut layer,
        );
    }
    root(base, layer)
}
fn dz() -> Harness<Dz> {
    let mut h = Harness::app(dz_board(), dz_view, (900., 700.), false);
    h.frame(0.);
    h
}
fn centre(h: &Harness<Dz>, key: &str) -> (f32, f32) {
    let r = h.find(key).unwrap().rect;
    (r.x + r.w / 2., r.y + r.h / 2.)
}
/// Press `key`'s centre and move the pointer by steps to (x, y).
fn drag_to(h: &mut Harness<Dz>, key: &str, x: f32, y: f32) {
    let (x0, y0) = centre(h, key);
    h.pointer_move(x0, y0);
    h.pointer_down(x0, y0);
    h.frame(0.);
    for i in 1..=4 {
        let f = i as f32 / 4.;
        h.pointer_move(x0 + (x - x0) * f, y0 + (y - y0) * f);
        h.frame(0.);
    }
}

#[test]
fn drop_zone_opens_slot_where_card_lands() {
    let mut h = dz();
    let b1 = h.find("dzc-B1").unwrap().rect;
    let b2 = h.find("dzc-B2").unwrap().rect;
    let a1 = h.find("dzc-A1").unwrap().rect;
    // Over B2's top half: the card would land between B1 and B2.
    drag_to(&mut h, "dzc-A1", b2.x + 40., b2.y + 10.);
    let slot = h
        .find("dz-1-slot")
        .expect("a slot opens where the card lands");
    eq(slot.rect.y, b1.y + b1.h + 10.);
    eq(slot.rect.h, 60.);
    eq(slot.rect.w, b1.w);
    let info = h.inspect("dz-1-slot").unwrap();
    let q = Theme::new(false, Accent::Blue).tone();
    assert_eq!(info.fill, colour(q.fill2));
    eq(info.radius, tok::RADIUS.card);
    assert!(h.find("dz-0-slot").is_none(), "none in its own column");
    eq(h.inspect("dzc-B2").unwrap().target[1], b2.y + 60. + 10.);
    assert!(
        h.find("dzc-B2").unwrap().moving,
        "the card below slides down"
    );
    // On `SPRING.slide` (0.30, no bounce): within 1.5 of its place at 0.30, halfway at 0.075.
    h.frame(0.075);
    let half = h.find("dzc-B2").unwrap().rect.y - b2.y;
    assert!(
        (25. ..45.).contains(&half),
        "a quarter of the slide in: {half}"
    );
    h.frame(f64::from(tok::SPRING.slide.duration) - 0.075);
    let b = h.find("dzc-B2").unwrap().rect.y - b2.y;
    assert!((b - 70.).abs() < 1.5, "slides on SPRING.slide: {b}");
    h.frame(1.);
    eq(h.find("dzc-B2").unwrap().rect.y, b2.y + 70.);
    // The source stays in place at 35%; a copy follows the pointer, held where it was taken.
    eq(h.find("dzc-A1").unwrap().opacity, 0.35);
    let copy = h.find("dzc-A1-copy").expect("a copy follows the pointer");
    eq(copy.rect.w, a1.w);
    eq(copy.rect.x, b2.x + 40. - a1.w / 2.);
    eq(copy.rect.y, b2.y + 10. - a1.h / 2.);
    assert!(
        h.inspect("dzc-A1-copy").unwrap().inert,
        "the copy takes no input"
    );
    // Above B1's centre the slot moves to the top.
    h.pointer_move(b1.x + 40., b1.y + 5.);
    h.frame(1.);
    eq(h.find("dz-1-slot").unwrap().rect.y, b1.y);
    h.pointer_up(b1.x + 40., b1.y + 5.);
    h.frame(0.);
    assert_eq!(h.state().sent, [("A1", 1, 0)]);
    assert!(h.find("dz-1-slot").is_none() && h.find("dzc-A1-copy").is_none());
    // It starts where the copy was (40 in from the column's left, held at its centre), not in place.
    let a = h.find("dzc-A1").unwrap();
    assert!(a.moving, "the card flies");
    eq(a.rect.x, b1.x + 40. - a1.w / 2.);
    h.frame(1.);
    eq(h.find("dzc-A1").unwrap().rect.y, b1.y);
    eq(h.find("dzc-A1").unwrap().opacity, 1.);
}

#[test]
fn drop_outside_or_own_column_sends_nothing() {
    use crate::testing::Key;
    let mut h = dz();
    let a2 = h.find("dzc-A2").unwrap().rect;
    drag_to(&mut h, "dzc-A1", a2.x + 40., a2.y + a2.h - 5.);
    assert!(
        (0..3).all(|i| h.find(&format!("dz-{i}-slot")).is_none()),
        "own column: no slot"
    );
    h.pointer_up(a2.x + 40., a2.y + a2.h - 5.);
    h.frame(1.);
    drag_to(&mut h, "dzc-A1", 850., 650.);
    assert!(
        (0..3).all(|i| h.find(&format!("dz-{i}-slot")).is_none()),
        "outside: no slot"
    );
    h.pointer_up(850., 650.);
    h.frame(1.);
    // Escape mid-drag cancels.
    let b1 = h.find("dzc-B1").unwrap().rect;
    drag_to(&mut h, "dzc-A1", b1.x + 40., b1.y + 5.);
    assert!(h.find("dz-1-slot").is_some());
    h.key(Key::Escape);
    h.frame(0.);
    h.pointer_up(b1.x + 40., b1.y + 5.);
    h.frame(1.);
    assert!(
        h.state().sent.is_empty(),
        "nothing sent: {:?}",
        h.state().sent
    );
    assert!(h.state().opened.is_empty());
    assert_eq!(h.state().cols[0], ["A1", "A2"]);
    assert!(h.find("dz-1-slot").is_none() && h.find("dzc-A1-copy").is_none());
    eq(h.find("dzc-A1").unwrap().opacity, 1.);
}

#[test]
fn drop_flight_skipped_under_reduced_motion() {
    let mut h = dz();
    h.reduced_motion(true);
    h.frame(0.);
    let b2 = h.find("dzc-B2").unwrap().rect;
    drag_to(&mut h, "dzc-A1", b2.x + 40., b2.y + 10.);
    assert!(h.find("dz-1-slot").is_some());
    let b = h.find("dzc-B2").unwrap();
    assert!(!b.moving, "neighbours jump, no slide");
    eq(b.rect.y, b2.y + 70.);
    h.pointer_up(b2.x + 40., b2.y + 10.);
    h.frame(0.);
    // Rune matches nothing under reduced motion: the card shows in its place at once.
    let a = h.find("dzc-A1").unwrap();
    eq(a.rect.x, b2.x);
    eq(a.rect.y, b2.y);
}

#[test]
fn press_without_drag_opens() {
    let mut h = dz();
    let (x, y) = centre(&h, "dzc-A1");
    h.pointer_move(x, y);
    h.pointer_down(x, y);
    h.frame(0.);
    h.pointer_move(x + 2., y + 1.);
    h.frame(0.);
    assert!(h.find("dzc-A1-copy").is_none(), "2 pt is no drag");
    h.pointer_up(x + 2., y + 1.);
    h.frame(0.);
    assert_eq!(h.state().opened, ["A1"]);
    assert!(h.state().sent.is_empty());
}

/// Released with no place to land (outside, own column, Escape): the card flies back from the
/// copy to its origin; under reduced motion it is just there.
#[test]
fn drop_without_a_target_flies_back_to_the_origin() {
    use crate::testing::Key;
    let a2 = dz().find("dzc-A2").unwrap().rect;
    type Release = Box<dyn Fn(&mut Harness<Dz>)>;
    let cases: [(&str, (f32, f32), Release); 3] = [
        (
            "outside",
            (850., 650.),
            Box::new(|h| h.pointer_up(850., 650.)),
        ),
        (
            "own column",
            (a2.x + 40., a2.y + a2.h - 5.),
            Box::new(move |h| h.pointer_up(a2.x + 40., a2.y + a2.h - 5.)),
        ),
        (
            "escape",
            (850., 650.),
            Box::new(|h| {
                h.key(Key::Escape);
                h.frame(0.);
                h.pointer_up(850., 650.)
            }),
        ),
    ];
    for (name, (x, y), release) in cases {
        let mut h = dz();
        let a1 = h.find("dzc-A1").unwrap().rect;
        drag_to(&mut h, "dzc-A1", x, y);
        let from = h.find("dzc-A1-copy").unwrap().rect;
        release(&mut h);
        h.frame(0.);
        assert!(h.find("dzc-A1-copy").is_none(), "{name}: the copy is gone");
        let a = h.find("dzc-A1").unwrap();
        assert!(a.moving, "{name}: the card flies back");
        assert!(
            (a.rect.x - from.x).abs() < 2. && (a.rect.y - from.y).abs() < 2.,
            "{name}: starts at the copy {from:?}, not {:?}",
            a.rect
        );
        h.frame(1.);
        let a = h.find("dzc-A1").unwrap();
        eq(a.rect.x, a1.x);
        eq(a.rect.y, a1.y);
        eq(a.opacity, 1.);
    }
    let mut h = dz();
    h.reduced_motion(true);
    h.frame(0.);
    let a1 = h.find("dzc-A1").unwrap().rect;
    drag_to(&mut h, "dzc-A1", 850., 650.);
    h.pointer_up(850., 650.);
    h.frame(0.);
    // No trajectory: it is at its place at once, not at the copy.
    let a = h.find("dzc-A1").unwrap();
    eq(a.rect.x, a1.x);
    eq(a.rect.y, a1.y);
    assert!(h.find("dzc-A1-copy").is_none());
}

/// The holder that lets the card fly back must not take the card's focus: after a pointer drag
/// released with nowhere to land, focus stays on the card (A1), without a ring, never on A2.
#[test]
fn drop_without_a_target_keeps_focus_on_the_origin_card() {
    use crate::testing::Key;
    let a2 = dz().find("dzc-A2").unwrap().rect;
    for name in ["outside", "own column", "escape"] {
        let mut h = dz();
        let (x, y) = match name {
            "own column" => (a2.x + 40., a2.y + a2.h - 5.),
            _ => (850., 650.),
        };
        drag_to(&mut h, "dzc-A1", x, y);
        assert_eq!(focused(&h).as_deref(), Some("dzc-A1"), "{name}: in drag");
        if name == "escape" {
            h.key(Key::Escape);
            h.frame(0.);
        }
        h.pointer_up(x, y);
        for _ in 0..2 {
            h.frame(0.);
            assert_eq!(focused(&h).as_deref(), Some("dzc-A1"), "{name}: after");
            assert!(!h.find("dzc-A1").unwrap().focus_visible, "{name}: ring");
        }
        h.frame(1.);
        assert_eq!(focused(&h).as_deref(), Some("dzc-A1"), "{name}: settled");
    }
}

/// D9 with the ring on: the last input was the keyboard (the card reached by Tab), so the card the
/// holder remounts gets its focus back WITH the ring, and still never A2.
#[test]
fn released_card_after_keys_gets_focus_back_with_the_ring() {
    use crate::testing::Key;
    let mut h = dz();
    for _ in 0..8 {
        if focused(&h).as_deref() == Some("dzc-A1") {
            break;
        }
        h.key(Key::Tab);
        h.frame(0.);
    }
    assert_eq!(focused(&h).as_deref(), Some("dzc-A1"), "Tab reached A1");
    assert!(h.find("dzc-A1").unwrap().focus_visible, "keyboard ring");
    // The app releases A1 with nowhere to land: the holder remounts it.
    h.update(|s, _| {
        s.backs += 1;
        s.back = Some(("A1", s.backs));
    });
    for _ in 0..2 {
        h.frame(0.);
        assert_eq!(focused(&h).as_deref(), Some("dzc-A1"), "back on A1");
        assert!(h.find("dzc-A1").unwrap().focus_visible, "with the ring");
    }
    h.frame(1.);
    assert_eq!(focused(&h).as_deref(), Some("dzc-A1"), "settled");
    assert!(h.find("dzc-A1").unwrap().focus_visible, "ring kept");
}

// ---- docs/rune.md falta 23: what the pinned kit's Progress does ----

struct Kv(f32);
fn kv_view(s: &Kv, cx: &Ctx) -> Node {
    let t = theme(cx);
    col().w(240.).child(Node::from_el(
        rune_kit::Progress::new(Some(s.0)).build(crate::theme::kit(&t)),
    ))
}
/// The kit's `Progress` does animate on its default spring (so falta 23 says only "cores fixas").
#[test]
fn kit_progress_fill_animates_on_its_default_spring() {
    let mut h = Harness::new(Kv(0.2), kv_view, (400., 300.), false);
    eq(h.find("fill").unwrap().rect.w, 80.);
    h.update(|s, _| s.0 = 0.8);
    h.frame(0.);
    h.frame(0.05);
    let mid = h.find("fill").unwrap();
    assert!(
        mid.moving && mid.rect.w > 80. && mid.rect.w < 320.,
        "{:?}",
        mid.rect
    );
    h.frame(1.);
    eq(h.find("fill").unwrap().rect.w, 320.);
}
