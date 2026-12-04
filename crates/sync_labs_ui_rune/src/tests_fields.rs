//! L8: ChipMenu (R3 option 2), TextField (R3 option 1) and EditableText (R3 option 3).
use super::*;
use crate::testing::{Harness, Key};
use rune as r;
use std::f32::consts::PI;
use sync_labs_ui_core::autosave::{Autosave, Draft};
use sync_labs_ui_core::one_open::OneOpen;
use sync_labs_ui_core::submit::Submit;
use sync_labs_ui_tokens as tok;

fn eq(a: f32, b: f32) {
    assert!((a - b).abs() <= 0.5, "{a} != {b}")
}
fn theme(cx: &Ctx) -> Theme {
    Theme::new(cx.system_dark, Accent::Blue)
}
fn tone() -> &'static Tone {
    Theme::new(false, Accent::Blue).tone()
}
/// The focused element's key, for messages.
fn focus<S>(h: &Harness<S>) -> String {
    h.all()
        .into_iter()
        .filter(|e| e.focused)
        .map(|e| format!("{} visible={}", e.key, e.focus_visible))
        .collect::<Vec<_>>()
        .join(", ")
}
fn ceq(got: r::Color, want: tok::Rgba, what: &str) {
    let w = crate::theme::colour(want);
    let close = [(got.r, w.r), (got.g, w.g), (got.b, w.b), (got.a, w.a)]
        .iter()
        .all(|(a, b)| (a - b).abs() <= 0.002);
    assert!(close, "{what}: {got:?} != {w:?}");
}

// ---------------------------------------------------------------- ChipMenu

#[derive(Default)]
struct Chips {
    open: OneOpen<&'static str>,
    cur_a: Option<usize>,
    cur_b: Option<usize>,
    picks: Vec<(&'static str, usize)>,
    closes: u32,
}
fn chips_view(s: &Chips, cx: &Ctx) -> Node {
    let t = theme(cx);
    let mut layer = Vec::new();
    let mut chip = |key: &'static str, label: &str, items: &[&str], cur: Option<usize>| {
        ChipMenu::new(key, label, items)
            .current(cur)
            .open(s.open.is_open(&key))
            .on_toggle(move |s: &mut Chips, _| s.open.toggle(key))
            .on_pick(move |s: &mut Chips, i, _| {
                s.picks.push((key, i));
                if key == "cm-a" {
                    s.cur_a = Some(i)
                } else {
                    s.cur_b = Some(i)
                }
                s.open.close()
            })
            .on_close(|s: &mut Chips, _| {
                s.closes += 1;
                s.open.close()
            })
            .build(&t, &mut layer)
    };
    let a = chip(
        "cm-a",
        "Prioridade",
        &["Normal", "Alta", "Urgente"],
        s.cur_a,
    );
    let b = chip(
        "cm-b",
        "Projeto",
        &["Org Alfa", "Org Beta", "Org Gama"],
        s.cur_b,
    );
    root(
        row().gap(8.).pad(20.).align(Align::Start).child(a).child(b),
        layer,
    )
}
fn chips() -> Harness<Chips> {
    Harness::new(
        Chips {
            cur_a: Some(0),
            cur_b: Some(0),
            ..Chips::default()
        },
        chips_view,
        (900., 700.),
        false,
    )
}

