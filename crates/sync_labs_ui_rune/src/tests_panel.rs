//! L15: Sheet (R7 sheet 1), CommandPalette (command-palette 3), Banner (banner 3) and Markdown.
use super::*;
use crate::testing::{Harness, Key};
use crate::theme::colour;
use sync_labs_ui_core::notice::{BANNER_LIFE, Feed};
use sync_labs_ui_core::search;
use sync_labs_ui_core::sheet::{Origin, SheetState};
use sync_labs_ui_tokens as tok;

fn eq(a: f32, b: f32) {
    assert!((a - b).abs() <= 0.5, "{a} != {b}")
}
fn theme(cx: &Ctx) -> Theme {
    Theme::new(cx.system_dark, Accent::Blue)
}
fn focused<S>(h: &Harness<S>) -> Option<String> {
    h.all().into_iter().find(|f| f.focused).map(|f| f.key)
}

// ---- Sheet ----

const CARDS: [&str; 2] = ["ALF-15", "ALF-16"];

#[derive(Default)]
struct Panel {
    sheet: SheetState<&'static str>,
    opener: String,
    sections: usize,
    closes: u32,
}
fn panel_view(s: &Panel, cx: &Ctx) -> Node {
    let t = theme(cx);
    let q = t.tone();
    let cards = CARDS.iter().map(|&id| {
        let key = format!("card-{id}");
        if s.sheet.placeholder(&id) {
            // The slot the card left: it became the panel.
            return layers().key(format!("slot-{id}")).w(200.).h(60.);
        }
        row()
            .key(key.clone())
            .role(Role::Button)
            .label(id)
            .focusable(true)
            .w(200.)
            .h(60.)
            .fill(q.card)
            .matched(key.clone())
            .on_press(move |s: &mut Panel, _| {
                s.sheet.open(id, Origin::Card);
                s.opener = format!("card-{id}");
            })
            .child(text(id))
    });
    let base = col().gap(10.).pad(16.).children(cards).child(
        row()
            .key("open-else")
            .role(Role::Button)
            .label("Abrir de outro lugar")
            .focusable(true)
            .w(200.)
            .h(40.)
            .on_press(|s: &mut Panel, _| {
                s.sheet.open("ALF-16", Origin::Elsewhere);
                s.opener = "open-else".into();
            })
            .child(text("Abrir de outro lugar")),
    );
    let mut layer = Vec::new();
    if let Some(&id) = s.sheet.current() {
        let mut sheet = Sheet::new("sheet", "Detalhe da tarefa")
            .opener(s.opener.clone())
            .showing(id)
            .header(text(format!("Org Alfa · {id}")).key("sheet-id"))
            .close_label("Fechar")
            .reduced_motion(cx.reduced_motion)
            .on_close(|s: &mut Panel, _| {
                s.sheet.close();
                s.closes += 1;
            });
        if s.sheet.origin() == Some(Origin::Card) {
            sheet = sheet.from_card(format!("card-{id}"));
        }
        sheet = sheet.section(
            row()
                .key("sheet-title")
                .focusable(true)
                .label("Título")
                .child(text(format!("Título de {id}"))),
        );
        for i in 0..s.sections {
            sheet = sheet.section(text(format!("Seção {i}")).key(format!("sec-{i}")).h(80.));
        }
        sheet
            .footer(
                row()
                    .key("sheet-comment")
                    .focusable(true)
                    .label("Comentário")
                    .child(text("Comentário")),
            )
            .build(&t, &mut layer);
    }
    root(base, layer)
}
fn panel(size: (f32, f32)) -> Harness<Panel> {
    Harness::new(Panel::default(), panel_view, size, false)
}

#[test]
fn sheet_is_460_or_window_width() {
    for (w, want) in [(1280., 460.), (400., 400.)] {
        let mut h = panel((w, 800.));
        h.press("open-else");
        h.frame(1.);
        let r = h.find("sheet").unwrap().rect;
        eq(r.w, want);
        eq(r.x + r.w, w);
        eq(r.y, 0.);
        eq(r.h, 800.);
        let q = Theme::new(false, Accent::Blue).tone();
        let p = h.inspect("sheet").unwrap();
        assert_eq!(p.fill, colour(q.sheet));
        eq(p.radius, 0.);
        let scrim = h.inspect("sheet-scrim").unwrap();
        assert_eq!(scrim.fill, colour(q.scrim));
        eq(scrim.rect[2], w);
        // Close: round 32 in `fill`; the body starts 22 in; sections 18 apart.
        let c = h.inspect("sheet-close").unwrap();
        eq(c.rect[2], tok::SIZE.round_button);
        assert_eq!(c.fill, colour(q.fill));
        assert_eq!(h.find("sheet-close").unwrap().label, "Fechar");
        let title = h.find("sheet-title").unwrap().rect;
        eq(title.x, r.x + tok::SIZE.sheet_pad);
        assert_eq!(h.a11y("sheet").unwrap()["role"], "dialog");
    }
}

