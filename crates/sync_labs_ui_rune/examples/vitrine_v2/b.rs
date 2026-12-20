//! Five real Rune scenes for the provisional v2-r1 control materials (no approval or persistence).
//! App screens use the neutral public API; Rune is used here only for the example's shell/bridge.

use sync_labs_ui_core::delayed::Delayed;
use sync_labs_ui_rune as ui;
use sync_labs_ui_tokens as tok;

#[derive(Clone, Copy)]
pub enum Scene {
    Button,
    SpeedDial(bool),
    Segmented,
    Switch,
    CheckCircle,
    CheckBox,
    ToggleGroup(bool),
    TransferList(bool),
    InputOtp(bool),
    MessageBubble { failed: bool, disabled: bool },
    ButtonGroup(GroupScene),
    InputGroup(FieldScene),
    Composer(ComposerScene),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GroupScene {
    Normal,
    Split,
    Vertical,
    Disabled,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FieldScene {
    Normal,
    Pending,
    Error,
    Multiline,
    Disabled,
    ErrorDisabled,
    ErrorPending,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ComposerScene {
    Ready,
    Pending,
    Rejected,
}

#[derive(Default)]
struct ComposerDraft {
    draft: ui::TextEdit,
    files: Vec<ui::UploadFile>,
    sent: Vec<(String, Vec<String>)>,
    serial: usize,
    reject_next: bool,
    status: String,
}

impl ComposerDraft {
    fn new(mode: ComposerScene) -> Self {
        let status = if mode == ComposerScene::Pending {
            ui::UploadStatus::Uploading
        } else {
            ui::UploadStatus::Completed
        };
        Self {
            draft: ui::TextEdit::new("Segue o material de exemplo."),
            files: vec![
                ui::UploadFile::new("sample", "notas.txt", Some(320), status)
                    .progress((mode == ComposerScene::Pending).then_some(0.45)),
            ],
            reject_next: mode == ComposerScene::Rejected,
            ..Self::default()
        }
    }

    fn attachments_ready(&self) -> bool {
        let mut seen = std::collections::HashSet::new();
        self.files.iter().all(|file| {
            !file.id.trim().is_empty()
                && seen.insert(&file.id)
                && file.status == ui::UploadStatus::Completed
        })
    }

    fn can_submit(&self) -> bool {
        self.attachments_ready() && (!self.draft.text().trim().is_empty() || !self.files.is_empty())
    }

    fn choose(&mut self) {
        self.serial += 1;
        self.files.push(ui::UploadFile::new(
            format!("chosen-{}", self.serial),
            format!("anexo-{}.txt", self.serial),
            Some(120),
            ui::UploadStatus::Completed,
        ));
        self.status.clear();
    }

    fn submit(&mut self) {
        if !self.can_submit() {
            return;
        }
        if self.reject_next {
            self.reject_next = false;
            self.status = "Envio recusado. Rascunho mantido.".into();
            return;
        }
        self.sent.push((
            self.draft.text().to_owned(),
            self.files.iter().map(|file| file.id.clone()).collect(),
        ));
        self.draft.clear();
        self.files.clear();
        self.status = format!("Envios fict\u{ed}cios aceitos: {}", self.sent.len());
    }

    fn cancel(&mut self) {
        self.draft.clear();
        self.files.clear();
        self.status = "Rascunho cancelado.".into();
    }
}

pub struct State {
    scene: Scene,
    actions: [u32; 3],
    expanded: bool,
    selected: [usize; 3],
    notifications: bool,
    circle_done: [bool; 2],
    timer: Delayed<usize>,
    prepare_pending: bool,
    confirmations: u32,
    checked: bool,
    toggles: [bool; 3],
    transfer_right: [bool; 4],
    transfer_selected: [bool; 4],
    otp: ui::OtpEdit,
    otp_changes: u32,
    group_pressed: Vec<String>,
    split_open: bool,
    split_rect: Option<ui::Rect>,
    price: ui::TextEdit,
    site: ui::TextEdit,
    search: ui::TextEdit,
    note: ui::TextEdit,
    field_actions: u32,
    composer: ComposerDraft,
}

impl State {
    fn new(scene: Scene) -> Self {
        Self {
            scene,
            actions: [0; 3],
            expanded: matches!(scene, Scene::SpeedDial(true)),
            selected: [0; 3],
            notifications: false,
            circle_done: [false; 2],
            timer: Delayed::default(),
            prepare_pending: matches!(scene, Scene::CheckCircle),
            confirmations: 0,
            checked: false,
            toggles: [true, false, true],
            transfer_right: [false, false, false, true],
            transfer_selected: [true, false, false, true],
            otp: ui::OtpEdit::new(
                6,
                if matches!(scene, Scene::InputOtp(true)) {
                    "12"
                } else {
                    ""
                },
            ),
            otp_changes: 0,
            group_pressed: Vec::new(),
            split_open: matches!(scene, Scene::ButtonGroup(GroupScene::Split)),
            split_rect: None,
            price: ui::TextEdit::new("1.250"),
            site: ui::TextEdit::new("sync-labs"),
            search: ui::TextEdit::new(""),
            note: ui::TextEdit::new("Revisar o contrato fictício\nAnexar a planilha de exemplo"),
            field_actions: 0,
            composer: match scene {
                Scene::Composer(mode) => ComposerDraft::new(mode),
                _ => ComposerDraft::default(),
            },
        }
    }

    fn circle_press(&mut self, i: usize, tx: &mut ui::Tx<'_>) {
        if self.circle_done[i] {
            self.circle_done[i] = false; // undo is an app state change, not another confirmation
        } else if !self.timer.cancel(&i) && self.timer.press(i, tx.clock(), 2.) {
            tx.wake_after(2.);
        }
    }

    fn circle_phase(&self, i: usize) -> &'static str {
        if self.circle_done[i] {
            "Concluída"
        } else if self.timer.is_pending(&i) {
            "Aguardando (clique para cancelar)"
        } else {
            "Pendente"
        }
    }
}

fn caption(t: &ui::Theme, value: impl Into<String>) -> ui::Node {
    ui::text(value)
        .style(tok::TYPE.caption)
        .color(t.tone().text2)
        .wrap()
}

fn title(t: &ui::Theme, value: &str) -> ui::Node {
    ui::text(value)
        .style(tok::TYPE.headline)
        .color(t.tone().text)
        .role(ui::Role::Heading)
        .wrap()
}

fn speed_dial<S: AsMut<State> + 'static>(s: &State, t: &ui::Theme) -> ui::Node {
    let mut trigger = ui::Button::accent_round("dial-trigger", &ui::icons::MAIS, "Ações")
        .expanded(s.expanded)
        .on_press(|host: &mut S, _| {
            let state = host.as_mut();
            state.expanded = !state.expanded;
        });
    if s.expanded {
        trigger = trigger.controls("dial-actions");
    }
    let mut panel = ui::col()
        .w_full()
        .gap(tok::SPACE.s)
        .on_escape(|host: &mut S, tx| {
            let state = host.as_mut();
            if state.expanded {
                state.expanded = false;
                tx.focus("dial-trigger");
                true
            } else {
                false
            }
        })
        .child(trigger.build(t));
    if s.expanded {
        panel = panel.child(
            ui::col()
                .key("dial-actions")
                .role(ui::Role::Group)
                .label("Ações rápidas")
                .w_full()
                .max_w(260.)
                .children(
                    [
                        ("create", "Criar tarefa", &ui::icons::TAREFAS),
                        ("search", "Buscar", &ui::icons::BUSCAR),
                        ("review", "Revisar", &ui::icons::PROJETOS),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(i, (id, label, icon))| {
                        ui::Button::row(format!("dial-{id}"), label)
                            .leading_icon(icon)
                            .on_press(move |host: &mut S, tx| {
                                let state = host.as_mut();
                                state.actions[i] += 1;
                                state.expanded = false;
                                tx.focus("dial-trigger");
                            })
                            .build(t)
                    }),
                ),
        );
    }
    panel.child(caption(
        t,
        format!(
            "Criar: {} · Buscar: {} · Revisar: {}",
            s.actions[0], s.actions[1], s.actions[2]
        ),
    ))
}
fn button<S: AsMut<State> + 'static>(s: &State, t: &ui::Theme) -> ui::Node {
    let mut panel = ui::col()
        .gap(tok::SPACE.m)
        .child(
            ui::row()
                .gap(tok::SPACE.s)
                .align(ui::Align::Center)
                .child(
                    ui::Button::accent_round("b-create", &ui::icons::MAIS, "Criar tarefa")
                        .expanded(s.expanded)
                        .controls("b-details")
                        .on_press(|host: &mut S, _| {
                            let s = host.as_mut();
                            s.actions[0] += 1;
                            s.expanded = !s.expanded;
                        })
                        .build(t),
                )
                .child(
                    ui::Button::icon("b-search", &ui::icons::BUSCAR, "Buscar projeto")
                        .on_press(|s: &mut S, _| s.as_mut().actions[1] += 1)
                        .build(t),
                )
                .child(
                    ui::Button::icon("b-disabled", &ui::icons::AJUSTES, "Ajustes indisponíveis")
                        .disabled(true)
                        .build(t),
                ),
        )
        .child(
            ui::Button::task_row("b-review", "Revisar a documentação com um título longo")
                .leading_icon(&ui::icons::PROJETOS)
                .chevron(true)
                .on_press(|s: &mut S, _| s.as_mut().actions[2] += 1)
                .build(t),
        )
        .child(caption(
            t,
            format!(
                "Criar: {} · Buscar: {} · Revisar: {}",
                s.actions[0], s.actions[1], s.actions[2]
            ),
        ));
    if s.expanded {
        panel = panel.child(
            ui::col()
                .key("b-details")
                .role(ui::Role::Group)
                .label("Detalhes")
                .pad(tok::SPACE.m)
                .radius(tok::RADIUS.row)
                .fill(t.tone().tile)
                .child(caption(t, "Nova tarefa do Projeto Alfa (dado fictício)")),
        );
    }
    panel
}

