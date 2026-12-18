use sync_labs_ui_core::{drag, notice::Notices, tween::Tween};
use sync_labs_ui_rune as ui;
use sync_labs_ui_tokens as tok;

#[derive(Default)]
pub struct State {
    scene: u8,
    now: f64,
    tween: Option<Tween>,
    clock: u64,
    progress: usize,
    notices: Notices<&'static str>,
    banner: bool,
    error: bool,
    menu: Option<[f32; 2]>,
    menu_anchor: [f32; 2],
    by_keys: bool,
    status: usize,
    palette: bool,
    loading: bool,
    query: ui::TextEdit,
    selected: usize,
    sheet: bool,
    message: String,
    column: usize,
    columns: [[f32; 4]; 2],
    grab: Option<[f32; 3]>,
    card_height: f32,
    over: Option<usize>,
    released: u32,
}
impl State {
    pub fn new(scene: u8) -> Self {
        Self {
            scene,
            tween: (scene == 54).then(|| {
                let mut tween = Tween::new(0.);
                tween.retarget(42., 0., f64::from(tok::TWEEN.count));
                tween
            }),
            banner: true,
            error: true,
            menu: (scene == 25).then_some([60., 196.]),
            menu_anchor: [60., 196.],
            palette: scene == 26,
            sheet: scene == 64,
            progress: 5,
            clock: 59,
            card_height: 64.,
            ..Self::default()
        }
    }
}
fn label(t: &ui::Theme, s: impl Into<String>) -> ui::Node {
    ui::text(s).wrap().color(t.tone().text)
}
fn action<S: AsMut<State> + 'static>(
    t: &ui::Theme,
    key: &str,
    name: &str,
    f: impl Fn(&mut State, &mut ui::Tx<'_>) + 'static,
) -> ui::Node {
    ui::Button::row(key, name)
        .on_press(move |s: &mut S, tx| f(s.as_mut(), tx))
        .build(t)
}
fn card<S: AsMut<State> + 'static>(t: &ui::Theme) -> ui::Node {
    ui::row()
        .key("d-card")
        .role(ui::Role::Button)
        .label("Mover tarefa ficticia")
        .focusable(true)
        .fill(t.tone().card)
        .border(1., t.tone().sep)
        .radius(tok::RADIUS.card)
        .pad(12.)
        .min_h(64.)
        .w_full()
        .on_layout(|s: &mut S, rect| s.as_mut().card_height = rect.h)
        .child(
            label(t, "EX-15 · Revisar material")
                .key("d-card-label")
                .shrink(),
        )
        .on_drag(|host: &mut S, d, tx| {
            let s = host.as_mut();
            let p = d.window_point();
            match d.phase {
                ui::Phase::Down => {
                    s.grab = None;
                    s.over = None;
                }
                ui::Phase::Move if d.dx.hypot(d.dy) > 4. || s.grab.is_some() => {
                    s.grab = Some([p[0] - d.start_x, p[1] - d.start_y, d.w]);
                    s.over = drag::drop_to(s.column, drag::slot_at(p, &s.columns));
                    tx.animated();
                }
                ui::Phase::Up => {
                    if s.grab.take().is_some() {
                        if !d.cancelled() {
                            if let Some(dest) =
                                drag::drop_to(s.column, drag::slot_at(p, &s.columns))
                            {
                                s.column = dest;
                                s.message = "Movido".into();
                            } else {
                                s.released += 1;
                                s.message = "Nada movido".into();
                            }
                        } else {
                            s.released += 1;
                            s.message = "Cancelado".into();
                        }
                    }
                    s.over = None;
                }
                _ => {}
            }
        })
        .on_press(|host: &mut S, tx| {
            let s = host.as_mut();
            if tx.by_keys() {
                s.column = 1 - s.column;
                s.message = "Movido pelo teclado".into();
            }
        })
}
pub fn view<S: AsMut<State> + 'static>(s: &State, cx: &ui::Ctx) -> ui::Node {
    let t = ui::Theme::new(cx.system_dark, ui::Accent::Blue);
    let q = t.tone();
    let mut layer = Vec::new();
    let mut content = ui::col().gap(16.).w_full().max_w(780.);
    let title = match s.scene {
        25 => "ContextMenu",
        26 => "CommandPalette",
        54 => "CountUp",
        55 => "RollClock",
        56 => "Ring",
        57 => "Toast",
        58 => "Banner",
        59 => "ProgressBar",
        64 => "Sheet",
        66 => "DropZone",
        _ => "P2",
    };
    match s.scene {
        25 => {
            content = content.child(
                ui::row()
                    .key("d-menu-open")
                    .role(ui::Role::Button)
                    .focusable(true)
                    .w_full()
                    .max_w(620.)
                    .min_h(72.)
                    .pad(tok::SPACE.m)
                    .gap(tok::SPACE.s)
                    .fill(q.card)
                    .border(1., q.sep)
                    .radius(tok::RADIUS.control)
                    .label("EX-15 · Ações da tarefa")
                    .child(
                        ui::col()
                            .grow(1.)
                            .min_w(0.)
                            .shrink()
                            .gap(tok::SPACE.xs)
                            .child(
                                ui::text("Revisar material")
                                    .style(tok::TYPE.body_strong)
                                    .color(q.text)
                                    .wrap()
                                    .decorative(),
                            )
                            .child(
                                ui::text("Projeto Alfa fictício · abra por clique ou secundário")
                                    .style(tok::TYPE.caption)
                                    .color(q.text2)
                                    .wrap()
                                    .decorative(),
                            ),
                    )
                    .child(ui::text("…").color(q.text2).decorative())
                    .on_layout(|host: &mut S, rect| {
                        let s = host.as_mut();
                        let anchor = [rect.x + 28., rect.y + rect.h + 10.];
                        if anchor != s.menu_anchor {
                            if s.menu == Some(s.menu_anchor) {
                                s.menu = Some(anchor);
                            }
                            s.menu_anchor = anchor;
                        }
                    })
                    .on_press(|host: &mut S, tx| {
                        let s = host.as_mut();
                        s.menu = Some(s.menu_anchor);
                        s.by_keys = tx.by_keys();
                    })
                    .on_secondary_press(|host: &mut S, at, tx| {
                        let s = host.as_mut();
                        s.menu = Some(at);
                        s.by_keys = tx.by_keys();
                    }),
            );
            if let Some(at) = s.menu {
                ui::ContextMenu::new("d-menu", "Acoes EX-15", at)
                    .from("d-menu-open")
                    .title("EX-15 · Revisar material")
                    .status(
                        ui::MenuStatus::new("Status", "Status", s.status)
                            .option("Aberta", q.accent)
                            .option("Concluida", q.live)
                            .on_pick(|s: &mut S, i, _| s.as_mut().status = i),
                    )
                    .item(
                        ui::MenuItem::new("open-task", "Abrir")
                            .icon(&ui::icons::VISTO)
                            .on_pick(|host: &mut S, _| {
                                let s = host.as_mut();
                                s.menu = None;
                                s.message = "Aberta".into();
                            }),
                    )
                    .item(
                        ui::MenuItem::new("duplicate", "Duplicar")
                            .icon(&ui::icons::MAIS)
                            .on_pick(|host: &mut S, _| {
                                let s = host.as_mut();
                                s.menu = None;
                                s.message = "Duplicada".into();
                            }),
                    )
                    .item(ui::MenuItem::new("disabled", "Atribuir").disabled("Sem agente"))
                    .separator()
                    .item(ui::MenuItem::new("remove", "Cancelar").danger().on_pick(
                        |host: &mut S, _| {
                            let s = host.as_mut();
                            s.menu = None;
                            s.message = "Cancelada".into();
                        },
                    ))
                    .opened_by_keys(s.by_keys)
                    .reduced_motion(cx.reduced_motion)
                    .reduced_transparency(cx.reduced_transparency)
                    .on_close(|s: &mut S, _| s.as_mut().menu = None)
                    .build(&t, &mut layer);
            }
        }
        26 => {
            content = content
                .child(action::<S>(
                    &t,
                    "d-palette-open",
                    "Buscar comandos",
                    |s, _| s.palette = true,
                ))
                .child(action::<S>(
                    &t,
                    "d-palette-loading",
                    "Simular carregamento",
                    |s, _| {
                        s.loading = true;
                        s.palette = true;
                    },
                ));
            if s.palette {
                let rows = ["Revisão de material", "Criar tarefa", "Projeto Alfa"]
                    .into_iter()
                    .enumerate()
                    .filter(|(_, title)| ui::fold_matches(title, s.query.text()))
                    .map(|(i, title)| {
                        ui::PaletteRow::new(format!("{i}"), title).on_pick(
                            move |host: &mut S, _| {
                                let s = host.as_mut();
                                s.message = title.into();
                                s.palette = false;
                            },
                        )
                    })
                    .collect();
                let mut p =
                    ui::CommandPalette::new("d-palette", "Buscar ou agir", &s.query, "Busca")
                        .group("Comandos", rows)
                        .empty("Nenhum resultado")
                        .selected(s.selected)
                        .opener("d-palette-open")
                        .reduced_motion(cx.reduced_motion)
                        .on_edit(|s: &mut S| &mut s.as_mut().query)
                        .on_select(|s: &mut S, i, _| s.as_mut().selected = i)
                        .on_close(|host: &mut S, _| {
                            let s = host.as_mut();
                            s.palette = false;
                            s.loading = false;
                        });
                if s.loading {
                    p = p.loading("Carregando resultados");
                }
                p.build(&t, &mut layer);
            }
        }
        54 => {
            let (to, shown) = s
                .tween
                .map(|v| (v.target() as i64, v.value(s.now, false).round() as i64))
                .unwrap_or((42, 42));
            content = content
                .child(label(&t, "Itens de trabalho fictícios").color(q.text2))
                .child(
                    ui::CountUp::signed("d-number", to)
                        .shown_signed(shown)
                        .label("Total")
                        .reduced_motion(cx.reduced_motion)
                        .build(&t)
                        .color(if to < 0 { q.red_text } else { q.green_text }),
                )
                .child(
                    label(&t, format!("Destino: {to}"))
                        .color(q.text2)
                        .key("d-count-target"),
                )
                .child(label(&t, "Limite inteiro sem sinal").color(q.text2))
                .child(
                    ui::CountUp::new("d-large", u64::MAX)
                        .label("Total maximo")
                        .build(&t),
                )
                .child(action::<S>(
                    &t,
                    "d-count-change",
                    "Alternar saldo",
                    |s, tx| {
                        let v = s.tween.get_or_insert(Tween::new(42.));
                        v.retarget(-v.target(), tx.clock(), f64::from(tok::TWEEN.count));
                        tx.wake_after(0.);
                    },
                ));
        }
        55 => {
            content = content
                .child(
                    ui::RollClock::elapsed(
                        "d-clock",
                        s.clock,
                        ui::ClockSize::Large,
                        format!("{} minutos e {} segundos", s.clock / 60, s.clock % 60),
                    )
                    .reduced_motion(cx.reduced_motion)
                    .build(&t),
                )
                .child(
                    ui::RollClock::elapsed("d-clock-over", 3600, ui::ClockSize::Small, "Uma hora")
                        .reduced_motion(cx.reduced_motion)
                        .build(&t),
                )
                .child(action::<S>(
                    &t,
                    "d-clock-next",
                    "Avancar segundo",
                    |s, _| s.clock += 1,
                ));
        }
        56 => {
            content = content
                .child(
                    ui::row()
                        .gap(16.)
                        .child(
                            ui::Ring::new("d-ring-zero", 0., ui::RingSize::Small, "Zero").build(&t),
                        )
                        .child(
                            ui::Ring::new(
                                "d-ring-half",
                                s.progress as f32 / 10.,
                                ui::RingSize::Large,
                                "Progresso",
                            )
                            .reduced_motion(cx.reduced_motion)
                            .build(&t),
                        )
                        .child(
                            ui::Ring::new("d-ring-full", 1., ui::RingSize::Small, "Concluido")
                                .build(&t),
                        )
                        .child(
                            ui::Ring::new("d-ring-unknown", 0., ui::RingSize::Small, "Carregando")
                                .indeterminate(true)
                                .build(&t),
                        ),
                )
                .child(action::<S>(
                    &t,
                    "d-ring-next",
                    "Avancar progresso",
                    |s, _| s.progress = (s.progress + 1) % 11,
                ));
        }
        57 => {
            content = content.child(action::<S>(
                &t,
                "d-toast-add",
                "Remover tarefa ficticia",
                |s, tx| {
                    s.notices.show("EX-15 removida", tx.clock());
                    tx.wake_after(0.);
                },
            ));
            let notices = s.notices.visible().iter().map(|n| {
                let id = n.id();
                let mut toast = ui::Toast::new(
                    format!("d-toast-{id}"),
                    if n.undone() {
                        "Tarefa restaurada"
                    } else {
                        *n.item()
                    },
                )
                .pill(true)
                .remaining(n.fraction(s.now) as f32)
                .close("Fechar", move |host: &mut S, _| {
                    let s = host.as_mut();
                    s.notices.dismiss(id);
                })
                .on_hold(move |host: &mut S, held, tx| {
                    let s = host.as_mut();
                    s.notices.hold(id, held, tx.clock());
                    tx.wake_after(0.);
                });
                if !n.undone() {
                    toast = toast.action("Desfazer", move |host: &mut S, tx| {
                        let s = host.as_mut();
                        s.notices.undo(id, tx.clock());
                        tx.wake_after(0.);
                    });
                }
                toast.build(&t)
            });
            ui::toast_stack("d-toast-stack", notices, cx.reduced_motion, &mut layer);
        }
        58 => {
            content = content.child(action::<S>(
                &t,
                "d-banner-show",
                "Mostrar informacao / erro",
                |s, _| {
                    s.error = !s.error;
                    s.banner = true;
                },
            ));
            if s.banner {
                ui::Banner::new(
                    "d-banner",
                    if s.error {
                        ui::BannerKind::Error
                    } else {
                        ui::BannerKind::Activity
                    },
                    if s.error {
                        "Falha na tarefa ficticia"
                    } else {
                        "Atividade"
                    },
                    "Revise a documentacao e tente novamente quando estiver pronto.",
                )
                .action("Tentar", |host: &mut S, _| {
                    let s = host.as_mut();
                    s.message = "Tentativa registrada".into();
                    s.banner = false;
                })
                .close("Fechar", |s: &mut S, _| s.as_mut().banner = false)
                .reduced_motion(cx.reduced_motion)
                .reduced_transparency(cx.reduced_transparency)
                .build(&t, &mut layer);
            }
        }
        59 => {
            content = content
                .child(
                    ui::ProgressBar::new("d-bar-zero", 0, 10, ui::BarSize::Card, "Zero").build(&t),
                )
                .child(
                    ui::ProgressBar::new(
                        "d-bar-progress",
                        s.progress,
                        10,
                        ui::BarSize::Card,
                        "Itens",
                    )
                    .reduced_motion(cx.reduced_motion)
                    .build(&t),
                )
                .child(
                    ui::ProgressBar::new("d-bar-full", 10, 10, ui::BarSize::Panel, "Completo")
                        .build(&t),
                )
                .child(
                    ui::ProgressBar::new("d-bar-unknown", 0, 0, ui::BarSize::Panel, "Carregando")
                        .indeterminate(true)
                        .build(&t),
                )
                .child(action::<S>(&t, "d-bar-next", "Avancar", |s, _| {
                    s.progress = (s.progress + 1) % 11
                }));
        }
        64 => {
            // The opener leaves the tree as the sheet takes over its matched id.
            // Preserve its row height with an inert slot; closing remounts the
            // keyed opener to receive the return focus from Sheet::opener.
            content = content.child(if s.sheet {
                ui::layers().w_full().h(tok::SIZE
                    .round_button
                    .max(tok::TYPE.body.line + 2. * tok::SPACE.s))
            } else {
                action::<S>(&t, "d-sheet-open", "Abrir detalhes", |s, _| s.sheet = true)
                    .matched("d-sheet-open")
            });
            if s.sheet {
                let mut sheet = ui::Sheet::new("d-sheet", "Detalhes EX-15")
                    .from_card("d-sheet-open")
                    .opener("d-sheet-open")
                    .close_label("Fechar")
                    .header(label(&t, "EX-15 · Revisão"))
                    .body_label("Detalhes da tarefa")
                    .reduced_motion(cx.reduced_motion)
                    .on_close(|s: &mut S, _| s.as_mut().sheet = false);
                for i in 0..12 {
                    sheet = sheet.section(
                        label(
                            &t,
                            format!("Secao {} · Conteudo ficticio para rolagem", i + 1),
                        )
                        .h(68.),
                    );
                }
                sheet
                    .footer(action::<S>(&t, "d-sheet-save", "Salvar", |s, _| {
                        s.message = "Salvo".into();
                        s.sheet = false;
                    }))
                    .build(&t, &mut layer);
            }
        }
        66 => {
            let mut columns = ui::row()
                .w_full()
                .equal_columns(2)
                .gap(16.)
                .key("d-columns");
            for i in 0..2 {
                let name = ["A fazer", "Em andamento"][i];
                let mut zone = ui::DropZone::new(format!("d-zone-{i}"))
                    .insertion_line()
                    .label(name)
                    .reduced_motion(cx.reduced_motion)
                    .slot((s.over == Some(i)).then_some(0), s.card_height);
                if i == s.column {
                    zone = zone
                        .card("d-card", card::<S>(&t))
                        .lifted(s.grab.map(|_| "d-card"))
                        .released((s.released > 0).then_some(("d-card", s.released)));
                }
                columns = columns.child(
                    ui::col()
                        .key(format!("d-column-{i}"))
                        .min_w(0.)
                        .h(300.)
                        .pad(12.)
                        .radius(tok::RADIUS.card)
                        .fill(q.tile)
                        .gap(12.)
                        .on_layout(move |s: &mut S, r| s.as_mut().columns[i] = [r.x, r.y, r.w, r.h])
                        .child(label(&t, name).w_full())
                        .child(zone.build::<S>(&t)),
                );
            }
            if let Some(rect) = s.grab {
                ui::drag_copy("d-card", card::<S>(&t), rect, &t, &mut layer);
            }
            content = content.child(columns).child(action::<S>(
                &t,
                "d-move",
                "Mover sem arrastar",
                |s, _| {
                    s.column = 1 - s.column;
                    s.message = "Movido".into();
                },
            ));
        }
        _ => {}
    }
    ui::root(
        ui::col()
            .w_full()
            .h_full()
            .fill(q.page)
            .pad(32.)
            .gap(16.)
            .child(
                ui::text(format!("{:02} · {title}", s.scene))
                    .color(q.text)
                    .style(tok::TYPE.large_title)
                    .role(ui::Role::Heading),
            )
            .child(label(&t, "Sync Labs UI · Candidata provisoria · Sem voto"))
            .child(content)
            .child(label(&t, s.message.clone())),
        layer,
    )
}
pub fn poll(s: &mut State, now: f64, tx: &mut ui::Tx<'_>) -> bool {
    let moving = s.tween.is_some_and(|v| !v.settled(now));
    let notices = !s.notices.visible().is_empty();
    let expired = s.notices.tick(now);
    let changed = moving || notices || expired || (s.tween.is_some() && s.now != now);
    s.now = now;
    if moving || notices {
        tx.wake_after(0.02);
    }
    changed
}
impl AsMut<State> for State {
    fn as_mut(&mut self) -> &mut State {
        self
    }
}
type SceneSetup = (&'static str, fn(&mut State));
pub const SCENES: &[SceneSetup] = &[
    ("v2-25-context-menu", |s| *s = State::new(25)),
    ("v2-26-command-palette", |s| *s = State::new(26)),
    ("v2-54-count-up", |s| *s = State::new(54)),
    ("v2-55-roll-clock", |s| *s = State::new(55)),
    ("v2-56-ring", |s| *s = State::new(56)),
    ("v2-57-toast", |s| {
        *s = State::new(57);
        s.notices.show("EX-15 removida", 0.);
    }),
    ("v2-58-banner", |s| *s = State::new(58)),
    ("v2-59-progress-bar", |s| *s = State::new(59)),
    ("v2-64-sheet", |s| *s = State::new(64)),
    ("v2-66-drop-zone", |s| *s = State::new(66)),
];
#[cfg(test)]
mod narrow_tests {
    use super::*;
    use ui::testing::Harness;

    #[test]
    fn context_menu_scene_has_distinct_reference_actions() {
        let mut h = Harness::new(State::new(25), view::<State>, (360., 800.), false);
        assert_eq!(h.all().iter().filter(|e| e.key == "d-menu-open").count(), 1);
        h.frame(0.);
        let trigger = h.find("d-menu-open").unwrap().rect;
        let menu = h.find("d-menu").unwrap().rect;
        assert!(
            menu.y >= trigger.y + trigger.h,
            "menu {menu:?}, trigger {trigger:?}"
        );
        assert!(h.find("d-menu-open-task").is_some());
        assert!(h.find("d-menu-duplicate").is_some());
        assert!(h.find("d-menu-disabled").is_some());
        h.press("d-menu-duplicate");
        h.frame(1.);
        assert!(h.state().menu.is_none());
        assert_eq!(h.state().message, "Duplicada");
        assert!(h.find("d-menu-open").unwrap().focused);
    }

    #[test]
    fn toast_scene_uses_pill_and_text_close() {
        let mut s = State::new(57);
        s.notices.show("EX-15 removed", 0.);
        let mut h = Harness::new(s, view::<State>, (360., 800.), false).with_poll(poll);
        let pill = h.find("d-toast-1").unwrap().rect;
        assert!(pill.x >= 0. && pill.x + pill.w <= 360.5);
        assert!(h.all().iter().any(|e| e.text == "Fechar"));
        assert!(h.find("d-toast-1-line").is_some());
        h.press("d-toast-1-close");
        h.frame(1.);
        assert!(h.state().notices.visible().is_empty());
    }

    #[test]
    fn v2_66_narrow_columns_and_card_fit() {
        let h = Harness::new(State::new(66), view::<State>, (360., 700.), false);
        let left = h.find("d-column-0").unwrap().rect;
        let right = h.find("d-column-1").unwrap().rect;
        let card = h.find("d-card").unwrap().rect;
        let text = h.find("d-card-label").unwrap().rect;
        assert!(left.x >= 0. && right.x + right.w <= 360.);
        assert!((left.w - right.w).abs() < 1.);
        assert!(left.x + left.w <= right.x);
        assert!(card.x >= left.x && card.x + card.w <= left.x + left.w);
        assert!(text.x >= card.x && text.x + text.w <= card.x + card.w + 0.5);
        assert!(text.y + text.h <= card.y + card.h + 0.5);
    }
}

#[cfg(test)]
mod count_scene_tests {
    use super::*;
    use ui::testing::Harness;

    #[test]
    fn count_up_scene_shows_destination() {
        for dark in [false, true] {
            let mut h =
                Harness::new(State::new(54), view::<State>, (360., 700.), dark).with_poll(poll);
            assert_eq!(h.find("d-count-target").unwrap().text, "Destino: 42");
            h.press("d-count-change");
            h.frame(1.);
            assert_eq!(h.find("d-count-target").unwrap().text, "Destino: -42");
        }
    }
}