/// m.1
#[test]
fn chip_menu_one_open_and_picks() {
    let mut h = chips();
    let q = tone();
    // 1. Chip: two 21 pt lines, 1 pt gap, 8 pt padding and 1 pt border.
    let chip = h.inspect("cm-a").unwrap();
    eq(h.find("cm-a").unwrap().rect.h, 61.);
    eq(chip.radius, tok::RADIUS.control);
    ceq(chip.fill, q.card, "chip fill");
    ceq(
        chip.border_color.expect("chip border"),
        q.text2,
        "chip border",
    );
    assert_eq!(h.find("cm-a").unwrap().role, "button");
    assert_eq!(chip.expanded, Some(false));
    assert!(h.find("cm-a-menu").is_none());

    // 2. Opening focuses the checked row.
    h.press("cm-a");
    assert!(h.find("cm-a-menu").is_some(), "menu open");
    assert_eq!(h.inspect("cm-a").unwrap().expanded, Some(true));
    assert!(
        h.find("cm-a-item-0").unwrap().focused,
        "checked row focused"
    );

    // 3. Arrow turns, menu pops in (opacity 0 -> 1, scale .98 -> 1).
    h.frame(0.05);
    let turn = h.rotation("cm-a-arrow");
    assert!(turn > 0.1 && turn < PI - 0.1, "arrow mid-turn {turn}");
    let menu = h.inspect("cm-a-menu").unwrap();
    assert!(
        menu.opacity > 0. && menu.opacity < 1.,
        "pop opacity {}",
        menu.opacity
    );
    assert!(
        menu.scale > 0.98 && menu.scale < 1.,
        "pop scale {}",
        menu.scale
    );
    h.frame(1.);
    assert!((h.rotation("cm-a-arrow") - PI).abs() < 0.01);
    let menu = h.inspect("cm-a-menu").unwrap();
    eq(menu.opacity, 1.);
    assert!((menu.scale - 1.).abs() < 1e-3);

    // 4. Rows: 8+21+8+1 with the separator, 230 - 2 x 8 wide, radio role.
    for i in 0..3 {
        let row = h.find(&format!("cm-a-item-{i}")).unwrap();
        eq(row.rect.h, 38.);
        eq(row.rect.w, 214.);
        assert_eq!(row.role, "menuitemradio");
        let weight = h
            .inspect(&format!("cm-a-item-{i}-label"))
            .unwrap()
            .text_style
            .unwrap()
            .weight;
        let mark = h.find(&format!("cm-a-item-{i}-mark"));
        if i == 0 {
            eq(weight, 600.);
            assert!(mark.is_some(), "checked row has the check");
        } else {
            eq(weight, 400.);
            assert!(mark.is_none(), "row {i} has no check");
        }
    }

    // 5. Pressing B with A open closes A and opens B in one press.
    h.press("cm-b");
    assert!(h.find("cm-a-menu").is_none(), "A closed");
    assert!(h.find("cm-b-menu").is_some(), "B open");
    assert!(
        h.find("cm-b-item-0").unwrap().focused,
        "focus on {}",
        focus(&h)
    );

    // 6. Arrows move inside the menu, wrapping, without picking.
    h.key(Key::Down);
    h.frame(0.);
    assert!(
        h.find("cm-b-item-1").unwrap().focused,
        "focus on {}",
        focus(&h)
    );
    assert!(h.state().picks.is_empty());
    h.key(Key::Up);
    h.frame(0.);
    h.key(Key::Up);
    h.frame(0.);
    assert!(
        h.find("cm-b-item-2").unwrap().focused,
        "Up wraps; focus on {}",
        focus(&h)
    );

    // 7. Return picks, closes and gives focus back to the chip.
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().picks, [("cm-b", 2)]);
    assert!(h.find("cm-b-menu").is_none());
    assert!(h.find("cm-b").unwrap().focused, "focus back on the chip");
    // Space picks too (an HTML button row).
    h.key(Key::Space);
    h.frame(0.);
    assert!(h.find("cm-b-menu").is_some(), "Space opens");
    h.key(Key::Space);
    h.frame(0.);
    assert_eq!(h.state().picks.last(), Some(&("cm-b", 2)));
    assert!(h.find("cm-b-menu").is_none());

    // 8. Escape closes and gives focus back.
    h.press("cm-a");
    h.key(Key::Escape);
    h.frame(0.);
    assert!(h.state().closes >= 1);
    assert!(h.find("cm-a-menu").is_none());
    assert!(h.find("cm-a").unwrap().focused, "focus back after Escape");

    // 9. A press outside closes; the chip itself toggles.
    h.press("cm-a");
    assert!(h.find("cm-a-menu").is_some());
    h.press_at(880., 680.);
    h.frame(0.);
    assert!(h.find("cm-a-menu").is_none(), "outside press closes");
    h.press("cm-a");
    h.press("cm-a");
    h.frame(0.);
    assert!(
        h.find("cm-a-menu").is_none(),
        "second press on the chip closes"
    );

    // 10. Reduced motion: turned and opaque on the first frame.
    h.reduced_motion(true);
    h.press("cm-a");
    assert!((h.rotation("cm-a-arrow") - PI).abs() < 0.01);
    eq(h.inspect("cm-a-menu").unwrap().opacity, 1.);
}