fn segmented<S: AsMut<State> + 'static>(s: &State, t: &ui::Theme) -> ui::Node {
    let q = t.tone();
    let ink = [q.green_text, q.red_text, q.accent_text][s.selected[2].min(2)];
    ui::col()
        .gap(tok::SPACE.m)
        .child(title(t, "Vista"))
        .child(
            ui::Segmented::new("b-view", &["Quadro", "Lista", "Agenda"], s.selected[0])
                .label("Vista")
                .disabled_options(&[2])
                .on_pick(|s: &mut S, i, _| s.as_mut().selected[0] = i)
                .build(t),
        )
        .child(title(t, "Filtro"))
        .child(
            ui::Segmented::new("b-filter", &["Todas", "Em curso"], s.selected[1])
                .label("Filtro")
                .on_pick(|s: &mut S, i, _| s.as_mut().selected[1] = i)
                .build(t),
        )
        .child(title(t, "Status"))
        .child(
            ui::Segmented::new("b-status", &["Ativo", "Revisar", "Pendente"], s.selected[2])
                .label("Status")
                .selected_ink(ink)
                .on_pick(|s: &mut S, i, _| s.as_mut().selected[2] = i)
                .build(t),
        )
        .child(caption(
            t,
            "Use Tab, setas, Home e End. Agenda está desabilitada pelo app.",
        ))
        .child(caption(t, "Sem opções"))
        .child(
            ui::Segmented::new("b-empty", &[] as &[&str], 0)
                .label("Sem opções")
                .build(t),
        )
}

