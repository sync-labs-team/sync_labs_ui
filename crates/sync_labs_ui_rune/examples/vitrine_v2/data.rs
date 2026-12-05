use rune as r;
use std::rc::Rc;
use sync_labs_ui_rune as ui;
use sync_labs_ui_tokens as tok;

pub(crate) struct State {
    scene: u8,
    applied: ui::TablePresentation,
    draft: ui::TablePresentation,
    sort: Option<ui::Sort>,
    selected: Vec<String>,
    table_state: ui::TableState,
    large_rows: Option<Rc<[ui::Row]>>,
    board: Vec<Vec<String>>,
    interaction: ui::BoardInteraction,
    group: String,
    variant: usize,
    chip: bool,
    removed: bool,
    viewport: ui::Viewport,
    pan: ui::GraphPan,
    graph: String,
    members: bool,
    message: String,
}
impl State {
    pub(crate) fn new(scene: u8) -> Self {
        Self {
            scene,
            applied: ui::TablePresentation::default(),
            draft: ui::TablePresentation::default(),
            sort: None,
            selected: Vec::new(),
            table_state: ui::TableState::Ready,
            large_rows: None,
            board: vec![vec!["a".into(), "b".into()], vec!["c".into()], vec![]],
            interaction: ui::BoardInteraction::default(),
            group: String::new(),
            variant: 0,
            chip: false,
            removed: false,
            viewport: ui::Viewport::default(),
            pan: ui::GraphPan::default(),
            graph: String::new(),
            members: false,
            message: String::new(),
        }
    }
    pub(crate) fn virtual_table() -> Self {
        let mut s = Self::new(39);
        s.large_rows = Some(
            (0..10_000)
                .map(|i| {
                    ui::Row::new(
                        format!("r{i:05}"),
                        vec![
                            format!("Item {i:05}"),
                            i.to_string(),
                            format!("Grupo {}", i % 10),
                            ["Atual", "Atrasado", "Ausente"][i % 3].into(),
                        ],
                    )
                })
                .collect::<Vec<_>>()
                .into(),
        );
        s
    }
    fn settings(&mut self, edit: ui::PresentationEdit) {
        let schema: Vec<_> = columns().iter().map(ui::Column::spec).collect();
        match edit {
            ui::PresentationEdit::Apply => {
                self.applied = self.draft.clone();
                self.message = "Configuração aplicada".into();
            }
            ui::PresentationEdit::Cancel => {
                self.draft = self.applied.clone();
                self.message = "Prévia cancelada".into();
            }
            ui::PresentationEdit::Reset => {
                self.draft = ui::TablePresentation::default();
                self.message = "Prévia restaurada".into();
            }
            edit => {
                if let Ok(p) = self.draft.clone().edited(edit, &schema) {
                    self.draft = p;
                    self.message = "Prévia desta instância".into();
                }
            }
        }
    }
    fn move_card(&mut self, id: String, dest: String, index: usize) {
        let Ok(dest) = dest.parse::<usize>() else {
            return;
        };
        let Some(source) = self.board.iter().position(|c| c.contains(&id)) else {
            return;
        };
        if dest >= self.board.len() || dest == source {
            return;
        }
        self.board[source].retain(|x| x != &id);
        let at = index.min(self.board[dest].len());
        self.board[dest].insert(at, id.clone());
        self.message = format!("Cartão {id} movido");
    }
}
fn columns() -> [ui::Column; 4] {
    [
        ui::Column::new("name", "Nome").mandatory(true).width(160.),
        ui::Column::new("qty", "Quantidade")
            .mandatory(true)
            .width(112.)
            .align(ui::CellAlign::End),
        ui::Column::new("group", "Grupo").width(124.),
        ui::Column::new("state", "Estado").width(130.),
    ]
}
fn rows() -> Vec<ui::Row> {
    vec![
        ui::Row::new(
            "a",
            vec![
                "Item Alfa".into(),
                "0".into(),
                "Grupo A".into(),
                "Atual".into(),
            ],
        ),
        ui::Row::new(
            "b",
            vec![
                "Item Beta".into(),
                "12".into(),
                "Grupo B".into(),
                "Atrasado".into(),
            ],
        ),
        ui::Row::new(
            "c",
            vec![
                "Item Gama".into(),
                "Ausente".into(),
                "Grupo A".into(),
                "Ausente".into(),
            ],
        ),
    ]
}
fn caption(t: &ui::Theme, s: impl Into<String>) -> ui::Node {
    ui::text(s).color(t.tone().text).wrap()
}
fn action(
    t: &ui::Theme,
    key: &str,
    label: &str,
    f: impl Fn(&mut State, &mut ui::Tx<'_>) + 'static,
) -> ui::Node {
    ui::Button::row(key, label)
        .on_press(move |s: &mut super::State, tx| f(&mut s.data, tx))
        .build(t)
}
fn next(t: &ui::Theme, key: &str, label: &str, max: usize) -> ui::Node {
    action(t, key, label, move |s, _| s.variant = (s.variant + 1) % max)
}
fn screen(s: &State, cx: &ui::Ctx) -> ui::Node {
    let t = ui::Theme::new(cx.system_dark, ui::Accent::Blue);
    let title = match s.scene {
        39 => "DataTable",
        40 => "Board",
        41 => "CardList",
        42 => "Stat / KPI",
        43 => "Badge / StatusPill",
        44 => "Chip",
        45 => "Timeline",
        46 => "GraphView",
        47 => "AvatarGroup",
        52 => "Divider",
        _ => "Data",
    };
    let mut body = ui::col().gap(tok::SPACE.l).w_full();
    let mut layer = Vec::new();
    match s.scene {
        39 if s.large_rows.is_some() => {
            let cols = columns();
            body = body
                .child(caption(
                    &t,
                    "10.000 registros fictícios · janela de linhas delimitada",
                ))
                .child(
                    ui::DataTable::from_shared_rows(
                        "h-virtual-table",
                        &cols,
                        s.large_rows.as_ref().unwrap().clone(),
                    )
                    .virtual_rows::<super::State>(320.)
                    .banded()
                    .label("Registros fictícios")
                    .selected(&s.selected)
                    .sort(s.sort.clone())
                    .on_select(|root: &mut super::State, id, _| {
                        root.data.selected = vec![id.clone()];
                        root.data.message = format!("Selecionado {id}");
                    })
                    .on_sort(|root: &mut super::State, id, direction, _| {
                        let s = &mut root.data;
                        if let Some(index) = columns().iter().position(|c| c.id == id) {
                            let mut ordered = s.large_rows.as_ref().unwrap().to_vec();
                            ordered.sort_by(|a, b| {
                                let ordering = a.cells[index].cmp(&b.cells[index]);
                                if direction == ui::SortDirection::Descending {
                                    ordering.reverse()
                                } else {
                                    ordering
                                }
                            });
                            s.large_rows = Some(ordered.into());
                            s.sort = Some(ui::Sort {
                                column: id,
                                direction,
                            });
                        }
                    })
                    .build(&t),
                );
        }
        39 => {
            let cols = columns();
            let mut items = if s.variant == 1 { Vec::new() } else { rows() };
            if let Some(sort) = &s.sort
                && let Some(i) = cols.iter().position(|c| c.id == sort.column)
            {
                items.sort_by(|a, b| {
                    let o = a.cells[i].cmp(&b.cells[i]);
                    if sort.direction == ui::SortDirection::Descending {
                        o.reverse()
                    } else {
                        o
                    }
                });
            }
            body = body
                .child(caption(&t, "Instância A · apresentação editável"))
                .child(
                    ui::DataTable::new("h-table", &cols, &items)
                        .banded()
                        .label("Dados fictícios A")
                        .selected(&s.selected)
                        .sort(s.sort.clone())
                        .state(s.table_state.clone())
                        .presentation(&s.draft)
                        .presentation_controls(true)
                        .on_select(|root: &mut super::State, id, _| {
                            let s = &mut root.data;
                            s.selected = vec![id.clone()];
                            s.message = format!("Selecionado {id}");
                        })
                        .on_sort(|root: &mut super::State, column, direction, _| {
                            let s = &mut root.data;
                            s.sort = Some(ui::Sort { column, direction })
                        })
                        .on_presentation(|root: &mut super::State, edit, _| {
                            let s = &mut root.data;
                            s.settings(edit)
                        })
                        .build(&t),
                )
                .child(next(&t, "h-table-empty", "Alternar lista vazia", 2))
                .child(action(
                    &t,
                    "h-table-state",
                    "Alternar carregando / erro / pronto",
                    |s, _| {
                        s.table_state = match &s.table_state {
                            ui::TableState::Ready => ui::TableState::Loading,
                            ui::TableState::Loading => {
                                ui::TableState::Error("Falha fictícia".into())
                            }
                            ui::TableState::Error(_) => ui::TableState::Ready,
                        }
                    },
                ))
                .child(caption(&t, "Instância B · independente"))
                .child(
                    ui::DataTable::new(
                        "h-table-b",
                        &cols[..2],
                        &[ui::Row::new("demo", vec!["DEMO B".into(), "8".into()])],
                    )
                    .banded()
                    .build(&t),
                );
        }
        40 => {
            let cols = s
                .board
                .iter()
                .enumerate()
                .map(|(i, ids)| {
                    ui::BoardColumn::new(
                        i.to_string(),
                        ["Pendente", "Em revisão", "Concluído"][i],
                        ids.iter()
                            .map(|id| {
                                ui::BoardCard::new(
                                    id.clone(),
                                    format!("Item {id}"),
                                    caption(&t, format!("Cartão sintético {id}")),
                                )
                            })
                            .collect(),
                    )
                })
                .collect();
            body = body.child(
                ui::Board::new("h-board", cols)
                    .interaction(&s.interaction, |root: &mut super::State| {
                        let s = &mut root.data;
                        &mut s.interaction
                    })
                    .reduced_motion(cx.reduced_motion)
                    .on_move(|root: &mut super::State, id, from, index, _| {
                        let s = &mut root.data;
                        s.move_card(id, from, index)
                    })
                    .on_open(|root: &mut super::State, id, _| {
                        let s = &mut root.data;
                        s.message = format!("Aberto {id}")
                    })
                    .build_in(&t, &mut layer),
            );
        }
        41 => {
            body = body.child(
                ui::GroupedCardList::new(
                    "h-cards",
                    vec![
                        ui::Group::new(
                            "alpha",
                            "Grupo Alfa",
                            vec![
                                ui::CardListItem::new(
                                    "a",
                                    "Cartão A",
                                    caption(&t, "Cartão A · detalhe fictício"),
                                )
                                .description("Detalhe fictício: revisão pendente"),
                                ui::CardListItem::new(
                                    "b",
                                    "Cartão B",
                                    caption(&t, "Cartão B · somente leitura"),
                                )
                                .passive(true),
                            ],
                        ),
                        ui::Group::new("beta", "Grupo Beta", vec![]),
                    ],
                )
                .selected(Some(&s.group))
                .on_pick(|root: &mut super::State, id, _| {
                    let s = &mut root.data;
                    s.group = id
                })
                .build(&t),
            );
        }
        42 => {
            let value = ["12", "0", "-8", "0", "99999999999"][s.variant];
            let mut stat = ui::Stat::new("h-stat", "Itens fictícios", value)
                .detail("Métrica somente demonstrativa")
                .trend(Some(ui::Trend::new(ui::TrendDirection::Up, "mais 3 itens")))
                .freshness(if s.variant == 4 {
                    ui::Freshness::Stale
                } else if s.variant == 3 {
                    ui::Freshness::Missing
                } else {
                    ui::Freshness::Current
                })
                .origin("DEMO local", "09:41");
            if s.variant == 3 {
                stat = stat.missing();
            }
            body = body.child(stat.build(&t)).child(next(
                &t,
                "h-stat-next",
                "Alternar estado e valor",
                5,
            ));
        }
        43 => {
            let states = [
                ui::Freshness::Current,
                ui::Freshness::Stale,
                ui::Freshness::Missing,
                ui::Freshness::Loading,
                ui::Freshness::Error,
                ui::Freshness::Offline,
            ];
            let f = states[s.variant];
            body = body
                .child(
                    ui::StatusPill::new("h-status", "Fonte fictícia", ui::StatusKind::Neutral)
                        .outlined()
                        .freshness(f)
                        .value(
                            if matches!(
                                f,
                                ui::Freshness::Missing
                                    | ui::Freshness::Loading
                                    | ui::Freshness::Error
                                    | ui::Freshness::Offline
                            ) {
                                None
                            } else {
                                Some("0")
                            },
                        )
                        .origin("DEMO local", "09:41")
                        .build(&t),
                )
                .child(next(&t, "h-status-next", "Alternar frescor", 6))
                .child(
                    ui::row()
                        .wrap_children()
                        .gap(8.)
                        .child(
                            ui::Badge::new("h-success", "Sucesso", ui::StatusKind::Success)
                                .outlined()
                                .build(&t),
                        )
                        .child(
                            ui::Badge::new("h-warning", "Atenção", ui::StatusKind::Warn)
                                .outlined()
                                .build(&t),
                        )
                        .child(
                            ui::Badge::new("h-error", "Erro", ui::StatusKind::Error)
                                .outlined()
                                .build(&t),
                        ),
                );
        }
        44 => {
            body = body.child(
                ui::row()
                    .wrap_children()
                    .gap(8.)
                    .child(ui::Chip::new("h-chip-passive", "Projeto Alfa").build(&t))
                    .child(
                        ui::Chip::new("h-chip-filter", "Ativos")
                            .selected(s.chip)
                            .on_toggle(|root: &mut super::State, v, _| {
                                let s = &mut root.data;
                                s.chip = v
                            })
                            .build(&t),
                    )
                    .child(
                        ui::Chip::new("h-chip-off", "Indisponível")
                            .disabled(true)
                            .on_toggle(|root: &mut super::State, v, _| {
                                let s = &mut root.data;
                                s.chip = v
                            })
                            .build(&t),
                    ),
            );
            if !s.removed {
                body = body.child(
                    ui::Chip::new("h-chip-remove", "Etiqueta removível")
                        .on_remove(|root: &mut super::State, _| {
                            let s = &mut root.data;
                            s.removed = true
                        })
                        .build(&t),
                );
            }
            body = body.child(action(&t, "h-chip-reset", "Restaurar", |s, _| {
                s.removed = false
            }));
        }
        45 => {
            let items = [
                ui::TimelineItem::new("a", "Revisão concluída", "10:03")
                    .detail("Evento fictício, sem fonte externa")
                    .status("Concluído", ui::StatusKind::Success),
                ui::TimelineItem::new("b", "Aguardando", "09:41")
                    .detail("Descrição longa para observar quebra do texto em coluna estreita")
                    .status("Pendente", ui::StatusKind::Warn),
            ];
            body = body
                .child(
                    ui::Timeline::new("h-timeline", if s.variant == 1 { &[] } else { &items })
                        .selected(Some(&s.group))
                        .on_pick(|root: &mut super::State, id, _| {
                            let s = &mut root.data;
                            s.group = id
                        })
                        .build(&t),
                )
                .child(next(&t, "h-time-empty", "Alternar histórico vazio", 2));
        }
        46 => {
            let nodes = [
                ui::GraphNode::new("a", "Nó A", 60., 55.),
                ui::GraphNode::new("b", "Nó B", 190., 55.),
                ui::GraphNode::new("c", "Nó C", 60., 150.),
                ui::GraphNode::new("d", "Nó D", 190., 150.),
            ];
            let edges = [
                ui::GraphEdge::new("a", "b"),
                ui::GraphEdge::new("a", "c"),
                ui::GraphEdge::new("b", "d"),
                ui::GraphEdge::new("c", "d"),
            ];
            body = body
                .child(
                    ui::GraphView::new("h-graph", &nodes, &edges)
                        .viewport(s.viewport)
                        .selected(Some(&s.graph))
                        .pan_state(|root: &mut super::State| {
                            let s = &mut root.data;
                            &mut s.pan
                        })
                        .on_viewport(|root: &mut super::State, v, _| {
                            let s = &mut root.data;
                            s.viewport = v
                        })
                        .on_pick(|root: &mut super::State, id, _| {
                            let s = &mut root.data;
                            s.graph = id
                        })
                        .build(&t),
                )
                .child(caption(&t, format!("Nó selecionado: {}", s.graph)));
        }
        47 => {
            let members = [
                ui::AvatarMember::new("a", "Ana", ui::AvatarKind::Person),
                ui::AvatarMember::new("b", "Bia", ui::AvatarKind::Person),
                ui::AvatarMember::new("c", "Caio", ui::AvatarKind::Agent),
                ui::AvatarMember::new("d", "Dora", ui::AvatarKind::Person),
            ];
            body = body
                .child(
                    ui::AvatarGroup::new("h-avatars", &members)
                        .max_visible([1, 3, 5][s.variant])
                        .expanded(s.members)
                        .on_members(|root: &mut super::State, _| {
                            let s = &mut root.data;
                            s.members = !s.members
                        })
                        .build(&t),
                )
                .child(next(&t, "h-avatar-count", "Alternar limite", 3))
                .child(ui::AvatarGroup::new("h-avatars-empty", &[]).build(&t));
        }
        52 => {
            body = body
                .child(caption(&t, "Grupo Alfa"))
                .child(
                    ui::Divider::new("h-horizontal", ui::DividerOrientation::Horizontal)
                        .semantic(true)
                        .build(&t),
                )
                .child(
                    ui::row()
                        .h(90.)
                        .gap(16.)
                        .child(caption(&t, "Grupo Beta"))
                        .child(
                            ui::Divider::new("h-vertical", ui::DividerOrientation::Vertical)
                                .semantic(true)
                                .build(&t),
                        )
                        .child(caption(&t, "Grupo Gama")),
                );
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
pub(crate) fn view(s: &super::State, cx: &mut r::Cx<super::State>) -> r::El {
    let s = &s.data;
    ui::bridge::el(screen(s, &ui::bridge::ctx(cx)))
}

impl Default for State {
    fn default() -> Self {
        Self::new(39)
    }
}