/// m.1b: a menu the app opens without a press (a restored screen, the showcase) holds focus
/// too, so Escape and a press outside close it.
#[test]
fn chip_menu_opened_by_app_takes_focus() {
    let mut h = chips();
    h.update(|s, _| s.open.toggle("cm-a"));
    h.frame(0.);
    h.frame(0.);
    assert!(
        h.find("cm-a-item-0").unwrap().focused,
        "open menu holds focus"
    );
    h.key(Key::Escape);
    h.frame(0.);
    assert!(h.find("cm-a-menu").is_none(), "Escape closes it");
    // The first Return already picks (Rune rows ignore it while their highlight is unseen).
    h.update(|s, _| s.open.toggle("cm-a"));
    h.frame(0.);
    h.frame(0.);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().picks, [("cm-a", 0)]);
    h.update(|s, _| s.open.toggle("cm-b"));
    h.frame(0.);
    h.frame(0.);
    h.press_at(880., 680.);
    h.frame(0.);
    assert!(h.find("cm-b-menu").is_none(), "outside press closes it");
}

#[test]
fn v2_chip_menu_invalid_selection_and_empty_do_not_focus_missing_rows() {
    let mut h = Harness::new(
        true,
        |open, cx| {
            let t = theme(cx);
            let mut layer = Vec::new();
            let chip = ChipMenu::new("valid", "Filtro", &["A", "B"])
                .current(Some(999))
                .open(*open)
                .on_toggle(|s: &mut bool, _| *s = !*s)
                .on_close(|s: &mut bool, _| *s = false)
                .build(&t, &mut layer);
            let empty = ChipMenu::new::<&str>("empty", "Vazio", &[])
                .current(Some(0))
                .open(true)
                .on_toggle(|s: &mut bool, _| *s = !*s)
                .build(&t, &mut layer);
            root(col().gap(8.).pad(12.).child(chip).child(empty), layer)
        },
        (360., 200.),
        false,
    );
    h.frame(0.01);
    assert!(h.find("valid-item-0").unwrap().focused);
    assert_eq!(h.a11y("valid").unwrap()["value"], "Sem seleção");
    assert!(h.find("empty-menu").is_none());
    assert!(!h.inspect("empty").unwrap().focusable);
    h.key(Key::Escape);
    h.frame(0.01);
    assert!(!*h.state());
    assert!(h.find("valid").unwrap().focused);
    h.press("empty");
    assert!(!*h.state());
}

#[test]
fn v2_text_field_retry_is_named_and_not_available_during_pending() {
    struct State {
        edit: TextEdit,
        pending: bool,
        retries: u32,
    }
    let mut h = Harness::new(
        State {
            edit: TextEdit::new("Olá"),
            pending: false,
            retries: 0,
        },
        |s, cx| {
            let mut field = TextField::new("retry-field", &s.edit, s.pending)
                .label("Mensagem")
                .on_edit(|s: &mut State| &mut s.edit)
                .sending("Enviando…");
            if !s.pending {
                field = field.error("Falha no envio").on_retry(|s: &mut State, _| {
                    s.retries += 1;
                    s.pending = true;
                });
            }
            field.build(&theme(cx))
        },
        (360., 180.),
        false,
    );
    assert_eq!(h.a11y("retry-field-error").unwrap()["role"], "alert");
    assert_eq!(
        h.a11y("retry-field-retry").unwrap()["name"],
        "Tentar novamente"
    );
    h.press("retry-field-retry");
    assert_eq!(h.state().retries, 1);
    assert_eq!(h.state().edit.text(), "Olá");
    assert!(h.find("retry-field-retry").is_none());
    assert!(h.find("retry-field-sending").is_some());
}

