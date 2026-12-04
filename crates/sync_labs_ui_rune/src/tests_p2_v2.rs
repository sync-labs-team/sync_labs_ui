use super::*;
use crate::testing::Harness;

fn theme(cx: &Ctx) -> Theme {
    Theme::new(cx.system_dark, Accent::Blue)
}

#[test]
fn v2_54_55_56_59_values_and_reduced_motion() {
    let mut h = Harness::new(
        (),
        |_, cx| {
            let t = theme(cx);
            col()
                .child(
                    CountUp::signed("signed", -42)
                        .shown_signed(-3)
                        .label("Saldo")
                        .reduced_motion(cx.reduced_motion)
                        .build(&t),
                )
                .child(CountUp::new("large", u64::MAX).build(&t))
                .child(
                    RollClock::elapsed("clock", 3600, ClockSize::Large, "Uma hora")
                        .reduced_motion(cx.reduced_motion)
                        .build(&t),
                )
                .child(Ring::new("almost", 0.999, RingSize::Small, "Quase").build(&t))
                .child(Ring::new("nan", f32::NAN, RingSize::Small, "Zero").build(&t))
                .child(ProgressBar::new("bar", 90, 10, BarSize::Card, "Itens").build(&t))
                .child(ProgressBar::new("empty", 2, 0, BarSize::Panel, "Vazio").build(&t))
                .child(
                    ProgressBar::new("unknown", 0, 0, BarSize::Panel, "Carregando")
                        .indeterminate(true)
                        .build(&t),
                )
                .child(
                    Ring::new("unknown-ring", 0., RingSize::Small, "Carregando")
                        .indeterminate(true)
                        .build(&t),
                )
        },
        (500., 500.),
        false,
    );
    assert_eq!(h.find("signed").unwrap().text, "-3");
    assert_eq!(h.find("signed").unwrap().label, "Saldo: -42");
    assert_eq!(h.find("large").unwrap().text, u64::MAX.to_string());
    assert_eq!(h.a11y("clock").unwrap()["value"], "60:00");
    assert!(h.inspect("almost-check").is_none());
    assert_eq!(h.find("almost-label").unwrap().text, "99%");
    assert_eq!(h.a11y("nan").unwrap()["range"][0], 0.);
    assert_eq!(h.a11y("bar").unwrap()["value"], "10/10");
    assert_eq!(h.a11y("empty").unwrap()["value"], "0/0");
    assert!(h.a11y("unknown").unwrap()["range"].is_null());
    assert!(h.a11y("unknown-ring").unwrap()["range"].is_null());
    assert_eq!(
        h.a11y("unknown").unwrap()["description"],
        "Progresso indeterminado"
    );
    assert_eq!(
        h.a11y("unknown-ring").unwrap()["description"],
        "Progresso indeterminado"
    );
    assert!(h.a11y("bar").unwrap()["description"].is_null());
    h.reduced_motion(true);
    h.frame(0.);
    assert_eq!(h.find("signed").unwrap().text, "-42");
    assert!(h.inspect("clock-d0").is_some());
}

#[test]
fn v2_57_close_is_independent_of_undo() {
    let mut h = Harness::new(
        (0u32, 0u32),
        |_, cx| {
            Toast::new("toast", "Tarefa removida")
                .action("Desfazer", |s: &mut (u32, u32), _| s.0 += 1)
                .close("Fechar aviso", |s: &mut (u32, u32), _| s.1 += 1)
                .remaining(f32::NAN)
                .build(&theme(cx))
        },
        (500., 120.),
        false,
    );
    assert_eq!(h.a11y("toast-close").unwrap()["name"], "Fechar aviso");
    h.press("toast-close");
    assert_eq!(*h.state(), (0, 1));
    h.press("toast-undo");
    assert_eq!(*h.state(), (1, 1));
}

#[test]
fn v2_66_invalid_slot_and_accessible_name() {
    let h = Harness::new(
        (),
        |_, cx| {
            DropZone::new("zone")
                .label("Em andamento")
                .slot(Some(0), f32::NAN)
                .build::<()>(&theme(cx))
        },
        (300., 300.),
        false,
    );
    assert!(h.inspect("zone-slot").is_none());
    assert_eq!(h.a11y("zone").unwrap()["name"], "Em andamento");
}
#[test]
fn v2_25_empty_status_does_not_steal_first_focus() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = theme(cx);
            let mut layer = Vec::new();
            ContextMenu::new("menu", "Acoes", [10., 10.])
                .status(MenuStatus::new("Status", "Status", 0))
                .item(MenuItem::new("open", "Abrir").on_pick(|_: &mut (), _| {}))
                .opened_by_keys(true)
                .reduced_motion(true)
                .on_close(|_: &mut (), _| {})
                .build(&t, &mut layer);
            root(col(), layer)
        },
        (400., 400.),
        false,
    );
    assert!(h.inspect("menu-status-box").is_none());
    assert!(h.a11y("menu-open").is_some());
    assert!(h.find("menu-open").unwrap().focused);
}

#[test]
fn v2_26_loading_hides_stale_results() {
    let mut h = Harness::new(
        (TextEdit::default(), 0u32),
        |s, cx| {
            let mut layer = Vec::new();
            CommandPalette::new("palette", "Buscar", &s.0, "Consulta")
                .group(
                    "Resultados",
                    vec![
                        PaletteRow::new("old", "Antigo")
                            .on_pick(|s: &mut (TextEdit, u32), _| s.1 += 1),
                    ],
                )
                .loading("Carregando")
                .on_edit(|s: &mut (TextEdit, u32)| &mut s.0)
                .on_select(|_: &mut (TextEdit, u32), _, _| {})
                .on_close(|_: &mut (TextEdit, u32), _| {})
                .build(&theme(cx), &mut layer);
            root(col(), layer)
        },
        (600., 500.),
        false,
    );
    assert!(h.inspect("palette-row-old").is_none());
    assert_eq!(h.find("palette-loading").unwrap().text, "Carregando");
    h.key(crate::testing::Key::Enter);
    assert_eq!(h.state().1, 0);
}

#[test]
fn v2_58_body_and_action_are_separate() {
    let mut h = Harness::new(
        (0u32, 0u32),
        |_, cx| {
            let mut layer = Vec::new();
            Banner::new("banner", BannerKind::Error, "Falha", "Tente novamente")
                .action("OK", |s: &mut (u32, u32), _| s.0 += 1)
                .on_press("Abrir detalhe", |s: &mut (u32, u32), _| s.1 += 1)
                .reduced_motion(true)
                .build(&theme(cx), &mut layer);
            root(col(), layer)
        },
        (600., 500.),
        false,
    );
    assert_eq!(h.a11y("banner-action").unwrap()["name"], "OK");
    let target = h.find("banner-action").unwrap().rect;
    assert!(
        target.w >= 32. && target.h >= 32.,
        "short action target: {target:?}"
    );
    h.press("banner-action");
    assert_eq!(*h.state(), (1, 0));
    h.press("banner-main");
    assert_eq!(*h.state(), (1, 1));
}

#[test]
fn v2_64_scroll_body_can_be_named() {
    let h = Harness::new(
        (),
        |_, cx| {
            let mut layer = Vec::new();
            Sheet::new("sheet", "Detalhes")
                .body_label("Conteudo")
                .section(text("Secao"))
                .close_label("Fechar")
                .reduced_motion(true)
                .on_close(|_: &mut (), _| {})
                .build(&theme(cx), &mut layer);
            root(col(), layer)
        },
        (360., 500.),
        false,
    );
    assert_eq!(h.a11y("sheet-body").unwrap()["name"], "Conteudo");
}