fn switch<S: AsMut<State> + 'static>(s: &State, t: &ui::Theme) -> ui::Node {
    let label = |name: &str, state: &str| {
        ui::col()
            .grow(1.)
            .gap(tok::SPACE.xxs)
            .child(title(t, name))
            .child(caption(t, state))
    };
    ui::col()
        .gap(tok::SPACE.xl)
        .child(
            ui::row()
                .gap(tok::SPACE.m)
                .align(ui::Align::Center)
                .child(label(
                    "Notificações",
                    if s.notifications {
                        "Ligado"
                    } else {
                        "Desligado"
                    },
                ))
                .child(
                    ui::Switch::new("b-notifications", s.notifications, "Receber notificações")
                        .on_toggle(|host: &mut S, _| {
                            let s = host.as_mut();
                            s.notifications = !s.notifications;
                        })
                        .build(t),
                ),
        )
        .child(
            ui::row()
                .gap(tok::SPACE.m)
                .align(ui::Align::Center)
                .child(label("Lembretes", "Indisponível no projeto fictício"))
                .child(
                    ui::Switch::new("b-reminder-disabled", true, "Receber lembretes")
                        .disabled(true)
                        .build(t),
                ),
        )
}

fn circle<S: AsMut<State> + 'static>(s: &State, t: &ui::Theme) -> ui::Node {
    let tasks = ["Revisar material", "Conferir descrição"];
    let mut node = ui::col().gap(tok::SPACE.l);
    for (i, name) in tasks.into_iter().enumerate() {
        node = node.child(
            ui::row()
                .gap(tok::SPACE.m)
                .align(ui::Align::Center)
                .child(
                    ui::CheckCircle::new(
                        format!("b-circle-{i}"),
                        s.circle_done[i],
                        format!("Concluir {name}"),
                    )
                    .pending(s.timer.is_pending(&i))
                    .on_press(move |s: &mut S, tx| s.as_mut().circle_press(i, tx))
                    .build(t),
                )
                .child(
                    ui::col()
                        .grow(1.)
                        .gap(tok::SPACE.xxs)
                        .child(title(t, name))
                        .child(caption(t, s.circle_phase(i))),
                ),
        );
    }
    node.child(
        ui::row()
            .gap(tok::SPACE.m)
            .align(ui::Align::Center)
            .child(
                ui::CheckCircle::new("b-circle-disabled", false, "Tarefa indisponível")
                    .disabled(true)
                    .build(t),
            )
            .child(caption(t, "Indisponível")),
    )
    .child(caption(
        t,
        format!(
            "Janela de cancelamento: 2 segundos. Confirmações: {}",
            s.confirmations
        ),
    ))
}

fn check_box<S: AsMut<State> + 'static>(s: &State, t: &ui::Theme) -> ui::Node {
    ui::col()
        .gap(tok::SPACE.l)
        .child(
            ui::row()
                .gap(tok::SPACE.m)
                .align(ui::Align::Center)
                .child(
                    ui::CheckBox::new("b-checkbox", s.checked, "Marcar tarefa Revisar material")
                        .on_toggle(|host: &mut S, _| {
                            let s = host.as_mut();
                            s.checked = !s.checked;
                        })
                        .build(t),
                )
                .child(
                    ui::col()
                        .grow(1.)
                        .gap(tok::SPACE.xxs)
                        .child(title(t, "Revisar material"))
                        .child(caption(
                            t,
                            if s.checked { "Marcada" } else { "Não marcada" },
                        )),
                ),
        )
        .child(
            ui::row()
                .gap(tok::SPACE.m)
                .align(ui::Align::Center)
                .child(
                    ui::CheckBox::new("b-checkbox-disabled", true, "Item indisponível e marcado")
                        .disabled(true)
                        .build(t),
                )
                .child(caption(t, "Marcada e desabilitada")),
        )
}