#[test]
fn sheet_esc_and_scrim_close_and_focus_returns() {
    // From the card, by keys: Esc closes, focus back on the card with the ring.
    let mut h = panel((1280., 800.));
    h.update(|_, tx| tx.focus("card-ALF-15"));
    h.frame(0.);
    // The app's key (Return on its card) opens it.
    h.update(|s, _| {
        s.sheet.open("ALF-15", Origin::Card);
        s.opener = "card-ALF-15".into();
    });
    h.frame(0.);
    h.frame(1.);
    assert_eq!(h.state().sheet.current(), Some(&"ALF-15"));
    assert_eq!(
        focused(&h).as_deref(),
        Some("sheet"),
        "focus moves to the panel itself (the accepted `sheet.focus()`)"
    );
    h.key(Key::Escape);
    h.frame(0.);
    h.frame(1.);
    assert!(h.find("sheet").is_none(), "Esc closes");
    assert_eq!(
        focused(&h).as_deref(),
        Some("card-ALF-15"),
        "back on the card"
    );
    assert!(h.find("card-ALF-15").unwrap().focus_visible, "ring: keys");
    // Pressing the scrim closes too, focus back on the card, never on ALF-16.
    h.press("card-ALF-15");
    h.frame(1.);
    h.press_at(100., 600.);
    h.frame(0.);
    h.frame(1.);
    assert!(h.find("sheet").is_none(), "the scrim closes");
    assert_eq!(focused(&h).as_deref(), Some("card-ALF-15"));
    // From elsewhere: back on the button that opened it.
    h.press("open-else");
    h.frame(1.);
    h.press("sheet-close");
    h.frame(0.);
    h.frame(1.);
    assert!(h.find("sheet").is_none(), "the X closes");
    assert_eq!(focused(&h).as_deref(), Some("open-else"));
    assert_eq!(h.state().closes, 3);
}

#[test]
fn sheet_traps_tab() {
    let mut h = panel((1280., 800.));
    h.press("open-else");
    h.frame(1.);
    for i in 0..8 {
        h.key(Key::Tab);
        h.frame(0.);
        let f = focused(&h).unwrap_or_default();
        assert!(
            f.starts_with("sheet"),
            "Tab {i} stays in the panel, not {f:?}"
        );
    }
}

#[test]
fn sheet_opens_in_place_under_reduced_motion() {
    let mut h = panel((1280., 800.));
    h.reduced_motion(true);
    h.press("card-ALF-15");
    let r = h.find("sheet").unwrap();
    eq(r.rect.x, 1280. - 460.);
    eq(r.rect.w, 460.);
    assert!((r.opacity - 1.).abs() < 0.01, "panel opacity {}", r.opacity);
    assert!(
        h.find("slot-ALF-15").is_some(),
        "the app keeps the slot (SheetState)"
    );
    // No travel: in place at once; Rune keeps only its short reduced fade on the content.
    h.frame(0.2);
    let body = h.find("sheet-body").unwrap();
    eq(body.rect.x, 1280. - 460.);
    assert!(
        (body.opacity - 1.).abs() < 0.01,
        "body opacity {}",
        body.opacity
    );
    h.key(Key::Escape);
    h.frame(0.);
    assert!(h.find("sheet").is_none(), "closes in place, at once");
}

#[test]
fn sheet_from_card_flies_from_the_card_and_elsewhere_from_the_edge() {
    let mut h = panel((1280., 800.));
    let card = h.find("card-ALF-15").unwrap().rect;
    h.press("card-ALF-15");
    h.frame(0.02);
    let r = h.find("sheet").unwrap().rect;
    assert!(
        r.x < 1280. - 460. - 50. && r.w < 400.,
        "starts at the card: {r:?} (card {card:?})"
    );
    h.frame(1.);
    eq(h.find("sheet").unwrap().rect.x, 1280. - 460.);
    h.key(Key::Escape);
    h.frame(1.);
    // From elsewhere: in from the right edge.
    h.press("open-else");
    h.frame(0.02);
    let r = h.find("sheet").unwrap().rect;
    assert!(r.x > 1280. - 460. + 50., "comes from the right: {r:?}");
    h.frame(1.);
    eq(h.find("sheet").unwrap().rect.x, 1280. - 460.);
}