#[test]
fn v2_editable_text_error_and_pending_belong_to_each_key() {
    struct State {
        title: TextEdit,
        description: TextEdit,
        retry: bool,
    }
    let mut h = Harness::new(
        State {
            title: TextEdit::new("Título"),
            description: TextEdit::new("Descrição"),
            retry: false,
        },
        |s, cx| {
            let t = theme(cx);
            let mut title = EditableText::new("title", "title", &s.title).label("Título");
            if s.retry {
                title = title.pending(true);
            } else {
                title = title
                    .error("Não foi salvo")
                    .on_retry(|s: &mut State, _| s.retry = true);
            }
            col().gap(8.).child(title.build(&t)).child(
                EditableText::new("description", "description", &s.description)
                    .label("Descrição")
                    .multiline()
                    .build(&t),
            )
        },
        (360., 240.),
        false,
    );
    assert_eq!(h.a11y("title-error").unwrap()["role"], "alert");
    assert!(h.find("description-error").is_none());
    h.press("title-retry");
    assert!(h.state().retry);
    assert!(h.find("title-pending").is_some());
    assert!(h.find("title-retry").is_none() && h.find("description-pending").is_none());
    assert_eq!(h.state().description.text(), "Descrição");
}

// ---------------------------------------------------------------- TextField

#[derive(Default)]
struct Tf {
    edit: TextEdit,
    submit: Submit,
    sent: Vec<String>,
}
fn send(s: &mut Tf, _: &mut Tx<'_>) {
    s.submit.text = s.edit.text().into();
    if let Some(t) = s.submit.submit() {
        s.sent.push(t)
    }
}
fn field(s: &Tf) -> TextField {
    TextField::new("tf", &s.edit, s.submit.locked())
        .icon(&icons::MAIS)
        .placeholder("Ex.: revisar relatório")
        .sending("Enviando…")
        .on_edit(|s: &mut Tf| &mut s.edit)
        .on_submit(send)
}
fn one_line(s: &Tf, cx: &Ctx) -> Node {
    col().w(420.).pad(20.).child(field(s).build(&theme(cx)))
}
fn several(s: &Tf, cx: &Ctx) -> Node {
    col()
        .w(420.)
        .pad(20.)
        .child(field(s).multiline().rows(1, 6).build(&theme(cx)))
}

/// f.1
#[test]
fn text_field_submits_and_locks() {
    let mut h = Harness::new(Tf::default(), one_line, (900., 700.), false);
    let q = tone();
    let tf = h.find("tf").unwrap().rect;
    eq(tf.h, 37.);
    let wrap = h.inspect("tf").unwrap();
    eq(wrap.radius, tok::RADIUS.field);
    ceq(wrap.fill, q.fill, "field fill");
    let icon = h.find("tf-icon").expect("icon").rect;
    eq(icon.w, 16.);
    eq(icon.h, 16.);
    eq(icon.x, tf.x + 10.);
    eq(icon.y, tf.y + 10.);
    let editor = h.find("tf-input").unwrap().rect;
    eq(editor.x, icon.x + icon.w + tok::SPACE.s);
    eq(editor.h, tok::TYPE.body.line);

    // Empty: Return sends nothing.
    h.press("tf");
    h.key(Key::Enter);
    h.frame(0.);
    assert!(h.state().sent.is_empty());

    // Return sends and locks: "Enviando…", typing refused, no second send. The 65% is
    // `ElementInfo::layer_opacity` (docs/rune.md falta 14, closed in Rune #2569).
    h.paste("Revisar relatório");
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().sent, ["Revisar relatório"]);
    assert_eq!(h.find("tf-sending").expect("sending").text, "Enviando…");
    assert!((h.inspect("tf").unwrap().layer_opacity - 0.65).abs() < 0.01);
    h.paste("x");
    h.frame(0.);
    assert_eq!(h.state().edit.text(), "Revisar relatório");
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().sent.len(), 1);

    // Failure unlocks and keeps the text; success clears it.
    h.update(|s, _| s.submit.failed());
    h.frame(0.);
    assert!(h.find("tf-sending").is_none());
    assert_eq!(h.state().edit.text(), "Revisar relatório");
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().sent.len(), 2);
    h.update(|s, _| {
        s.submit.done();
        if s.submit.text.is_empty() {
            s.edit.clear()
        }
    });
    h.frame(0.);
    assert_eq!(h.state().edit.text(), "");
    assert!(h.find("tf-sending").is_none());
    h.paste("y");
    h.frame(0.);
    assert_eq!(
        h.state().edit.text(),
        "y",
        "unlocked field takes typing again"
    );
}

