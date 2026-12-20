use rune as r;
use sync_labs_ui_core::{date::CivilDate, one_open::OneOpen};
use sync_labs_ui_rune as ui;
use sync_labs_ui_tokens as tok;
pub(crate) struct State {
    scene: u8,
    sections: [bool; 2],
    one: OneOpen<usize>,
    last_section: Option<usize>,
    exclusive: bool,
    variant: usize,
    loading: bool,
    phase: f32,
    reduced_motion: bool,
    month: CivilDate,
    day: Option<CivilDate>,
    open: bool,
    preview: ui::PreviewState,
    confirmed: bool,
    reason_open: bool,
    confirm_calls: u32,
    message: String,
}
impl State {
    pub(crate) fn new(scene: u8) -> Self {
        let month = CivilDate::new(2024, 2, 1).unwrap();
        let mut one = OneOpen::default();
        one.toggle(0);
        Self {
            scene,
            sections: [true, false],
            one,
            last_section: Some(0),
            exclusive: true,
            variant: 0,
            loading: true,
            phase: 0.,
            reduced_motion: false,
            month,
            day: CivilDate::new(2024, 2, 29),
            open: matches!(scene, 67 | 69),
            preview: ui::PreviewState::default(),
            confirmed: false,
            reason_open: false,
            confirm_calls: 0,
            message: String::new(),
        }
    }
    fn section_open(&self, i: usize) -> bool {
        if self.exclusive {
            self.one.is_open(&i)
        } else {
            self.sections[i]
        }
    }
    fn set_section(&mut self, i: usize, on: bool) {
        if self.exclusive {
            if on && !self.one.is_open(&i) {
                self.one.toggle(i);
            } else if !on && self.one.is_open(&i) {
                self.one.close();
            }
            self.sections = [self.one.is_open(&0), self.one.is_open(&1)];
        } else {
            self.sections[i] = on;
        }
        if on {
            self.last_section = Some(i);
        }
    }
    fn toggle_exclusive(&mut self) {
        if self.exclusive {
            self.sections = [self.one.is_open(&0), self.one.is_open(&1)];
            self.exclusive = false;
        } else {
            let keep = self
                .last_section
                .filter(|&i| self.sections[i])
                .or_else(|| self.sections.iter().position(|&on| on));
            self.one.close();
            if let Some(i) = keep {
                self.one.toggle(i);
            }
            self.sections = [self.one.is_open(&0), self.one.is_open(&1)];
            self.exclusive = true;
        }
    }
}
fn caption(t: &ui::Theme, s: impl Into<String>) -> ui::Node {
    ui::text(s).color(t.tone().text).wrap()
}
fn outlined_anchor(t: &ui::Theme, label: &str) -> ui::Node {
    ui::row()
        .max_w(180.)
        .min_h(36.)
        .center()
        .pad(tok::SPACE.s)
        .radius(tok::RADIUS.control)
        .fill(t.tone().card)
        .border(1., t.tone().accent_text)
        .child(
            ui::text(label)
                .style(tok::TYPE.body_strong)
                .color(t.tone().accent_text)
                .wrap()
                .decorative(),
        )
}
fn button(
    t: &ui::Theme,
    key: &str,
    label: &str,
    f: impl Fn(&mut State, &mut ui::Tx<'_>) + 'static,
) -> ui::Node {
    ui::Button::row(key, label)
        .on_press(move |s: &mut super::State, tx| f(&mut s.feedback, tx))
        .build(t)
}
fn cycle(t: &ui::Theme, key: &str, label: &str, max: usize) -> ui::Node {
    button(t, key, label, move |s, _| s.variant = (s.variant + 1) % max)
}
fn screen(s: &State, cx: &ui::Ctx) -> ui::Node {
    let t = ui::Theme::new(cx.system_dark, ui::Accent::Blue);
    let title = match s.scene {
        48 => "Accordion / Collapsible",
        49 => "EmptyState",
        50 => "Skeleton",
        51 => "AgendaCalendar",
        60 => "InlineAlert",
        61 => "Spinner",
        62 => "Tooltip",
        67 => "BottomSheet",
        68 => "HoverCard",
        69 => "ConfirmDestructive",
        _ => "Feedback",
    };
    let mut body = ui::col().w_full().gap(tok::SPACE.m);
    let mut layer = Vec::new();
    match s.scene {
        48 => {
            for i in 0..2 {
                let open = s.section_open(i);
                let pane = ui::col()
                    .gap(tok::SPACE.s)
                    .child(caption(
                        &t,
                        "Conteúdo fictício que não recebe foco quando fechado",
                    ))
                    .child(button(
                        &t,
                        &format!("i-close-{i}"),
                        "Fechar esta seção",
                        move |s, tx| {
                            s.set_section(i, false);
                            tx.focus(&format!("i-acc-{i}-heading"));
                        },
                    ));
                body = body.child(
                    ui::Accordion::new(format!("i-acc-{i}"), ["Contexto", "Detalhes"][i], pane)
                        .open(open)
                        .reduced_motion(cx.reduced_motion)
                        .on_toggle(move |root: &mut super::State, on, _| {
                            let s = &mut root.feedback;
                            s.set_section(i, on);
                        })
                        .build(&t),
                );
            }
            body = body.child(button(
                &t,
                "i-exclusive",
                "Alternar exclusividade",
                |s, _| {
                    s.toggle_exclusive();
                },
            ));
        }
        49 => {
            let mut empty = match s.variant {
                0 => ui::EmptyState::new("i-empty", "Tudo em dia")
                    .kind(ui::EmptyStateKind::Success)
                    .description("Nenhum item fictício pendente"),
                1 => ui::EmptyState::new("i-empty", "Sem resultados")
                    .description("Nenhum item corresponde ao filtro")
                    .action(button(&t, "i-empty-clear", "Limpar filtro", |s, _| {
                        s.variant = 0
                    })),
                _ => ui::EmptyState::new("i-empty", "Indisponível")
                    .kind(ui::EmptyStateKind::Unavailable)
                    .description("Não foi possível mostrar os dados fictícios")
                    .action(button(&t, "i-empty-retry", "Tentar novamente", |s, _| {
                        s.variant = 0
                    })),
            };
            empty = empty.announce(true);
            body =
                body.child(empty.build(&t))
                    .child(cycle(&t, "i-empty-state", "Alternar estado", 3));
        }
        50 => {
            if s.loading {
                body = body
                    .child(
                        ui::Skeleton::new("i-skeleton", "Carregando estrutura")
                            .variant(ui::SkeletonVariant::Card)
                            .phase(s.phase)
                            .reduced_motion(cx.reduced_motion)
                            .build(&t),
                    )
                    .child(
                        ui::Skeleton::new("i-line", "Carregando texto")
                            .variant(ui::SkeletonVariant::Line)
                            .phase(s.phase)
                            .reduced_motion(cx.reduced_motion)
                            .build(&t),
                    )
                    .child(
                        ui::Skeleton::new("i-avatar", "Carregando avatar")
                            .variant(ui::SkeletonVariant::Avatar)
                            .phase(s.phase)
                            .reduced_motion(cx.reduced_motion)
                            .build(&t),
                    );
            } else {
                body = body.child(caption(&t, "Dados fictícios disponíveis"));
            }
            body = body.child(button(
                &t,
                "i-load-toggle",
                "Alternar carregamento",
                |s, tx| {
                    s.loading = !s.loading;
                    tx.wake_after(0.);
                },
            ));
        }
        51 => {
            let leap = CivilDate::new(2024, 2, 29).unwrap();
            let events = [
                ui::AgendaEvent::new(leap, "a", "Revisão de material"),
                ui::AgendaEvent::new(leap, "b", "Reunião fictícia"),
            ];
            body = body
                .child(
                    ui::AgendaCalendar::new("i-calendar", s.month, &events)
                        .selected(s.day)
                        .on_month(|root: &mut super::State, m, _| {
                            let s = &mut root.feedback;
                            s.month = m;
                            s.day = None;
                        })
                        .on_pick(|root: &mut super::State, d, _| {
                            let s = &mut root.feedback;
                            s.day = Some(d)
                        })
                        .on_event(|root: &mut super::State, id, _| {
                            let s = &mut root.feedback;
                            s.message = format!("Evento {id} selecionado")
                        })
                        .build(&t),
                )
                .child(button(&t, "i-date-reset", "Restaurar", |s, _| {
                    s.month = CivilDate::new(2024, 2, 1).unwrap();
                    s.day = CivilDate::new(2024, 2, 29);
                }));
        }
        60 => {
            let kind = [
                ui::InlineAlertKind::Info,
                ui::InlineAlertKind::Success,
                ui::InlineAlertKind::Warning,
                ui::InlineAlertKind::Error,
            ][s.variant];
            let mut alert = ui::InlineAlert::new(
                "i-alert",
                ["Informação", "Sucesso", "Atenção", "Erro"][s.variant],
                kind,
            )
            .body("Dados locais fictícios. Origem fornecida pelo app, sem tentativa automática.");
            if kind == ui::InlineAlertKind::Error {
                alert = alert.action(button(&t, "i-alert-retry", "Tentar novamente", |s, _| {
                    s.message = "Solicitação local registrada".into()
                }));
            }
            body = body.child(alert.build(&t)).child(cycle(
                &t,
                "i-alert-state",
                "Alternar mensagem",
                4,
            ));
        }
        61 => {
            let mut stage = ui::col()
                .w_full()
                .min_h(160.)
                .radius(tok::RADIUS.card)
                .fill(t.tone().side)
                .center()
                .gap(tok::SPACE.m);
            if s.loading {
                stage = stage
                    .child(
                        ui::Spinner::new("i-spinner", "Carregando dados fictícios")
                            .size(46.)
                            .phase(s.phase)
                            .reduced_motion(cx.reduced_motion)
                            .stacked(true)
                            .build(&t),
                    )
                    .child(caption(&t, "Sem percentual conhecido.").color(t.tone().text2));
            } else {
                stage = stage.child(caption(&t, "Carregamento encerrado"));
            }
            body = body.max_w(640.).child(stage).child(
                ui::row()
                    .gap(tok::SPACE.s)
                    .child(
                        ui::Button::row("i-spin-start", "Carregar")
                            .disabled(s.loading)
                            .on_press(|root: &mut super::State, tx| {
                                root.feedback.loading = true;
                                tx.wake_after(0.);
                            })
                            .build(&t)
                            .w(100.)
                            .center()
                            .border(1., t.tone().sep)
                            .fill(t.tone().card),
                    )
                    .child(
                        ui::Button::primary_row("i-spin-toggle", "Encerrar")
                            .disabled(!s.loading)
                            .on_press(|root: &mut super::State, _| root.feedback.loading = false)
                            .build(&t)
                            .w(100.),
                    ),
            );
        }
        62 => {
            body = body
                .child(
                    ui::col()
                        .w_full()
                        .max_w(640.)
                        .min_h(130.)
                        .radius(tok::RADIUS.card)
                        .fill(t.tone().side)
                        .center()
                        .child(
                            ui::Tooltip::new(
                                "i-tip",
                                "Mostra apenas itens fictícios do grupo Alfa.",
                                outlined_anchor(&t, "Sobre este filtro"),
                            )
                            .anchor_label("Sobre este filtro")
                            .open(s.preview.showing())
                            .on_toggle(|root: &mut super::State, event, _| {
                                let s = &mut root.feedback;
                                s.preview.apply(event)
                            })
                            .build(&t, &mut layer),
                        ),
                )
                .child(caption(
                    &t,
                    "A seleção é local. Esta informação permanece visível sem a dica.",
                ));
        }
        67 => {
            body = body.child(button(&t, "i-bottom-opener", "Abrir detalhes", |s, _| {
                s.open = true
            }));
            if s.open {
                let mut details = ui::col().gap(16.);
                for i in 1..=12 {
                    details = details.child(
                        caption(
                            &t,
                            format!("Seção {i} · Conteúdo fictício para rolagem interna"),
                        )
                        .h(64.),
                    );
                }
                ui::BottomSheet::new("i-bottom", "Detalhes do item fictício")
                    .floating(true)
                    .max_height(404.)
                    .opener("i-bottom-opener")
                    .body(details)
                    .footer(
                        ui::col().w_full().align(ui::Align::End).child(
                            ui::row()
                                .gap(tok::SPACE.s)
                                .wrap_children()
                                .child(
                                    button(&t, "i-bottom-cancel", "Cancelar", |s, tx| {
                                        s.open = false;
                                        tx.focus("i-bottom-opener");
                                    })
                                    .w(90.)
                                    .fill(t.tone().card)
                                    .border(1., t.tone().sep),
                                )
                                .child(
                                    ui::Button::primary_row("i-bottom-confirm", "Concluir")
                                        .on_press(|root: &mut super::State, tx| {
                                            let s = &mut root.feedback;
                                            s.open = false;
                                            s.message = "Concluído".into();
                                            tx.focus("i-bottom-opener");
                                        })
                                        .build(&t)
                                        .w(90.),
                                ),
                        ),
                    )
                    .on_close(|root: &mut super::State, _| {
                        let s = &mut root.feedback;
                        s.open = false
                    })
                    .reduced_motion(cx.reduced_motion)
                    .build(&t, &mut layer);
            }
        }
        68 => {
            let info = ui::col()
                .gap(tok::SPACE.s)
                .child(caption(&t, "Projeto Alfa · Ativo"))
                .child(caption(&t, "Descrição fictícia sem dados externos"))
                .child(
                    ui::Button::primary_row("i-peek-details", "Ver detalhes locais")
                        .on_press(|root: &mut super::State, _| {
                            root.feedback.message = "Detalhes selecionados".into();
                        })
                        .build(&t),
                );
            body = body.child(
                ui::col()
                    .w_full()
                    .max_w(640.)
                    .min_h(220.)
                    .pad(tok::SPACE.l)
                    .align(ui::Align::Start)
                    .radius(tok::RADIUS.card)
                    .fill(t.tone().side)
                    .child(
                        ui::HoverCard::new("i-peek", outlined_anchor(&t, "Projeto Alfa"), info)
                            .anchor_label("Projeto Alfa")
                            .label("Prévia de projeto")
                            .show(s.preview.showing())
                            .on_toggle(|root: &mut super::State, event, _| {
                                let s = &mut root.feedback;
                                s.preview.apply(event)
                            })
                            .build(&t, &mut layer),
                    ),
            );
        }
        69 => {
            body = body
                .child(caption(
                    &t,
                    if s.confirmed {
                        "Ação fictícia confirmada"
                    } else {
                        "Item Alfa de demonstração está presente"
                    },
                ))
                .child(
                    ui::Button::row("i-confirm-open", "Solicitar confirmação")
                        .disabled(s.confirmed)
                        .on_press(|root: &mut super::State, _| {
                            let s = &mut root.feedback;
                            s.open = true
                        })
                        .build(&t),
                )
                .child(
                    ui::Button::row("i-confirm-restore", "Restaurar exemplo")
                        .disabled(!s.confirmed)
                        .on_press(|root: &mut super::State, tx| {
                            let s = &mut root.feedback;
                            s.confirmed = false;
                            s.confirm_calls = 0;
                            tx.focus_when_shown("i-confirm-open");
                        })
                        .build(&t),
                )
                .child(caption(
                    &t,
                    format!("Callbacks explícitos: {}", s.confirm_calls),
                ));
            if s.open {
                let mut reason = ui::col()
                    .w_full()
                    .radius(tok::RADIUS.card)
                    .border(1., t.tone().sep)
                    .child(
                        ui::Button::row("i-confirm-reason", "Ver motivo")
                            .expanded(s.reason_open)
                            .chevron(true)
                            .on_press(|root: &mut super::State, _| {
                                root.feedback.reason_open = !root.feedback.reason_open
                            })
                            .build(&t),
                    );
                if s.reason_open {
                    reason = reason.child(caption(&t, "Motivo: a amostra permite testar uma remoção explícita e reversível pelo comando Restaurar.")
                        .key("i-confirm-reason-text").pad(tok::SPACE.s));
                }
                ui::ConfirmDestructive::new("i-confirm","Confirmar ação fictícia","Confirmação altera somente o estado de exemplo desta vitrine. Nenhum arquivo ou dado real é modificado.")
                    .max_height(if s.reason_open { 322. } else { 266. })
                    .details(reason)
                    .confirm_label("Confirmar ação fictícia").opener("i-confirm-open").reduced_motion(cx.reduced_motion)
                    .on_cancel(|root: &mut super::State,_| { let s = &mut root.feedback; s.open=false; s.reason_open=false; })
                    .on_confirm(|root: &mut super::State,tx| { let s = &mut root.feedback; if s.open&&!s.confirmed{s.open=false;s.reason_open=false;s.confirmed=true;s.confirm_calls+=1;tx.focus_when_shown("i-confirm-restore");} }).build(&t,&mut layer);
            }
        }
        _ => {}
    }
    ui::root(
        ui::col()
            .w_full()
            .h_full()
            .fill(t.tone().page)
            .pad(tok::SPACE.l)
            .gap(tok::SPACE.l)
            .scroll_y()
            .child(
                ui::text(format!("{} · {title}", s.scene))
                    .style(tok::TYPE.headline)
                    .role(ui::Role::Heading)
                    .color(t.tone().text),
            )
            .child(caption(
                &t,
                "Sync Labs UI · Candidata provisória · Sem voto",
            ))
            .child(body)
            .child(caption(&t, s.message.clone())),
        layer,
    )
}
pub(crate) fn poll(s: &mut State, now: f64, tx: &mut r::Tx) -> bool {
    if s.loading && !s.reduced_motion && matches!(s.scene, 50 | 61) {
        s.phase = (now % 1.) as f32;
        ui::bridge::tx(tx).wake_after(0.03);
        true
    } else {
        false
    }
}
pub(crate) fn view(s: &super::State, cx: &mut r::Cx<super::State>) -> r::El {
    let s = &s.feedback;
    let context = ui::bridge::ctx(cx);
    let mut screen = ui::bridge::el(screen(s, &context));
    // The shell mirrors the system motion setting into the host only when the mode changes.
    // This inert keyed mount stops recurrent poll wakes while reduced motion is active.
    if matches!(s.scene, 50 | 61) {
        let reduced = context.reduced_motion;
        screen = screen.child(
            r::el()
                .key(format!("i-motion-{reduced}"))
                .absolute(0., 0.)
                .size(0., 0.)
                .inert()
                .a11y_hidden()
                .on_mount(move |root: &mut super::State, tx| {
                    let s = &mut root.feedback;
                    s.reduced_motion = reduced;
                    if s.loading && !reduced {
                        ui::bridge::tx(tx).wake_after(0.);
                    }
                }),
        );
    }
    screen
}

#[cfg(test)]
mod demo_tests {
    use super::*;
    fn scene_runtime(scene: u8, dark: bool) -> r::Runtime<super::super::State> {
        let mut state = super::super::State::default();
        state.feedback = State::new(scene);
        let mut rt = r::Runtime::with_text(
            state,
            super::view,
            (360., 600.),
            r::Env::new(dark, 1.),
            r::text::TextSystem::new(&ui::FONTS, ("Inter", "JetBrains Mono")),
        );
        rt.frame(0.);
        rt
    }

    #[test]
    fn tooltip_scene_anchor_is_a_named_outlined_button() {
        for dark in [false, true] {
            let rt = scene_runtime(62, dark);
            let anchor = rt
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("i-tip-anchor"))
                .unwrap();
            assert_eq!(anchor.role, "button");
            assert_eq!(anchor.label.as_deref(), Some("Sobre este filtro"));
            let q = ui::Theme::new(dark, ui::Accent::Blue);
            assert_eq!(
                anchor.border_color,
                Some(ui::bridge::color(q.tone().accent_text))
            );
        }
    }

    #[test]
    fn opened_tooltip_does_not_cover_essential_caption() {
        let mut rt = scene_runtime(62, false);
        rt.key(r::KeyEvent::from(r::Key::Tab));
        rt.frame(0.);
        let elements = rt.elements();
        let tip = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("i-tip"))
            .unwrap();
        let caption = elements
            .iter()
            .find(|e| {
                e.text
                    .as_deref()
                    .is_some_and(|v| v.starts_with("A seleção"))
            })
            .unwrap();
        assert!(tip.rect[1] + tip.rect[3] <= caption.rect[1]);
    }

    #[test]
    fn hover_card_scene_anchor_is_outlined_and_keyboard_opens() {
        for dark in [false, true] {
            let mut rt = scene_runtime(68, dark);
            let anchor = rt
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("i-peek-anchor"))
                .unwrap();
            assert_eq!(anchor.role, "button");
            assert_eq!(anchor.label.as_deref(), Some("Projeto Alfa"));
            let q = ui::Theme::new(dark, ui::Accent::Blue);
            assert_eq!(
                anchor.border_color,
                Some(ui::bridge::color(q.tone().accent_text))
            );
            assert!(
                !rt.elements()
                    .iter()
                    .any(|e| e.key.as_deref() == Some("i-peek"))
            );
            rt.key(r::KeyEvent::from(r::Key::Tab));
            rt.frame(0.);
            assert!(
                rt.elements()
                    .iter()
                    .any(|e| e.key.as_deref() == Some("i-peek-details"))
            );
            assert!(rt.state.feedback.preview.showing());
            rt.key(r::KeyEvent::from(r::Key::Tab));
            rt.frame(0.);
            rt.key(r::KeyEvent::from(r::Key::Tab));
            rt.frame(0.);
            rt.key(r::KeyEvent::from(r::Key::Escape));
            rt.frame(0.5);
            assert!(!rt.state.feedback.preview.showing());
            assert!(
                !rt.elements()
                    .iter()
                    .any(|e| e.key.as_deref() == Some("i-peek"))
            );
        }
    }

    #[test]
    fn spinner_scene_centers_label_below_large_arc() {
        let rt = scene_runtime(61, false);
        let elements = rt.elements();
        let arc = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("i-spinner-arc"))
            .unwrap();
        let label = elements
            .iter()
            .find(|e| e.text.as_deref() == Some("Carregando dados fictícios"))
            .unwrap();
        assert!(arc.rect[1] + arc.rect[3] <= label.rect[1]);
        assert_eq!(arc.rect[2], 46.);
        assert!((arc.rect[0] + arc.rect[2] / 2. - label.rect[0] - label.rect[2] / 2.).abs() < 1.);
    }

    #[test]
    fn bottom_sheet_scene_floats_with_fixed_footer() {
        let mut state = super::super::State::default();
        state.feedback = State::new(67);
        let mut h =
            ui::testing::Harness::new(state, |s, cx| screen(&s.feedback, cx), (360., 800.), true);
        let panel = h.find("i-bottom").unwrap().rect;
        assert!(panel.y + panel.h <= 790.5);
        assert!(panel.x >= 9.5 && panel.x + panel.w <= 350.5);
        assert!(h.find("i-bottom-cancel").is_some());
        let foot = h.find("i-bottom-foot").unwrap().rect;
        h.wheel("i-bottom-body", -300.);
        h.frame(1.);
        assert_eq!(h.find("i-bottom-foot").unwrap().rect, foot);
        h.press("i-bottom-cancel");
        h.frame(1.);
        assert!(!h.state().feedback.open);
        h.press("i-bottom-opener");
        h.frame(1.);
        h.press("i-bottom-confirm");
        h.frame(1.);
        assert!(!h.state().feedback.open);
        assert!(!h.state().feedback.message.is_empty());
    }

    #[test]
    fn confirm_scene_compact_reason_and_explicit_action() {
        let mut state = super::super::State::default();
        state.feedback = State::new(69);
        let mut h =
            ui::testing::Harness::new(state, |s, cx| screen(&s.feedback, cx), (1280., 800.), false);
        assert!(h.find("i-confirm").unwrap().rect.h <= 266.5);
        assert!(h.find("i-confirm-reason-text").is_none());
        h.press("i-confirm-reason");
        h.frame(1.);
        assert!(h.find("i-confirm-reason-text").is_some());
        assert_eq!(h.state().feedback.confirm_calls, 0);
        h.key(ui::testing::Key::Escape);
        h.frame(1.);
        assert!(!h.state().feedback.open);
        assert_eq!(h.state().feedback.confirm_calls, 0);
        h.press("i-confirm-open");
        h.frame(1.);
        assert!(h.find("i-confirm-reason-text").is_none());
        h.press("i-confirm-do");
        h.frame(1.);
        assert_eq!(h.state().feedback.confirm_calls, 1);
    }

    #[test]
    fn exclusive_transition_preserves_current_section() {
        let mut s = State::new(48);
        assert!(s.section_open(0));
        s.toggle_exclusive();
        assert!(s.section_open(0));
        s.set_section(1, true);
        assert!(s.section_open(0) && s.section_open(1));
        s.toggle_exclusive();
        assert!(!s.section_open(0) && s.section_open(1));
        s.toggle_exclusive();
        assert!(!s.section_open(0) && s.section_open(1));
        s.set_section(0, true);
        assert!(s.section_open(0) && s.section_open(1));
    }
}

impl Default for State {
    fn default() -> Self {
        Self::new(48)
    }
}