#[test]
fn sheet_long_content_scrolls_inside() {
    let mut h = panel((1280., 600.));
    h.update(|s, _| s.sections = 30);
    h.press("open-else");
    h.frame(1.);
    let body = h.find("sheet-body").unwrap().rect;
    let foot = h.find("sheet-comment").unwrap().rect;
    let sec = h.find("sec-0").unwrap().rect;
    assert!(foot.y + foot.h <= 600., "the foot stays in sight");
    h.wheel("sheet-body", -300.);
    h.frame(1.);
    let after = h.find("sec-0").unwrap().rect;
    assert!(
        after.y < sec.y - 100.,
        "the body scrolled: {sec:?} -> {after:?}"
    );
    eq(h.find("sheet-body").unwrap().rect.y, body.y);
    eq(h.find("sheet-comment").unwrap().rect.y, foot.y);
    eq(h.find("sheet-close").unwrap().rect.y, tok::SPACE.m);
}

#[test]
fn sheet_switch_shows_the_new_task() {
    let mut h = panel((1280., 800.));
    h.press("card-ALF-15");
    h.frame(1.);
    h.update(|s, _| {
        s.sheet.open("ALF-16", Origin::Elsewhere);
    });
    h.frame(1.);
    assert_eq!(h.find("sheet-id").unwrap().text, "Org Alfa · ALF-16");
    assert!(h.find("card-ALF-15").is_some(), "the old card is back");
}

// ---- Markdown ----

struct Md(usize);
fn md_view(s: &Md, cx: &Ctx) -> Node {
    let t = theme(cx);
    col().w(400.).children((0..s.0).map(|i| {
        Markdown::new(
            format!("md-{i}"),
            "Revisei **a capa** e deixei duas perguntas no `briefing.pdf`.",
        )
        .build(&t)
    }))
}

#[test]
fn markdown_renders_and_169_comments_do_not_panic() {
    let h = Harness::new(Md(1), md_view, (500., 400.), false);
    let all = h.all();
    let words: String = all.iter().map(|f| f.text.as_str()).collect();
    assert!(words.contains("a capa"), "{words}");
    assert!(!words.contains("**"), "the marks are rendered, not shown");
    let mut h = Harness::new(Md(169), md_view, (500., 400.), false);
    h.frame(1.);
    assert!(h.find("md-168").is_some());
}

// ---- CommandPalette ----

const ACTIONS: [(&str, &str, &str); 3] = [
    ("nova", "Nova tarefa", "Ctrl N"),
    ("hoje", "Ir para Hoje", ""),
    ("prefs", "Preferências", ""),
];
/// id, title, status (0 a fazer, 1 fazendo, 2 revisão, 3 feita, 4 cancelada).
const TASKS: [(&str, &str, usize); 11] = [
    ("ALF-15", "Revisar material de lançamento", 1),
    ("ALF-16", "Conferir as cópias diárias", 0),
    ("ALF-17", "Preparar a apresentação", 1),
    ("ALF-18", "Revisão do contrato de suporte", 2),
    ("ALF-19", "Atualizar o guia de marca", 0),
    ("ALF-20", "Planejar a revisão trimestral", 0),
    ("ALF-21", "Revisar textos do aplicativo", 0),
    ("ALF-22", "Separar fotos para o catálogo", 0),
    ("BET-04", "Organizar a agenda", 0),
    ("ALF-12", "Revisão de acessos do time", 3),
    ("ALF-09", "Revisão antiga do site", 4),
];
const STATUS: [&str; 5] = ["A fazer", "Fazendo", "Revisão", "Feita", "Cancelada"];