#[test]
fn v2_text_field_one_line_editors_have_independent_keys_and_accessible_values() {
    struct State {
        a: TextEdit,
        b: TextEdit,
    }
    let mut h = Harness::new(
        State {
            a: TextEdit::new("A"),
            b: TextEdit::new("B"),
        },
        |s, cx| {
            let t = theme(cx);
            col()
                .w(320.)
                .gap(8.)
                .child(
                    TextField::new("a", &s.a, false)
                        .label("Primeiro")
                        .on_edit(|s: &mut State| &mut s.a)
                        .build(&t),
                )
                .child(
                    TextField::new("b", &s.b, false)
                        .label("Segundo")
                        .on_edit(|s: &mut State| &mut s.b)
                        .build(&t),
                )
        },
        (360., 200.),
        false,
    );
    for (key, name, value) in [("a-input", "Primeiro", "A"), ("b-input", "Segundo", "B")] {
        let node = h.a11y(key).unwrap();
        assert_eq!(node["role"], "text-input");
        assert_eq!(node["name"], name);
        assert_eq!(node["value"], value);
        for action in ["focus", "set-value"] {
            assert!(
                node["actions"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|a| a == action)
            );
        }
    }
    h.press("a-input");
    h.key(Key::End);
    h.paste("1");
    h.frame(0.);
    h.press("b-input");
    h.key(Key::End);
    h.paste("2");
    h.frame(0.);
    assert_eq!(h.state().a.text(), "A1");
    assert_eq!(h.state().b.text(), "B2");
    assert_eq!(h.a11y("a-input").unwrap()["value"], "A1");
    assert_eq!(h.a11y("b-input").unwrap()["value"], "B2");
}