fn toggle_group<S: AsMut<State> + 'static>(s: &State, t: &ui::Theme, disabled: bool) -> ui::Node {
    let items = ["Alpha", "Beta", "Gamma"];
    let ids = ["a", "b", "c"];
    let options: Vec<_> = items
        .iter()
        .enumerate()
        .map(|(i, label)| {
            ui::ToggleItem::new(ids[i], *label)
                .selected(s.toggles[i])
                .disabled(disabled || i == 2)
        })
        .collect();
    ui::col()
        .gap(tok::SPACE.m)
        .child(title(t, "Filtros independentes"))
        .child(
            ui::ToggleGroup::new("b-toggle", "Filtros", &options)
                .on_toggle(|host: &mut S, id, next, _| {
                    let index = match id {
                        "a" => 0,
                        "b" => 1,
                        "c" => 2,
                        _ => return,
                    };
                    host.as_mut().toggles[index] = next;
                })
                .build(t),
        )
        .child(caption(
            t,
            format!("Selecionados: {}", s.toggles.iter().filter(|v| **v).count()),
        ))
}

fn input_otp<S: AsMut<State> + 'static>(s: &State, t: &ui::Theme, error: bool) -> ui::Node {
    let mut field = ui::InputOtp::new("b-otp", "Código fictício", &s.otp).on_edit(
        |host: &mut S| &mut host.as_mut().otp,
        |host, _| host.as_mut().otp_changes += 1,
    );
    if error {
        field = field.error("Exemplo de mensagem de validação");
    }
    ui::col()
        .gap(tok::SPACE.m)
        .child(title(t, "Código de demonstração"))
        .child(field.build(t))
        .child(caption(
            t,
            if s.otp.code().is_some() {
                "Completo — sem envio"
            } else {
                "Incompleto — apenas demonstração"
            },
        ))
        .child(caption(t, format!("Alterações: {}", s.otp_changes)))
}
fn message_bubble<S: AsMut<State> + 'static>(
    s: &State,
    t: &ui::Theme,
    failed: bool,
    disabled: bool,
) -> ui::Node {
    let first = ui::MessageBubble::new(
        "b-msg-ana",
        "Ana",
        ui::Markdown::new(
            "b-msg-body-a",
            "**Revisão de amostra**. Dois itens para conferir no quadro de demonstração.",
        )
        .build(t),
    )
    .time("09:42")
    .delivery(ui::MessageDelivery::Delivered)
    .build(t);
    let status = if s.actions[0] > 0 {
        ui::MessageDelivery::Delivered
    } else if failed {
        ui::MessageDelivery::Failed("Amostra indisponível".into())
    } else {
        ui::MessageDelivery::Pending
    };
    let second = ui::MessageBubble::new(
        "b-msg-beto",
        "Beto",
        ui::text("O resultado é ilustrativo; não há envio nem serviço conectado.")
            .key("b-msg-body-b")
            .style(tok::TYPE.body)
            .color(t.tone().text)
            .wrap(),
    )
    .time("09:43")
    .delivery(status)
    .action(
        ui::Button::row(
            "b-msg-action",
            if failed {
                "Repetir amostra"
            } else {
                "Conferir amostra"
            },
        )
        .disabled(disabled)
        .on_press(|host: &mut S, _| host.as_mut().actions[0] += 1)
        .build(t),
    )
    .build(t);
    ui::col()
        .gap(tok::SPACE.m)
        .child(title(t, "Mensagens de demonstração"))
        .child(first)
        .child(second)
        .child(caption(t, format!("Ações locais: {}", s.actions[0])))
}