#[derive(Default)]
struct Pal {
    open: bool,
    query: TextEdit,
    sel: usize,
    picked: Vec<String>,
    feed: Feed<&'static str>,
    now: f64,
    pressed: Vec<&'static str>,
    acted: Vec<&'static str>,
    reduced_transparency: bool,
}
fn pal_view(s: &Pal, cx: &Ctx) -> Node {
    let t = theme(cx);
    let q = t.tone();
    let base = col().pad(16.).gap(8.).child(
        row()
            .key("open-palette")
            .role(Role::Button)
            .label("Buscar (Ctrl K)")
            .focusable(true)
            .w(200.)
            .h(40.)
            .on_press(|s: &mut Pal, _| s.open = true)
            .child(text("Buscar")),
    );
    let mut layer = Vec::new();
    if s.open {
        let query = s.query.text().trim().to_owned();
        let acts: Vec<_> = ACTIONS
            .iter()
            .filter(|a| query.is_empty() || fold_matches(a.1, &query))
            .collect();
        let pool: Vec<_> = TASKS
            .iter()
            .filter(|t| !query.is_empty() || t.2 < 3)
            .collect();
        let hits = search::filter(&pool, &query, 8, |t, q| fold_matches(t.1, q));
        let mut rows_a = Vec::new();
        for a in &acts {
            let label = a.1;
            let mut r =
                PaletteRow::new(a.0, a.1)
                    .icon(&icons::MAIS)
                    .on_pick(move |s: &mut Pal, _| {
                        s.picked.push(label.into());
                        s.open = false;
                    });
            if !a.2.is_empty() {
                r = r.keys(a.2);
            }
            rows_a.push(r);
        }
        let fills = [q.accent, q.orange, q.purple, q.live, q.red];
        let rows_t: Vec<_> = hits
            .shown
            .iter()
            .map(|&i| {
                let (id, title, st) = *pool[i];
                let ink = if st == 0 { q.on_accent } else { q.on_status };
                PaletteRow::new(id, title)
                    .badge("A", q.avatar[0])
                    .id(id)
                    .status(STATUS[st], fills[st], ink)
                    .on_pick(move |s: &mut Pal, _| {
                        s.picked.push(id.into());
                        s.open = false;
                    })
            })
            .collect();
        let mut p = CommandPalette::new(
            "cp",
            "Buscar ou agir",
            &s.query,
            "Buscar tarefas ou digitar um comando",
        );
        if !rows_a.is_empty() {
            p = p.group("Ações", rows_a);
        }
        if !rows_t.is_empty() {
            p = p.group(
                if query.is_empty() {
                    "Tarefas abertas"
                } else {
                    "Tarefas"
                },
                rows_t,
            );
        }
        if hits.more > 0 {
            p = p.more(format!("e mais {} tarefas", hits.more));
        }
        p.empty(format!("Nada encontrado para “{query}”."))
            .selected(s.sel)
            .esc_key("Esc")
            .hint(&["↑", "↓"], "escolher")
            .hint(&["Enter"], "abrir")
            .opener("open-palette")
            .reduced_motion(cx.reduced_motion)
            .on_edit(|s: &mut Pal| &mut s.query)
            .on_select(|s: &mut Pal, i, _| s.sel = i)
            .on_close(|s: &mut Pal, _| s.open = false)
            .build(&t, &mut layer);
    }
    // The notification hides while the palette is open (the app does not draw it).
    if !s.open
        && let Some(n) = s.feed.front()
    {
        let item = *n.item();
        let error = item.starts_with("erro");
        let kind = if error {
            BannerKind::Error
        } else {
            BannerKind::Activity
        };
        let mut b = Banner::new(
            format!("bn-{}", n.id()),
            kind,
            if error {
                "Não deu para mover ALF-15"
            } else {
                "Agente Alfa"
            },
            item,
        )
        .close("Fechar", |s: &mut Pal, _| {
            s.feed.dismiss();
        })
        .on_hold(|s: &mut Pal, held, tx| {
            let now = tx.clock();
            s.feed.hold(held, now)
        })
        .reduced_motion(cx.reduced_motion)
        .reduced_transparency(s.reduced_transparency);
        if error {
            b = b.action("Tentar de novo", move |s: &mut Pal, _| {
                s.acted.push(item);
                s.feed.dismiss();
            });
            if s.feed.errors_behind() > 0 {
                b = b.more(format!("+{} erro", s.feed.errors_behind()));
            }
        } else {
            b = b
                .avatar(Avatar::new("alfa", "Agente Alfa", AvatarKind::Agent, 36.).build(&t))
                .on_press(format!("Abrir ALF-15: {item}"), move |s: &mut Pal, _| {
                    s.pressed.push(item);
                    s.feed.dismiss();
                });
            if s.feed.more() > 0 {
                b = b.more(format!("+{}", s.feed.more()));
            }
        }
        b.build(&t, &mut layer);
    }
    root(base, layer)
}
fn pal_poll(s: &mut Pal, now: f64, tx: &mut Tx<'_>) -> bool {
    s.now = now;
    s.feed.tick(now);
    if let Some(t) = s.feed.next_due(now) {
        tx.wake_at(t);
    }
    true
}
fn pal(size: (f32, f32)) -> Harness<Pal> {
    Harness::new(Pal::default(), pal_view, size, false).with_poll(pal_poll)
}
fn open_palette(h: &mut Harness<Pal>) {
    h.press("open-palette");
    h.frame(0.);
    h.frame(1.);
}
fn type_text(h: &mut Harness<Pal>, s: &str) {
    for c in s.chars() {
        h.key(Key::Char(c));
        h.frame(0.);
    }
}
fn titles(h: &Harness<Pal>) -> Vec<String> {
    let mut rows: Vec<_> = h
        .all()
        .into_iter()
        .filter(|f| f.key.starts_with("cp-row-") && f.key.ends_with("-title"))
        .collect();
    rows.sort_by(|a, b| a.rect.y.total_cmp(&b.rect.y));
    rows.into_iter().map(|f| f.text).collect()
}