/// f.1b
#[test]
fn text_field_multiline_enter_sends_shift_enter_breaks() {
    let mut h = Harness::new(Tf::default(), several, (900., 700.), false);
    eq(h.find("tf").unwrap().rect.h, 37.);
    eq(h.find("tf-rows").unwrap().rect.h, 21.);
    h.press("tf");
    let ten = (1..=10)
        .map(|i| format!("Linha {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    h.paste(&ten);
    h.frame(0.);
    h.frame(1.);
    eq(h.find("tf-rows").unwrap().rect.h, 126.);
    eq(h.find("tf").unwrap().rect.h, 142.);
    h.key(Key::ShiftEnter);
    h.frame(0.);
    assert_eq!(h.state().edit.text().matches('\n').count(), 10);
    assert!(h.state().sent.is_empty());
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().sent.len(), 1);
    assert!(h.state().submit.locked());
    assert!(h.find("tf-sending").is_some());
}

// ---------------------------------------------------------------- EditableText

#[derive(Default)]
struct Et {
    edit: TextEdit,
    drafts: Autosave<u32>,
    outbox: Vec<(u32, String)>,
    now: f64,
    multiline: bool,
    rows: bool,
}
fn et_state(structured: bool) -> Et {
    let mut s = Et::default();
    let mut d = Draft::new(structured);
    d.load(String::new());
    s.drafts.drafts.insert(1, d);
    s
}
fn tick(s: &mut Et, now: f64, _: &mut Tx<'_>) -> bool {
    s.now = now;
    s.outbox.extend(s.drafts.tick_all(now));
    true
}
fn et_view(s: &Et, cx: &Ctx) -> Node {
    let visible = s.drafts.drafts[&1].saved_visible(s.now);
    let mut e = EditableText::new("et", 1u32, &s.edit).label("Título");
    if s.multiline {
        e = e.multiline();
    }
    if s.rows {
        e = e.rows(2, 12);
    }
    col().w(420.).pad(20.).child(
        e.saved("Salvo", visible)
            .bind(
                |s: &mut Et| &mut s.edit,
                |s| &mut s.drafts,
                |s| &mut s.outbox,
            )
            .build(&theme(cx)),
    )
}
fn et(s: Et) -> Harness<Et> {
    Harness::new(s, et_view, (900., 700.), false).with_poll(tick)
}

/// e.1
#[test]
fn editable_text_sends_0_8_s_after_last_key() {
    let mut h = et(et_state(false));
    let q = tone();
    let field = h.find("et").unwrap();
    assert_eq!(field.role, "textbox");
    assert_eq!(field.label, "Título");
    let label = h.inspect("et-label").expect("visible label");
    assert_eq!(label.text.as_deref(), Some("Título"));
    ceq(label.text_color.unwrap(), q.text2, "label colour");
    let style = label.text_style.unwrap();
    eq(style.size, 12.);
    eq(style.line_height, 21.);
    let line = h.inspect("et-field").unwrap();
    assert_eq!(line.border_color, Some(r::Color::TRANSPARENT));
    let input = h.inspect("et").unwrap();
    eq(
        input.rect[0] - line.rect[0] + input.inset[0],
        1. + tok::SPACE.xxs + tok::SPACE.s,
    );
    eq(
        input.rect[1] - line.rect[1] + input.inset[1],
        1. + tok::SPACE.xxs + tok::SPACE.xs,
    );

    h.press("et");
    h.frame(0.);
    let line = h.inspect("et-field").unwrap();
    ceq(
        line.border_color.expect("line"),
        q.accent_text,
        "focused line",
    );
    let input = h.inspect("et").unwrap();
    eq(
        input.rect[0] - line.rect[0] + input.inset[0],
        1. + tok::SPACE.xxs + tok::SPACE.s,
    );
    eq(
        input.rect[1] - line.rect[1] + input.inset[1],
        1. + tok::SPACE.xxs + tok::SPACE.xs,
    );

    // A paste lands on the next frame; the debounce counts from there.
    h.paste("Novo título");
    h.frame(0.);
    h.frame(0.79);
    assert!(h.state().outbox.is_empty(), "{:?}", h.state().outbox);
    h.frame(0.02);
    assert_eq!(h.state().outbox, [(1, "Novo título".to_owned())]);
}

/// e.1b
#[test]
fn editable_text_rows_grow_between_min_and_max() {
    let mut h = et(Et {
        multiline: true,
        rows: true,
        ..et_state(false)
    });
    eq(h.find("et-rows").unwrap().rect.h, 42.);
    let twenty = (1..=20)
        .map(|i| format!("Linha {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    h.update(|s, _| s.edit.set_text(&twenty));
    h.frame(0.);
    h.frame(1.);
    eq(h.find("et-rows").unwrap().rect.h, 252.);

    let h = et(Et {
        rows: true,
        ..et_state(false)
    });
    eq(h.find("et").unwrap().rect.h, 21.);
    assert!(h.find("et-rows").is_none());
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Campo {
    Titulo,
    Descricao,
}
#[derive(Default)]
struct Two {
    titulo: TextEdit,
    descricao: TextEdit,
    drafts: Autosave<(u32, Campo)>,
    outbox: Vec<((u32, Campo), String)>,
}
fn two_view(s: &Two, cx: &Ctx) -> Node {
    let t = theme(cx);
    let one = |c: Campo, edit: &TextEdit| {
        let e = EditableText::new(format!("t7-{c:?}"), (7, c), edit).label(format!("{c:?}"));
        match c {
            Campo::Titulo => e.bind(
                |s: &mut Two| &mut s.titulo,
                |s| &mut s.drafts,
                |s| &mut s.outbox,
            ),
            Campo::Descricao => e.bind(
                |s: &mut Two| &mut s.descricao,
                |s| &mut s.drafts,
                |s| &mut s.outbox,
            ),
        }
        .build(&t)
    };
    col()
        .w(420.)
        .pad(20.)
        .gap(12.)
        .child(one(Campo::Titulo, &s.titulo))
        .child(one(Campo::Descricao, &s.descricao))
}

/// e.2
#[test]
fn editable_text_sends_on_leave() {
    let mut s = Two::default();
    for c in [Campo::Titulo, Campo::Descricao] {
        let mut d = Draft::new(false);
        d.load(String::new());
        s.drafts.drafts.insert((7, c), d);
    }
    let mut h = Harness::new(s, two_view, (900., 700.), false);
    h.press("t7-Titulo");
    h.paste("X");
    h.press("t7-Descricao");
    assert_eq!(h.state().outbox, [((7, Campo::Titulo), "X".to_owned())]);
}

#[test]
fn v2_editable_text_failure_does_not_retry_on_focus_loss() {
    let mut h = et(et_state(false));
    h.press("et");
    h.paste("preserved");
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().outbox.len(), 1);
    h.update(|s, _| s.drafts.drafts.get_mut(&1).unwrap().failed());
    h.press_at(880., 680.);
    h.frame(0.);
    assert_eq!(h.state().outbox.len(), 1);
    assert!(h.state().drafts.drafts[&1].retry_needed());
    h.press("et");
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(
        h.state().outbox,
        [(1, "preserved".into()), (1, "preserved".into())]
    );
}

/// e.3
#[test]
fn editable_text_enter_and_window_blur_send_now() {
    let mut h = et(et_state(false));
    h.press("et");
    h.paste("A");
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().outbox, [(1, "A".to_owned())]);
    h.update(|s, tx| s.drafts.drafts.get_mut(&1).unwrap().done(tx.clock()));
    h.paste("B");
    h.frame(0.);
    // Not queued: the window deactivates at once.
    h.window_focus(false);
    h.frame(0.);
    assert_eq!(h.state().outbox.last(), Some(&(1, "AB".to_owned())));

    let mut h = et(Et {
        multiline: true,
        ..et_state(false)
    });
    h.press("et");
    h.paste("A");
    h.key(Key::Enter);
    h.frame(0.);
    assert!(h.state().outbox.is_empty(), "Return breaks the line");
    assert_eq!(h.state().edit.text(), "A\n");
}

/// e.4
#[test]
fn saved_shows_for_1_5_s() {
    let mut h = et(et_state(false));
    let q = tone();
    h.press("et");
    h.paste("A");
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().outbox.len(), 1);
    assert!(h.find("et-saved").is_none());
    h.update(|s, tx| s.drafts.drafts.get_mut(&1).unwrap().done(tx.clock()));
    h.frame(0.);
    let saved = h.find("et-saved").expect("Salvo shown").rect;
    let words = h.inspect("et-saved-text").expect("Salvo text");
    assert_eq!(words.text.as_deref(), Some("Salvo"));
    assert!(words.rect[0] > saved.x, "check icon before the text");
    ceq(words.text_color.unwrap(), q.green_text, "Salvo colour");
    // Beside the label, on its line.
    let label = h.find("et-label").unwrap().rect;
    assert!(saved.x > label.x + label.w && (saved.y - label.y).abs() <= 3.);
    h.frame(0.05);
    let s = h.inspect("et-saved").unwrap();
    assert!(s.scale > 0.8 && s.scale < 1., "saved scale {}", s.scale);
    assert!(
        s.opacity > 0. && s.opacity < 1.,
        "saved opacity {}",
        s.opacity
    );
    h.frame(1.44);
    assert!(h.find("et-saved").is_some(), "still shown at 1.49 s");
    h.frame(0.02);
    assert!(h.find("et-saved").is_none(), "gone at 1.51 s");

    let mut h = et(et_state(false));
    h.reduced_motion(true);
    h.press("et");
    h.paste("A");
    h.key(Key::Enter);
    h.frame(0.);
    h.update(|s, tx| s.drafts.drafts.get_mut(&1).unwrap().done(tx.clock()));
    h.frame(0.);
    assert!((h.inspect("et-saved").unwrap().scale - 1.).abs() < 1e-3);
}

/// e.5
#[test]
fn structured_only_on_enter_or_leave() {
    let mut h = et(et_state(true));
    h.press("et");
    h.paste("ALFA-02");
    h.frame(0.85);
    assert!(h.state().outbox.is_empty(), "structured: no autosave");
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().outbox, [(1, "ALFA-02".to_owned())]);
    h.update(|s, tx| s.drafts.drafts.get_mut(&1).unwrap().done(tx.clock()));
    h.paste("X");
    h.press_at(880., 680.);
    assert_eq!(h.state().outbox.last(), Some(&(1, "ALFA-02X".to_owned())));
}