fn button_group<S: AsMut<State> + 'static>(
    s: &State,
    t: &ui::Theme,
    cx: &ui::Ctx,
    which: GroupScene,
    layer: &mut Vec<ui::Node>,
) -> ui::Node {
    use ui::{ButtonGroup, GroupButton, Ic};
    let press = |host: &mut S, id: &str, _: &mut ui::Tx<'_>| {
        let s = host.as_mut();
        s.group_pressed.push(id.to_owned());
        if id == "more" {
            s.split_open = !s.split_open;
        }
    };
    let off = which == GroupScene::Disabled;
    let align = ButtonGroup::new(
        "b-align",
        "Alinhamento",
        &[
            GroupButton::new("left", "Esquerda"),
            GroupButton::new("center", "Centro"),
            GroupButton::new("right", "Direita"),
        ],
    )
    .disabled(off)
    .on_press(press)
    .build(t);
    let view = ButtonGroup::new(
        "b-view",
        "Vista do painel",
        &[
            GroupButton::new("grid", "Grade").icon_only(Ic::LayoutGrid),
            GroupButton::new("columns", "Dividir em colunas").icon_only(Ic::SplitColumns),
            GroupButton::new("rows", "Dividir em linhas").icon_only(Ic::SplitRows),
            GroupButton::new("full", "Tela cheia")
                .icon_only(Ic::Fullscreen)
                .disabled(true),
        ],
    )
    .disabled(off)
    .on_press(press)
    .build(t);
    let save = if off {
        GroupButton::new("save", "Salvar")
            .icon(Ic::Save)
            .pending("Salvando…")
    } else {
        GroupButton::new("save", "Salvar").icon(Ic::Save)
    };
    let split = ButtonGroup::new(
        "b-split",
        "Salvar documento",
        &[
            save,
            GroupButton::new("more", "Mais opções de salvar")
                .menu(s.split_open)
                .controls("b-split-menu"),
        ],
    )
    .on_press(press)
    .build(t)
    .on_layout(|host: &mut S, rect| host.as_mut().split_rect = Some(rect));
    if s.split_open
        && let Some(r) = s.split_rect
    {
        let back = |host: &mut S, _: &mut ui::Tx<'_>| host.as_mut().split_open = false;
        ui::ContextMenu::new(
            "b-split-menu",
            "Mais opções de salvar",
            // Under the group's start edge; the menu turns inward near the window edge.
            [r.x, r.y + r.h + tok::SPACE.xs],
        )
        .from("b-split-more")
        // C6: the glass paints its opaque colour when the system drops transparency.
        .reduced_transparency(cx.reduced_transparency)
        .reduced_motion(cx.reduced_motion)
        .item(ui::MenuItem::new("copy", "Salvar uma cópia").on_pick(back))
        .item(ui::MenuItem::new("pdf", "Exportar como PDF").on_pick(back))
        .separator()
        .item(ui::MenuItem::new("lock", "Salvar e bloquear").disabled("Sem permissão no exemplo"))
        .on_close(back)
        .build(t, layer);
    }
    let rail = ButtonGroup::new(
        "b-rail",
        "Ferramentas de desenho",
        &[
            GroupButton::new("pointer", "Ponteiro").icon_only(Ic::Pointer),
            GroupButton::new("cross", "Mira").icon_only(Ic::Crosshair),
            GroupButton::new("trend", "Linha de tendência").icon_only(Ic::TrendLine),
            GroupButton::new("text", "Texto").icon_only(Ic::Text),
            GroupButton::new("eraser", "Borracha").icon_only(Ic::Eraser),
        ],
    )
    .vertical(true)
    .on_press(press)
    .build(t);
    let stack = ButtonGroup::new(
        "b-stack",
        "Ordem da camada",
        &[
            GroupButton::new("front", "Trazer para a frente"),
            GroupButton::new("back", "Enviar para trás"),
            GroupButton::new("group", "Agrupar").icon(Ic::Group),
        ],
    )
    .vertical(true)
    .on_press(press)
    .build(t);
    let last = s
        .group_pressed
        .last()
        .map_or("nenhuma".to_owned(), |id| id.clone());
    let body = match which {
        GroupScene::Vertical => ui::row()
            .gap(tok::SPACE.l)
            .wrap_children()
            .child(rail)
            .child(stack),
        _ => ui::col()
            .gap(tok::SPACE.m)
            .child(title(t, "Alinhamento"))
            .child(align)
            .child(title(t, "Vista"))
            .child(view)
            .child(title(t, "Salvar"))
            .child(split),
    };
    ui::col()
        .gap(tok::SPACE.m)
        .child(body)
        .child(caption(t, format!("Última ação: {last}")).role(ui::Role::Status))
}

fn input_group<S: AsMut<State> + 'static>(s: &State, t: &ui::Theme, which: FieldScene) -> ui::Node {
    use ui::{Ic, InputGroup};
    let off = matches!(which, FieldScene::Disabled | FieldScene::ErrorDisabled);
    let clear = |host: &mut S, _: &mut ui::Tx<'_>| {
        let s = host.as_mut();
        s.field_actions += 1;
        s.price = ui::TextEdit::new("");
    };
    let mut price = InputGroup::new("b-price", "Valor da proposta", &s.price)
        .prefix("R$")
        .suffix(",00")
        .action("Limpar valor", Some(Ic::Close))
        .on_action(clear)
        .on_edit(|host: &mut S| &mut host.as_mut().price)
        .disabled(off);
    if matches!(
        which,
        FieldScene::Error | FieldScene::ErrorDisabled | FieldScene::ErrorPending
    ) {
        price = price.error("Valor acima do limite do exemplo");
    }
    if which == FieldScene::ErrorPending {
        price = price.pending("Conferindo…");
    }
    let mut site = InputGroup::new("b-site", "Endereço do site", &s.site)
        .prefix("https://")
        .suffix(".com")
        .on_edit(|host: &mut S| &mut host.as_mut().site)
        .disabled(off);
    if which == FieldScene::Pending {
        site = site.pending("Conferindo…");
    }
    let search = InputGroup::new("b-search", "Nome do painel", &s.search)
        .icon(Ic::Workspace)
        .placeholder("Painel fictício")
        .action("Salvar", None)
        .on_action(|host: &mut S, _| host.as_mut().field_actions += 1)
        .on_edit(|host: &mut S| &mut host.as_mut().search)
        .on_submit(|host: &mut S, _| host.as_mut().field_actions += 1)
        .disabled(off);
    let mut body = ui::col().gap(tok::SPACE.m);
    if which == FieldScene::Multiline {
        body = body.child(title(t, "Nota")).child(
            InputGroup::new("b-note", "Nota da tarefa", &s.note)
                .icon(Ic::Text)
                .action("Enviar", None)
                .on_action(|host: &mut S, _| host.as_mut().field_actions += 1)
                .on_edit(|host: &mut S| &mut host.as_mut().note)
                .multiline(2, 5)
                .build(t),
        );
    } else {
        body = body
            .child(title(t, "Valor"))
            .child(price.build(t))
            .child(title(t, "Site"))
            .child(site.build(t))
            .child(title(t, "Painel"))
            .child(search.build(t));
    }
    body.child(caption(t, format!("Ações do campo: {}", s.field_actions)).role(ui::Role::Status))
}