#[test]
fn palette_lists_app_groups_when_empty() {
    let mut h = pal((1280., 800.));
    open_palette(&mut h);
    let p = h.find("cp").unwrap().rect;
    eq(p.w, tok::SIZE.palette);
    eq(p.y + p.h / 2., 400.);
    eq(p.x + p.w / 2., 640.);
    let t = titles(&h);
    assert_eq!(t[..3], ["Nova tarefa", "Ir para Hoje", "Preferências"]);
    assert_eq!(t.len(), 3 + 8, "up to 8 open tasks: {t:?}");
    assert!(
        !t.iter().any(|x| x.contains("antiga")),
        "no done or cancelled"
    );
    assert_eq!(h.find("cp-row-nova-keys").unwrap().text, "Ctrl N");
    assert_eq!(h.find("cp-more").unwrap().text, "e mais 1 tarefas");
    // Groups named for the reader only; the row is an option of a listbox.
    assert_eq!(h.a11y("cp-list").unwrap()["role"], "list-box");
    assert_eq!(h.a11y("cp-row-nova").unwrap()["role"], "list-box-option");
    // Narrow: W - 2·l (l = 14).
    let mut h = pal((400., 800.));
    open_palette(&mut h);
    eq(h.find("cp").unwrap().rect.w, 400. - 28.);
}

#[test]
fn palette_finds_revisao_without_accent_or_case() {
    let mut h = pal((1280., 800.));
    open_palette(&mut h);
    type_text(&mut h, "revisao");
    let t = titles(&h);
    assert!(
        t.contains(&"Revisão do contrato de suporte".to_owned()),
        "{t:?}"
    );
    assert!(
        t.contains(&"Revisão de acessos do time".to_owned()),
        "done shows: {t:?}"
    );
    assert!(
        t.contains(&"Revisão antiga do site".to_owned()),
        "cancelled shows"
    );
    assert!(
        !t.contains(&"Revisar textos do aplicativo".to_owned()),
        "{t:?}"
    );
    assert_eq!(h.find("cp-row-ALF-12-status").unwrap().text, "Feita");
    let id = h.find("cp-row-ALF-12-id").unwrap().rect;
    let st = h.find("cp-row-ALF-12-status").unwrap().rect;
    assert!(id.x + id.w <= st.x, "the id sits before the status");
    assert_eq!(h.state().sel, 0, "the selection starts over");
    // The hit is bold (600) over the title: the same title is wider than with no query.
    let bold = h.inspect("cp-row-ALF-18-title").unwrap().text_size.unwrap()[0];
    let mut plain = pal((1280., 800.));
    open_palette(&mut plain);
    plain.frame(0.);
    let regular = plain
        .inspect("cp-row-ALF-18-title")
        .unwrap()
        .text_size
        .unwrap()[0];
    assert!(
        bold > regular + 1.,
        "\"Revisão\" in bold: {bold} vs {regular}"
    );
    type_text(&mut h, "qwz");
    assert_eq!(
        h.find("cp-empty").unwrap().text,
        "Nada encontrado para “revisaoqwz”."
    );
    assert!(titles(&h).is_empty());
}