// ------------------------------------------------------- L8 review regressions

fn has_state(n: &serde_json::Value, state: &str) -> bool {
    n["states"]
        .as_array()
        .is_some_and(|a| a.iter().any(|x| x == state))
}

#[test]
fn chip_menu_press_on_padding_keeps_it_open() {
    let mut h = chips();
    h.press("cm-a");
    h.frame(1.);
    let m = h.find("cm-a-menu").unwrap().rect;
    h.press_at(m.x + 2., m.y + 2.);
    h.frame(0.);
    h.frame(0.);
    assert!(
        h.find("cm-a-menu").is_some(),
        "padding press closed the menu"
    );
    assert_eq!(h.state().closes, 0);
    assert!(
        h.find("cm-a-item-0").unwrap().focused,
        "padding press moved focus: {}",
        focus(&h)
    );
}

#[test]
fn chip_menu_tab_walks_rows_and_arrows_wrap() {
    let mut h = chips();
    h.press("cm-a");
    h.frame(1.);
    assert!(h.find("cm-a-item-0").unwrap().focused);
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("cm-a-item-1").unwrap().focused, "Tab: {}", focus(&h));
    assert!(h.find("cm-a-menu").is_some());
    h.key(Key::Down);
    h.key(Key::Down);
    h.frame(0.);
    assert!(
        h.find("cm-a-item-0").unwrap().focused,
        "Down wraps: {}",
        focus(&h)
    );
    h.key(Key::Up);
    h.frame(0.);
    assert!(
        h.find("cm-a-item-2").unwrap().focused,
        "Up wraps: {}",
        focus(&h)
    );
}