fn transfer_list<S: AsMut<State> + 'static>(s: &State, t: &ui::Theme, disabled: bool) -> ui::Node {
    let mut lists = [Vec::new(), Vec::new()];
    for (i, name) in ["Leitura", "Edição", "Administração", "Exportação"]
        .into_iter()
        .enumerate()
    {
        lists[usize::from(s.transfer_right[i])].push(
            ui::TransferItem::new(i.to_string(), name)
                .selected(s.transfer_selected[i])
                .disabled(i == 2),
        );
    }
    ui::TransferList::new(
        "transfer",
        "Permissões",
        "Disponíveis",
        "Atribuídas",
        &lists[0],
        &lists[1],
    )
    .disabled(disabled)
    .on_select(|s: &mut S, _, id, selected, _| {
        if let Ok(i) = id.parse::<usize>() {
            s.as_mut().transfer_selected[i] = selected;
        }
    })
    .on_move(|s: &mut S, from, ids, _| {
        let model = s.as_mut();
        for id in ids {
            if let Ok(i) = id.parse::<usize>() {
                model.transfer_right[i] = from == ui::TransferSide::Left;
                model.transfer_selected[i] = false;
            }
        }
    })
    .build(t)
}
fn composer<S: AsMut<State> + 'static>(s: &State, t: &ui::Theme) -> ui::Node {
    let draft = &s.composer;
    let upload = ui::Upload::new("composer-attachments", "Anexos", &draft.files)
        .on_choose(|host: &mut S, _| host.as_mut().composer.choose())
        .on_remove(|host: &mut S, id, _| {
            let draft = &mut host.as_mut().composer;
            draft.files.retain(|file| file.id != id);
            draft.status.clear();
        })
        .on_cancel(|host: &mut S, id, _| {
            if let Some(file) = host
                .as_mut()
                .composer
                .files
                .iter_mut()
                .find(|file| file.id == id)
            {
                file.status = ui::UploadStatus::Cancelled;
            }
        });
    let can_prepare = draft.files.iter().any(|file| {
        matches!(
            file.status,
            ui::UploadStatus::Queued | ui::UploadStatus::Uploading
        )
    });
    let status = if !draft.attachments_ready() {
        "Prepare ou remova os anexos antes de enviar."
    } else if !draft.status.is_empty() {
        &draft.status
    } else if !draft.can_submit() {
        "Escreva uma mensagem ou anexe um arquivo."
    } else {
        "Rascunho pronto."
    };
    let mut body = ui::col()
        .key("composer")
        .role(ui::Role::Group)
        .label("Compor mensagem")
        .w_full()
        .gap(tok::SPACE.m)
        .child(title(t, "Mensagem"))
        .child(
            ui::InputGroup::new("composer-text", "Mensagem", &draft.draft)
                .multiline(2, 5)
                .placeholder("Escreva sua mensagem")
                .on_edit(|host: &mut S| &mut host.as_mut().composer.draft)
                .on_submit(|host: &mut S, _| host.as_mut().composer.submit())
                .build(t),
        )
        .child(upload.build(t));
    if can_prepare {
        body = body.child(
            ui::Button::row("composer-prepare", "Concluir preparo fict\u{ed}cio")
                .on_press(|host: &mut S, _| {
                    for file in &mut host.as_mut().composer.files {
                        if matches!(
                            file.status,
                            ui::UploadStatus::Queued | ui::UploadStatus::Uploading
                        ) {
                            file.status = ui::UploadStatus::Completed;
                            file.progress = Some(1.);
                        }
                    }
                })
                .build(t),
        );
    }
    body.child(
        ui::Button::primary_row("composer-submit", "Enviar")
            .disabled(!draft.can_submit())
            .on_press(|host: &mut S, _| host.as_mut().composer.submit())
            .build(t),
    )
    .child(
        ui::Button::row("composer-cancel", "Cancelar rascunho")
            .on_press(|host: &mut S, _| host.as_mut().composer.cancel())
            .build(t),
    )
    .child(
        caption(t, status)
            .key("composer-status")
            .role(ui::Role::Status),
    )
    .child(caption(t, "Enter envia; Shift+Enter cria uma linha."))
}

pub fn view<S: AsMut<State> + 'static>(s: &State, cx: &ui::Ctx) -> ui::Node {
    let t = ui::Theme::new(cx.system_dark, ui::Accent::Blue);
    let mut layer = Vec::new();
    let (name, piece) = match s.scene {
        Scene::Button => ("01 · Button", button::<S>(s, &t)),
        Scene::SpeedDial(_) => ("SpeedDial", speed_dial::<S>(s, &t)),
        Scene::Segmented => ("02 · Segmented", segmented::<S>(s, &t)),
        Scene::Switch => ("03 · Switch", switch::<S>(s, &t)),
        Scene::CheckCircle => ("04 · CheckCircle", circle::<S>(s, &t)),
        Scene::CheckBox => ("05 · CheckBox", check_box::<S>(s, &t)),
        Scene::TransferList(disabled) => ("89 · TransferList", transfer_list::<S>(s, &t, disabled)),
        Scene::ToggleGroup(disabled) => ("81 · ToggleGroup", toggle_group::<S>(s, &t, disabled)),
        Scene::InputOtp(error) => ("82 · InputOtp", input_otp::<S>(s, &t, error)),
        Scene::MessageBubble { failed, disabled } => (
            "83 · MessageBubble",
            message_bubble::<S>(s, &t, failed, disabled),
        ),
        Scene::ButtonGroup(which) => (
            "86 · ButtonGroup",
            button_group::<S>(s, &t, cx, which, &mut layer),
        ),
        Scene::InputGroup(which) => ("87 · InputGroup", input_group::<S>(s, &t, which)),
        Scene::Composer(_) => ("Compor mensagem", composer::<S>(s, &t)),
    };
    let page = ui::col()
        .key("v2-controls-root")
        .w_full()
        .h_full()
        .fill(t.tone().page)
        .pad(tok::SPACE.xxl)
        .gap(tok::SPACE.l)
        .child(
            ui::text(name)
                .style(tok::TYPE.large_title)
                .color(t.tone().text)
                .role(ui::Role::Heading),
        )
        .child(caption(
            &t,
            "Sync Labs UI · Candidata provisória · Sem voto",
        ))
        .child(
            ui::col()
                .w_full()
                .max_w(640.)
                .gap(tok::SPACE.l)
                .pad(tok::SPACE.l)
                .radius(tok::RADIUS.card)
                .fill(t.tone().card)
                .border(1., t.tone().sep)
                .child(piece),
        );
    let page = if matches!(s.scene, Scene::Composer(_)) {
        page.scroll_y()
    } else {
        page
    };
    if layer.is_empty() {
        page
    } else {
        ui::root(page, layer)
    }
}