#[test]
fn palette_arrows_stop_enter_hover_and_announced_row_agree() {
    let mut h = pal((1280., 800.));
    open_palette(&mut h);
    let announced = |h: &Harness<Pal>| {
        let input = h
            .all()
            .into_iter()
            .find(|f| f.focused)
            .expect("the field keeps focus");
        h.a11y(&input.key).unwrap()["activeDescendant"]
            .as_str()
            .unwrap_or_default()
            .to_owned()
    };
    let sel_row = |h: &Harness<Pal>| -> String {
        let ids: Vec<&str> = ["nova", "hoje", "prefs"]
            .into_iter()
            .chain(TASKS.iter().filter(|t| t.2 < 3).map(|t| t.0))
            .collect();
        format!("cp-row-{}", ids[h.state().sel])
    };
    assert_eq!(h.state().sel, 0);
    assert!(announced(&h).ends_with(&sel_row(&h)), "{}", announced(&h));
    h.key(Key::Up);
    h.frame(0.);
    assert_eq!(h.state().sel, 0, "Up stops at the first row");
    h.key(Key::Down);
    h.frame(0.);
    h.key(Key::Down);
    h.frame(0.);
    assert_eq!(h.state().sel, 2);
    assert!(announced(&h).ends_with(&sel_row(&h)), "announced = chosen");
    assert!(
        h.find("cp-row-prefs-bar").is_none(),
        "the chosen row has no bar"
    );
    assert!(h.find("cp-row-nova-bar").is_none());
    for _ in 0..20 {
        h.key(Key::Down);
        h.frame(0.);
    }
    assert_eq!(h.state().sel, 10, "Down stops at the last row");
    h.hover("cp-row-hoje");
    assert_eq!(h.state().sel, 1, "the pointer chooses");
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(
        h.state().picked,
        ["Ir para Hoje"],
        "Enter opens the chosen row"
    );
    h.frame(0.);
    assert!(h.find("cp").is_none(), "the app closed it");
    assert_eq!(
        focused(&h).as_deref(),
        Some("open-palette"),
        "a pick the app closes on hands focus back to the opener"
    );
    // A click opens the row under it.
    open_palette(&mut h);
    h.press("cp-row-ALF-16");
    assert_eq!(h.state().picked, ["Ir para Hoje", "ALF-16"]);
}

#[test]
fn palette_esc_closes_and_focus_returns() {
    let mut h = pal((1280., 800.));
    h.update(|_, tx| tx.focus("open-palette"));
    h.frame(0.);
    // The app shell's Ctrl K opens it.
    h.update(|s, _| s.open = true);
    h.frame(0.);
    h.frame(1.);
    assert!(h.find("cp").is_some(), "opened from the keyboard");
    h.key(Key::Tab);
    h.frame(0.);
    let f = focused(&h).unwrap_or_default();
    assert!(!f.starts_with("open-palette"), "Tab stays in: {f}");
    h.key(Key::Escape);
    h.frame(0.);
    h.frame(1.);
    assert!(h.find("cp").is_none());
    assert_eq!(
        focused(&h).as_deref(),
        Some("open-palette"),
        "back to the opener"
    );
    // The scrim closes too.
    open_palette(&mut h);
    h.press_at(640., 780.);
    h.frame(0.);
    h.frame(1.);
    assert!(h.find("cp").is_none(), "the scrim closes");
    assert_eq!(focused(&h).as_deref(), Some("open-palette"));
    // Opened by the shell's Ctrl K with nothing focused: a pick the app closes on still hands
    // focus to the opener, not to nothing.
    let mut h = pal((1280., 800.));
    h.update(|s, _| s.open = true);
    h.frame(0.);
    h.frame(1.);
    h.key(Key::Enter);
    h.frame(0.);
    h.frame(1.);
    assert_eq!(h.state().picked, ["Nova tarefa"]);
    assert_eq!(focused(&h).as_deref(), Some("open-palette"));
}