#[test]
fn chip_menu_a11y_popup_and_controls() {
    let mut h = chips();
    let chip = h.a11y("cm-a").expect("chip node");
    assert_eq!(chip["hasPopup"], "menu");
    assert!(chip["controls"].is_null(), "closed chip controls nothing");
    h.press("cm-a");
    h.frame(1.);
    assert_eq!(h.a11y("cm-a").unwrap()["controls"][0], "cm-a-menu");
}

#[test]
fn text_field_sending_is_a_polite_live_region() {
    let mut h = Harness::new(Tf::default(), one_line, (900., 700.), false);
    h.press("tf");
    h.paste("x");
    h.key(Key::Enter);
    h.frame(0.);
    let n = h.a11y("tf-sending").expect("sending node");
    assert!(has_state(&n, "live-polite"), "{n}");
}

#[test]
fn v2_text_field_pending_status_uses_primary_ink_under_locked_opacity() {
    for dark in [false, true] {
        for base in [ColorTheme::Standard, ColorTheme::SyncLabs] {
            let t = Theme::new(dark, Accent::Blue).with_color_theme(base);
            let h = Harness::new(
                (t, TextEdit::new("Texto")),
                |s, _| {
                    col().fill(s.0.tone().page).child(
                        TextField::new("pending", &s.1, true)
                            .label("Mensagem")
                            .sending("Enviando")
                            .build(&s.0),
                    )
                },
                (400., 160.),
                dark,
            );
            ceq(
                h.inspect("pending-sending").unwrap().text_color.unwrap(),
                t.tone().text,
                "pending status ink",
            );
            assert!((h.inspect("pending").unwrap().layer_opacity - 0.65).abs() < 0.01);
            assert!(has_state(
                &h.a11y("pending-sending").unwrap(),
                "live-polite"
            ));
        }
    }
}

#[test]
fn editable_text_saved_is_a_polite_live_region() {
    let mut h = et(et_state(false));
    h.press("et");
    h.paste("A");
    h.key(Key::Enter);
    h.frame(0.);
    h.update(|s, tx| s.drafts.drafts.get_mut(&1).unwrap().done(tx.clock()));
    h.frame(0.);
    let n = h.a11y("et-saved").expect("saved node");
    assert!(has_state(&n, "live-polite"), "{n}");
}

/// Rune reports no layer opacity (anomalyco/rune#2524): pin the value and that the lock passes it.
#[test]
fn text_field_lock_passes_65_percent_layer_opacity() {
    assert_eq!(crate::text_field::LOCKED_OPACITY, 0.65);
    let live = include_str!("text_field.rs")
        .lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .any(|l| l.contains("wrap.layer_opacity(LOCKED_OPACITY)"));
    assert!(
        live,
        "layer_opacity(LOCKED_OPACITY) missing or commented out"
    );
}