pub fn poll(s: &mut State, now: f64, tx: &mut ui::Tx<'_>) -> bool {
    let mut changed = false;
    if s.prepare_pending {
        // Start the second fictional task in its cancellable wait on the app's first poll.
        s.prepare_pending = false;
        s.timer.press(1, now, 2.);
        tx.wake_after(2.);
        changed = true;
    }
    for i in s.timer.due(now) {
        s.circle_done[i] = true;
        s.confirmations += 1;
        changed = true;
    }
    changed
}

impl AsMut<State> for State {
    fn as_mut(&mut self) -> &mut State {
        self
    }
}

impl Default for State {
    fn default() -> Self {
        Self::new(Scene::Button)
    }
}

type SceneSetup = (&'static str, fn(&mut State));
pub const SCENES: &[SceneSetup] = &[
    ("v2-01-button", |s| *s = State::new(Scene::Button)),
    ("v2-01-button-speed-dial", |s| {
        *s = State::new(Scene::SpeedDial(false))
    }),
    ("v2-01-button-speed-dial-open", |s| {
        *s = State::new(Scene::SpeedDial(true))
    }),
    ("v2-02-segmented", |s| *s = State::new(Scene::Segmented)),
    ("v2-03-switch", |s| *s = State::new(Scene::Switch)),
    ("v2-04-check-circle", |s| {
        *s = State::new(Scene::CheckCircle)
    }),
    ("v2-05-check-box", |s| *s = State::new(Scene::CheckBox)),
    ("v2-89-transfer-list", |s| {
        *s = State::new(Scene::TransferList(false))
    }),
    ("v2-89-transfer-list-disabled", |s| {
        *s = State::new(Scene::TransferList(true))
    }),
    ("v2-81-toggle-group", |s| {
        *s = State::new(Scene::ToggleGroup(false))
    }),
    ("v2-81-toggle-group-disabled", |s| {
        *s = State::new(Scene::ToggleGroup(true))
    }),
    ("v2-82-input-otp", |s| {
        *s = State::new(Scene::InputOtp(false))
    }),
    ("v2-82-input-otp-error", |s| {
        *s = State::new(Scene::InputOtp(true))
    }),
    ("v2-83-message-bubble", |s| {
        *s = State::new(Scene::MessageBubble {
            failed: false,
            disabled: false,
        })
    }),
    ("v2-83-message-bubble-failed", |s| {
        *s = State::new(Scene::MessageBubble {
            failed: true,
            disabled: false,
        })
    }),
    ("v2-83-message-bubble-disabled", |s| {
        *s = State::new(Scene::MessageBubble {
            failed: true,
            disabled: true,
        })
    }),
    ("v2-86-button-group", |s| {
        *s = State::new(Scene::ButtonGroup(GroupScene::Normal))
    }),
    ("v2-86-button-group-split", |s| {
        *s = State::new(Scene::ButtonGroup(GroupScene::Split))
    }),
    ("v2-86-button-group-vertical", |s| {
        *s = State::new(Scene::ButtonGroup(GroupScene::Vertical))
    }),
    ("v2-86-button-group-disabled", |s| {
        *s = State::new(Scene::ButtonGroup(GroupScene::Disabled))
    }),
    ("v2-87-input-group", |s| {
        *s = State::new(Scene::InputGroup(FieldScene::Normal))
    }),
    ("v2-87-input-group-pending", |s| {
        *s = State::new(Scene::InputGroup(FieldScene::Pending))
    }),
    ("v2-87-input-group-error", |s| {
        *s = State::new(Scene::InputGroup(FieldScene::Error))
    }),
    ("v2-87-input-group-multiline", |s| {
        *s = State::new(Scene::InputGroup(FieldScene::Multiline))
    }),
    ("v2-87-input-group-disabled", |s| {
        *s = State::new(Scene::InputGroup(FieldScene::Disabled))
    }),
    ("v2-87-input-group-error-disabled", |s| {
        *s = State::new(Scene::InputGroup(FieldScene::ErrorDisabled))
    }),
    ("v2-87-input-group-error-pending", |s| {
        *s = State::new(Scene::InputGroup(FieldScene::ErrorPending))
    }),
    ("v2-87-input-group-composer", |s| {
        *s = State::new(Scene::Composer(ComposerScene::Ready))
    }),
    ("v2-87-input-group-composer-pending", |s| {
        *s = State::new(Scene::Composer(ComposerScene::Pending))
    }),
    ("v2-87-input-group-composer-rejected", |s| {
        *s = State::new(Scene::Composer(ComposerScene::Rejected))
    }),
];

#[cfg(test)]
mod composer_tests {
    use super::*;
    use ui::testing::{Harness, Key};

    fn start(mode: ComposerScene) -> Harness<State> {
        Harness::new(
            State::new(Scene::Composer(mode)),
            view::<State>,
            (600., 1200.),
            false,
        )
    }

    #[test]
    fn composer_text_attachment_and_rejection_use_same_host_guard() {
        let mut h = start(ComposerScene::Ready);
        h.update(|s, _| {
            s.composer.draft.clear();
            s.composer.files.clear();
        });
        h.frame(0.);
        h.press("composer-submit");
        assert!(h.state().composer.sent.is_empty());
        h.press("composer-text-input");
        h.paste("  ");
        h.key(Key::Enter);
        h.frame(0.);
        assert!(h.state().composer.sent.is_empty());
        h.paste("Hello");
        h.key(Key::ShiftEnter);
        h.paste("World");
        h.frame(0.);
        assert_eq!(h.state().composer.draft.text(), "  Hello\nWorld");
        h.key(Key::Enter);
        h.frame(0.);
        assert_eq!(
            h.state().composer.sent[0],
            ("  Hello\nWorld".into(), Vec::new())
        );
        assert_eq!(h.state().composer.draft.text(), "");
        h.press("composer-attachments-choose");
        assert_eq!(h.state().composer.files.len(), 1);
        let id = h.state().composer.files[0].id.clone();
        h.update(|s, _| s.composer.reject_next = true);
        h.frame(0.);
        h.press("composer-submit");
        assert_eq!(h.state().composer.sent.len(), 1);
        assert_eq!(h.state().composer.files[0].id, id);
        assert!(h.find("composer-status").unwrap().text.contains("mantido"));
        h.press("composer-submit");
        assert_eq!(h.state().composer.sent[1], ("".into(), vec![id]));
        assert!(h.state().composer.files.is_empty());
    }

    #[test]
    fn composer_rejected_preserves_mixed_payload_and_pending_can_be_prepared() {
        let mut rejected = start(ComposerScene::Rejected);
        let original = rejected.state().composer.draft.text().to_owned();
        rejected.press("composer-submit");
        assert_eq!(rejected.state().composer.draft.text(), original);
        assert_eq!(rejected.state().composer.files[0].id, "sample");
        assert!(rejected.state().composer.sent.is_empty());
        rejected.update(|_, tx| tx.focus("composer-submit"));
        rejected.key(Key::Space);
        rejected.frame(0.);
        assert_eq!(
            rejected.state().composer.sent[0],
            (original, vec!["sample".into()])
        );

        let mut pending = start(ComposerScene::Pending);
        assert!(
            pending
                .find("composer-attachments-file-sample-progress")
                .is_some()
        );
        pending.press("composer-prepare");
        assert_eq!(
            pending.state().composer.files[0].status,
            ui::UploadStatus::Completed
        );
        pending.press("composer-submit");
        assert_eq!(pending.state().composer.sent.len(), 1);
    }

    #[test]
    fn composer_invalid_attachment_ids_block_submission() {
        let mut draft = ComposerDraft::new(ComposerScene::Ready);
        for id in ["sample", " "] {
            draft.files.push(ui::UploadFile::new(
                id,
                "invalid.txt",
                None,
                ui::UploadStatus::Completed,
            ));
            assert!(!draft.can_submit());
            draft.submit();
            assert!(draft.sent.is_empty());
            assert_eq!(draft.files.len(), 2);
            draft.files.pop();
        }
        assert!(draft.can_submit());
    }

    #[test]
    fn composer_pending_error_remove_and_cancel_preserve_host_contract() {
        let mut h = start(ComposerScene::Pending);
        assert_eq!(h.find("composer-text-input").unwrap().role, "textbox");
        for status in [
            ui::UploadStatus::Queued,
            ui::UploadStatus::Uploading,
            ui::UploadStatus::Error("Offline".into()),
            ui::UploadStatus::Cancelled,
        ] {
            h.update(|s, _| s.composer.files[0].status = status);
            h.frame(0.);
            h.press("composer-submit");
            h.press("composer-text-input");
            h.key(Key::Enter);
            h.frame(0.);
            assert!(h.state().composer.sent.is_empty());
        }
        let id = h.state().composer.files[0].id.clone();
        h.press(&format!("composer-attachments-remove-{id}"));
        assert!(h.state().composer.files.is_empty());
        h.press("composer-submit");
        assert_eq!(h.state().composer.sent.len(), 1);
        h.press("composer-attachments-choose");
        h.press("composer-text-input");
        h.paste("discard");
        h.press("composer-cancel");
        assert!(h.state().composer.files.is_empty());
        assert!(h.state().composer.draft.text().is_empty());
        assert_eq!(h.state().composer.sent.len(), 1);
    }
}