#[test]
fn palette_look_and_reduced_motion() {
    let q = Theme::new(false, Accent::Blue).tone();
    let mut h = pal((1280., 800.));
    open_palette(&mut h);
    let p = h.inspect("cp").unwrap();
    assert_eq!(p.fill, colour(q.menu), "solid menu, no glass");
    assert_eq!(p.backdrop_blur, 0.);
    eq(p.radius, tok::RADIUS.field);
    assert_eq!(h.inspect("cp-scrim").unwrap().fill, colour(q.scrim_dialog));
    let row = h.inspect("cp-row-nova").unwrap();
    assert_eq!(row.fill, colour(q.card), "the chosen row on card");
    eq(row.radius, tok::RADIUS.row);
    assert!(h.find("cp-row-nova-bar").is_none());
    let st = h.inspect("cp-row-ALF-16-status").unwrap();
    assert_eq!(st.text_color, Some(colour(q.on_accent)));
    assert_eq!(st.text_style.unwrap().weight, 700.);
    let input = h.inspect("cp-field").unwrap();
    eq(
        input.rect[3],
        tok::TYPE.palette_input.line + 2. * tok::SPACE.l,
    );
    // Reduced motion: whole on its first frame.
    let mut h = pal((1280., 800.));
    h.reduced_motion(true);
    h.press("open-palette");
    let p = h.inspect("cp").unwrap();
    assert!((p.scale - 1.).abs() < 1e-3 && (p.opacity - 1.).abs() < 1e-3);
    eq(p.rect[1] + p.rect[3] / 2., 400.);
}

// ---- Banner ----

fn show(h: &mut Harness<Pal>, item: &'static str) {
    h.update(|s, tx| {
        let now = tx.clock();
        if item.starts_with("erro") {
            s.feed.error(item, now);
        } else {
            s.feed.activity(item, now);
        }
    });
    h.frame(0.);
}
fn banner_text(h: &Harness<Pal>) -> Option<String> {
    h.all()
        .into_iter()
        .find(|f| f.key.starts_with("bn-") && f.key.ends_with("-text"))
        .map(|f| f.text)
}

#[test]
fn banner_new_replaces_old_and_restarts_time() {
    let mut h = pal((1280., 800.));
    show(&mut h, "moveu ALF-15");
    h.frame(0.5);
    let b = h.find("bn-1").unwrap().rect;
    eq(b.w, tok::SIZE.banner);
    eq(b.y, tok::SIZE.banner_inset);
    eq(b.x + b.w / 2., 640.);
    assert!(h.find("bn-1-more").is_none());
    h.frame(2.);
    show(&mut h, "comentou em ALF-17");
    h.frame(0.5);
    assert_eq!(banner_text(&h).as_deref(), Some("comentou em ALF-17"));
    assert_eq!(h.find("bn-2-more").unwrap().text, "+1");
    assert!(h.find("bn-1").is_none(), "one at a time");
    h.frame(BANNER_LIFE - 0.7);
    assert!(
        h.find("bn-2").is_some(),
        "the time started over with the new one"
    );
    h.frame(0.5);
    h.frame(0.5);
    assert!(banner_text(&h).is_none(), "gone after 3.8 s");
    // Narrow: min(330, W - 32).
    let mut h = pal((300., 600.));
    show(&mut h, "moveu ALF-15");
    h.frame(0.5);
    eq(h.find("bn-1").unwrap().rect.w, 300. - 32.);
    let a = h.a11y("bn-1").unwrap();
    assert_eq!(a["role"], "status", "{a}");
}

#[test]
fn banner_hidden_under_palette() {
    let mut h = pal((1280., 800.));
    show(&mut h, "moveu ALF-15");
    assert!(banner_text(&h).is_some());
    open_palette(&mut h);
    assert!(
        banner_text(&h).is_none(),
        "hidden while the palette is open"
    );
    h.key(Key::Escape);
    h.frame(0.);
    h.frame(0.5);
    assert!(banner_text(&h).is_some(), "back with time left");
}

#[test]
fn error_banner_stays_past_3_8_s_and_shows_more() {
    let q = Theme::new(false, Accent::Blue).tone();
    let mut h = pal((1280., 800.));
    show(&mut h, "erro: a coluna não aceitou");
    h.frame(BANNER_LIFE + 5.);
    h.frame(30.);
    assert_eq!(
        banner_text(&h).as_deref(),
        Some("erro: a coluna não aceitou"),
        "stays"
    );
    assert_eq!(
        h.inspect("bn-1-title").unwrap().text_color,
        Some(colour(q.red_text))
    );
    assert_eq!(h.a11y("bn-1").unwrap()["role"], "alert");
    show(&mut h, "erro: agendamento");
    h.frame(1.);
    assert_eq!(h.find("bn-2-more").unwrap().text, "+1 erro");
    assert_eq!(h.inspect("bn-2-more").unwrap().fill, colour(q.red));
    show(&mut h, "moveu ALF-15");
    assert_eq!(
        banner_text(&h).as_deref(),
        Some("erro: agendamento"),
        "activity does not take it"
    );
    // Acting brings the one before back; the X takes the last.
    h.press("bn-2-action");
    h.frame(0.5);
    assert_eq!(h.state().acted, ["erro: agendamento"]);
    assert_eq!(
        banner_text(&h).as_deref(),
        Some("erro: a coluna não aceitou")
    );
    assert!(h.find("bn-1-more").is_none());
    h.press("bn-1-close");
    h.frame(0.5);
    assert!(banner_text(&h).is_none());
}

#[test]
fn banner_press_calls_on_press_and_keys_reach_it() {
    let mut h = pal((1280., 800.));
    show(&mut h, "moveu ALF-15");
    h.frame(0.5);
    assert_eq!(
        h.find("bn-1-main").unwrap().label,
        "Abrir ALF-15: moveu ALF-15"
    );
    // Focus inside holds the time.
    h.update(|_, tx| tx.focus("bn-1-main"));
    h.frame(0.);
    h.key(Key::Tab);
    h.key(Key::Tab);
    h.frame(0.);
    h.update(|_, tx| tx.focus("bn-1-main"));
    h.frame(0.);
    h.frame(BANNER_LIFE + 1.);
    assert!(h.find("bn-1").is_some(), "held while focus is inside");
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().pressed, ["moveu ALF-15"]);
    let mut h = pal((1280., 800.));
    show(&mut h, "moveu ALF-15");
    h.frame(0.5);
    h.press("bn-1-main");
    assert_eq!(h.state().pressed, ["moveu ALF-15"], "by pointer");
}

#[test]
fn banner_glass_opaque_without_blur_and_reduced_motion() {
    let q = Theme::new(false, Accent::Blue).tone();
    let mut h = pal((1280., 800.));
    show(&mut h, "moveu ALF-15");
    h.frame(0.05);
    let mid = h.find("bn-1").unwrap().rect;
    assert!(
        mid.y < tok::SIZE.banner_inset - 5.,
        "comes down from the top: {mid:?}"
    );
    h.frame(1.);
    let b = h.inspect("bn-1").unwrap();
    assert_eq!(b.backdrop_blur, 30., "glass blurs 30 (v5:988)");
    assert_eq!(b.fill, colour(q.glass));
    eq(b.radius, tok::RADIUS.control);
    // No transparency effects: Rune drops the blur, the glass turns opaque (C6).
    h.reduced_transparency(true);
    h.update(|s, _| s.reduced_transparency = true);
    h.frame(0.);
    h.frame(1.);
    let b = h.inspect("bn-1").unwrap();
    let tok::Rgba(r, g, bl, _) = q.glass;
    assert_eq!(b.fill, colour(tok::Rgba(r, g, bl, 255)));
    // Reduced motion: in place at once.
    let mut h = pal((1280., 800.));
    h.reduced_motion(true);
    show(&mut h, "moveu ALF-15");
    eq(h.find("bn-1").unwrap().rect.y, tok::SIZE.banner_inset);
}

/// C6: text over the opaque glass keeps 4.5:1 in both modes, with every accent; the count ink too.
#[test]
fn banner_text_contrast_over_opaque_glass() {
    fn lum(tok::Rgba(r, g, b, _): tok::Rgba) -> f64 {
        let c = |v: u8| {
            let v = f64::from(v) / 255.;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * c(r) + 0.7152 * c(g) + 0.0722 * c(b)
    }
    fn ratio(a: tok::Rgba, b: tok::Rgba) -> f64 {
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }
    for dark in [false, true] {
        for a in [
            Accent::Blue,
            Accent::Indigo,
            Accent::Ember,
            Accent::Forest,
            Accent::SyncLabs,
        ] {
            let q = Theme::new(dark, a).tone();
            let tok::Rgba(r, g, b, _) = q.glass;
            let glass = tok::Rgba(r, g, b, 255);
            for (name, ink) in [
                ("text", q.text),
                ("text2", q.text2),
                ("red_text", q.red_text),
                ("accent_text", q.accent_text),
            ] {
                let c = ratio(ink, glass);
                assert!(
                    c >= 4.5,
                    "{name} over opaque glass, dark={dark} {a:?}: {c:.2}"
                );
            }
            assert!(ratio(q.on_status, q.red) >= 4.5, "+N erro, dark={dark}");
        }
    }
}
