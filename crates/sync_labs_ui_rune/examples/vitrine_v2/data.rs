use rune as r;
use std::rc::Rc;
use sync_labs_ui_rune as ui;
use sync_labs_ui_tokens as tok;

struct WindowedDemo {
    columns: Vec<ui::Column>,
    master: Rc<[ui::Row]>,
    shown: Rc<[ui::Row]>,
    query: ui::TextEdit,
    applied: String,
}

impl WindowedDemo {
    fn new() -> Self {
        let columns = (0..1000)
            .map(|i| ui::Column::new(format!("c{i:04}"), format!("Coluna {i:04}")).width(104.))
            .collect();
        let master: Rc<[ui::Row]> = (0..1000)
            .map(|i| {
                ui::Row::new(
                    format!("r{i:04}"),
                    (0..1000).map(|j| format!("{i:04}/{j:04}")).collect(),
                )
            })
            .collect::<Vec<_>>()
            .into();
        Self {
            columns,
            shown: master.clone(),
            master,
            query: ui::TextEdit::new(""),
            applied: String::new(),
        }
    }

    fn refresh(&mut self, sort: Option<&ui::Sort>) {
        if self.applied.is_empty() && sort.is_none() {
            self.shown = self.master.clone();
            return;
        }
        let mut rows = self
            .master
            .iter()
            .filter(|r| r.id.contains(&self.applied))
            .cloned()
            .collect::<Vec<_>>();
        if let Some(sort) = sort
            && let Some(index) = self.columns.iter().position(|c| c.id == sort.column)
        {
            rows.sort_by(|a, b| {
                let ordering = a.cells[index].cmp(&b.cells[index]);
                if sort.direction == ui::SortDirection::Descending {
                    ordering.reverse()
                } else {
                    ordering
                }
            });
        }
        self.shown = rows.into();
    }
}

struct FilterDemo {
    master: Rc<[ui::Row]>,
    query: ui::TextEdit,
    applied: String,
    group_zero: bool,
    filter_error: String,
    revision: u64,
    session: Option<(ui::CellAddress, u64)>,
    cell_draft: ui::TextEdit,
    cell_error: String,
}

struct TraceEvent {
    item: ui::TimelineItem,
    source: &'static str,
    payload: String,
    attachments: Vec<String>,
}

struct TraceState {
    events: Vec<TraceEvent>,
    selected: Option<String>,
    expanded: bool,
    copied: Option<(String, String)>,
    serial: usize,
}

impl TraceState {
    fn new(empty: bool) -> Self {
        let events = if empty {
            Vec::new()
        } else {
            vec![
                TraceEvent {
                    item: ui::TimelineItem::new("input", "Entrada recebida", "10:03")
                        .detail("Contexto de exemplo")
                        .status("Conclu\u{ed}do", ui::StatusKind::Success),
                    source: "Host local",
                    payload: r#"{"type":"input","reference":"sample-1"}"#.into(),
                    attachments: vec!["sample-1".into()],
                },
                TraceEvent {
                    item: ui::TimelineItem::new("check", "Confer\u{ea}ncia", "09:58")
                        .detail("Aguardando resultado do host")
                        .status("Pendente", ui::StatusKind::Warn),
                    source: "Host local",
                    payload: r#"{"type":"check","status":"pending"}"#.into(),
                    attachments: Vec::new(),
                },
                TraceEvent {
                    item: ui::TimelineItem::new("error", "Resposta indispon\u{ed}vel", "10:04")
                        .status("Falha fict\u{ed}cia", ui::StatusKind::Error),
                    source: "Host local",
                    payload: r#"{"type":"result","status":"unavailable"}"#.into(),
                    attachments: Vec::new(),
                },
            ]
        };
        Self {
            events,
            selected: (!empty).then(|| "input".into()),
            expanded: !empty,
            copied: None,
            serial: 0,
        }
    }

    fn select(&mut self, id: String) {
        if self.events.iter().any(|event| event.item.id == id) {
            self.selected = Some(id);
            self.expanded = true;
        }
    }

    fn append(&mut self) {
        self.serial += 1;
        self.events.push(TraceEvent {
            item: ui::TimelineItem::new(
                format!("event-{}", self.serial),
                "Evento fict\u{ed}cio recebido",
                "10:05",
            )
            .status("Recebido", ui::StatusKind::Neutral),
            source: "Host local",
            payload: format!(r#"{{"type":"event","sequence":{}}}"#, self.serial),
            attachments: Vec::new(),
        });
    }
}

pub(crate) struct State {
    scene: u8,
    applied: ui::TablePresentation,
    draft: ui::TablePresentation,
    sort: Option<ui::Sort>,
    selected: Vec<String>,
    table_state: ui::TableState,
    large_rows: Option<Rc<[ui::Row]>>,
    windowed_demo: Option<WindowedDemo>,
    filter_demo: Option<FilterDemo>,
    virtual_list_items: Vec<ui::VirtualListItem>,
    virtual_list_passive: bool,
    virtual_list_disabled: bool,
    virtual_list_loading: bool,
    virtual_list_messages: bool,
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
    trace: Option<TraceState>,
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
            windowed_demo: None,
            filter_demo: None,
            virtual_list_items: Vec::new(),
            virtual_list_passive: false,
            virtual_list_disabled: false,
            virtual_list_loading: false,
            virtual_list_messages: false,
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
            trace: None,
        }
    }
    pub(crate) fn trace(empty: bool) -> Self {
        let mut s = Self::new(45);
        s.trace = Some(TraceState::new(empty));
        s
    }
    pub(crate) fn virtual_list(passive: bool, disabled: bool) -> Self {
        let mut s = Self::new(84);
        s.virtual_list_passive = passive;
        s.virtual_list_disabled = disabled;
        s.virtual_list_items = (0..if passive { 200 } else { 10_000 })
            .map(|i| ui::VirtualListItem::new(format!("r{i:05}"), format!("Registro {i:05}")))
            .collect();
        s.group = "r00000".into();
        s.message = "Ações locais: 0".into();
        s
    }
    pub(crate) fn virtual_list_empty() -> Self {
        let mut s = Self::virtual_list(false, false);
        s.virtual_list_items.clear();
        s
    }
    pub(crate) fn virtual_list_loading() -> Self {
        let mut s = Self::virtual_list_empty();
        s.virtual_list_loading = true;
        s
    }
    /// A first page on screen while the host fetches more.
    /// A conversation: variable rows that follow the end (`auto_height` + `follow_end`).
    pub(crate) fn virtual_list_messages() -> Self {
        let mut s = Self::virtual_list(false, false);
        s.virtual_list_messages = true;
        s.virtual_list_items = (0..400)
            .map(|i| ui::VirtualListItem::new(format!("m{i:05}"), format!("Mensagem {i:05}")))
            .collect();
        s
    }
    pub(crate) fn virtual_list_loading_rows() -> Self {
        let mut s = Self::virtual_list(false, false);
        s.virtual_list_items.truncate(40);
        s.virtual_list_loading = true;
        s
    }
    pub(crate) fn windowed_table() -> Self {
        let mut state = Self::new(39);
        state.windowed_demo = Some(WindowedDemo::new());
        state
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
    pub(crate) fn filter_edit_table(active: bool) -> Self {
        let mut s = Self::virtual_table();
        s.filter_demo = Some(FilterDemo {
            master: s.large_rows.as_ref().unwrap().clone(),
            query: ui::TextEdit::new(""),
            applied: String::new(),
            group_zero: false,
            filter_error: String::new(),
            revision: 0,
            session: active.then(|| (ui::CellAddress::new("r00000", "name"), 0)),
            cell_draft: ui::TextEdit::new("Item 00000"),
            cell_error: String::new(),
        });
        s
    }
    fn refresh_filtered(&mut self) {
        let d = self.filter_demo.as_ref().unwrap();
        let mut rows = d
            .master
            .iter()
            .filter(|r| {
                ui::fold_matches(&r.cells[0], &d.applied)
                    && (!d.group_zero || r.cells[2] == "Grupo 0")
            })
            .cloned()
            .collect::<Vec<_>>();
        if let Some(sort) = &self.sort
            && let Some(i) = columns().iter().position(|c| c.id == sort.column)
        {
            rows.sort_by(|a, b| {
                let o = a.cells[i].cmp(&b.cells[i]);
                if sort.direction == ui::SortDirection::Descending {
                    o.reverse()
                } else {
                    o
                }
            });
        }
        self.large_rows = Some(rows.into());
    }
    fn apply_filter(&mut self, clear: bool) {
        let d = self.filter_demo.as_mut().unwrap();
        if clear {
            d.query.clear();
            d.group_zero = false;
        }
        if d.query.text().chars().count() > 64 {
            d.filter_error = "Use até 64 caracteres".into();
            return;
        }
        d.filter_error.clear();
        d.applied = d.query.text().to_owned();
        self.refresh_filtered();
    }
    fn open_cell(&mut self, address: ui::CellAddress) -> bool {
        let d = self.filter_demo.as_mut().unwrap();
        if d.session.is_some() || address.column_id != "name" {
            return false;
        }
        if let Some(row) = self
            .large_rows
            .as_ref()
            .unwrap()
            .iter()
            .find(|r| r.id == address.row_id)
        {
            d.cell_draft.set_text(&row.cells[0]);
            d.cell_error.clear();
            d.revision += 1;
            d.session = Some((address, d.revision));
            true
        } else {
            false
        }
    }
    fn cell_action(
        &mut self,
        address: ui::CellAddress,
        revision: u64,
        action: ui::CellEditAction,
        tx: &mut ui::Tx<'_>,
    ) {
        let d = self.filter_demo.as_mut().unwrap();
        if d.session.as_ref() != Some(&(address.clone(), revision)) {
            return;
        }
        match action {
            ui::CellEditAction::Cancel => {
                d.session = None;
                d.cell_error.clear();
                self.message = "Edição cancelada".into();
            }
            ui::CellEditAction::Commit if revision == d.revision && address.column_id == "name" => {
                let value = d.cell_draft.text().trim();
                if value.is_empty() || value.chars().count() > 64 {
                    d.cell_error = "Nome: 1 a 64 caracteres".into();
                    return;
                }
                if !self
                    .large_rows
                    .as_ref()
                    .unwrap()
                    .iter()
                    .any(|r| r.id == address.row_id)
                {
                    return;
                }
                let mut rows = d.master.to_vec();
                let Some(row) = rows.iter_mut().find(|r| r.id == address.row_id) else {
                    return;
                };
                row.cells[0] = value.to_owned();
                d.master = rows.into();
                d.revision += 1;
                d.session = None;
                d.cell_error.clear();
                self.message = "Alteração local aplicada".into();
                self.refresh_filtered();
            }
            _ => return,
        }
        if self
            .large_rows
            .as_ref()
            .unwrap()
            .iter()
            .any(|r| r.id == address.row_id)
        {
            tx.focus_when_shown(&address.edit_control_key("h-filter-edit"));
        }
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
fn trace_view<S: 'static>(
    trace: &TraceState,
    t: &ui::Theme,
    reduced_motion: bool,
    access: fn(&mut S) -> &mut TraceState,
) -> ui::Node {
    let items: Vec<_> = trace
        .events
        .iter()
        .map(|event| event.item.clone())
        .collect();
    let mut body = ui::col()
        .w_full()
        .max_w(680.)
        .gap(tok::SPACE.m)
        .child(
            ui::text("Rastro de eventos")
                .style(tok::TYPE.headline)
                .color(t.tone().text)
                .role(ui::Role::Heading),
        )
        .child(
            ui::Timeline::new("trace-timeline", &items)
                .selected(trace.selected.as_deref())
                .on_pick(move |s: &mut S, id, _| access(s).select(id))
                .build(t),
        )
        .child(
            ui::Button::row("trace-append", "Acrescentar evento fict\u{ed}cio")
                .on_press(move |s: &mut S, _| access(s).append())
                .build(t),
        );
    if let Some(event) = trace
        .events
        .iter()
        .find(|event| Some(event.item.id.as_str()) == trace.selected.as_deref())
    {
        let id = event.item.id.clone();
        let copied = trace
            .copied
            .as_ref()
            .is_some_and(|(event_id, value)| *event_id == id && value == &event.payload);
        let mut payload = ui::col()
            .w_full()
            .gap(tok::SPACE.s)
            .child(caption(t, format!("ID: {}", event.item.id)))
            .child(caption(t, format!("Origem: {}", event.source)));
        for attachment in &event.attachments {
            payload = payload.child(caption(t, format!("Refer\u{ea}ncia: {attachment}")));
        }
        payload = payload
            .child(caption(
                t,
                "Copiar registra os dados no host fict\u{ed}cio.",
            ))
            .child(
                ui::CodeBlock::new("trace-payload", "Dados do evento", &event.payload)
                    .title("Dados de exemplo")
                    .language(Some("json"))
                    .wrap(true)
                    .copied(copied)
                    .on_copy(move |s: &mut S, value, _| {
                        access(s).copied = Some((id.clone(), value))
                    })
                    .build(t),
            );
        body = body.child(
            ui::Accordion::new(
                "trace-detail",
                format!("Detalhes: {}", event.item.title),
                payload,
            )
            .open(trace.expanded)
            .reduced_motion(reduced_motion)
            .on_toggle(move |s: &mut S, open, _| access(s).expanded = open)
            .build(t),
        );
    }
    body
}

fn screen(s: &State, cx: &ui::Ctx) -> ui::Node {
    let t = ui::Theme::new(cx.system_dark, ui::Accent::Blue);
    let title = match s.scene {
        39 => "DataTable",
        40 => "Board",
        41 => "CardList",
        84 => "VirtualList",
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
        39 if s.windowed_demo.is_some() => {
            let demo = s.windowed_demo.as_ref().unwrap();
            let jump = |key: &str, label: &str, x, y, disabled| {
                ui::bridge::node(
                    ui::bridge::el(ui::Button::row(key, label).disabled(disabled).build(&t))
                        .on_press_tx(move |_: &mut super::State, tx| {
                            tx.scroll_to_instant("h-windowed-table-viewport", x, y);
                        })
                        .press_on_return(),
                )
            };
            body = body
                .child(caption(&t, "1.000 registros fictícios × 1.000 colunas"))
                .child(
                    ui::DataTable::from_shared_rows(
                        "h-windowed-table",
                        &demo.columns,
                        demo.shown.clone(),
                    )
                    .virtual_cells::<super::State>(264.)
                    .banded()
                    .label("Matriz de registros fictícios")
                    .selected(&s.selected)
                    .sort(s.sort.clone())
                    .filter(
                        ui::TableFilter::new(
                            "h-windowed-filter",
                            "Filtrar registro por ID",
                            &demo.query,
                        )
                        .counts(demo.shown.len(), demo.master.len())
                        .on_edit(|root: &mut super::State| {
                            &mut root.data.windowed_demo.as_mut().unwrap().query
                        })
                        .on_apply(|root: &mut super::State, _| {
                            let d = root.data.windowed_demo.as_mut().unwrap();
                            d.applied = d.query.text().trim().into();
                            d.refresh(root.data.sort.as_ref());
                        })
                        .on_clear(|root: &mut super::State, _| {
                            let d = root.data.windowed_demo.as_mut().unwrap();
                            d.query.clear();
                            d.applied.clear();
                            d.refresh(root.data.sort.as_ref());
                        }),
                    )
                    .on_select(|root: &mut super::State, id, _| {
                        root.data.selected = vec![id.clone()];
                        root.data.message = format!("Selecionado {id}");
                    })
                    .on_sort(|root: &mut super::State, column, direction, _| {
                        root.data.sort = Some(ui::Sort { column, direction });
                        root.data
                            .windowed_demo
                            .as_mut()
                            .unwrap()
                            .refresh(root.data.sort.as_ref());
                    })
                    .build(&t),
                )
                .child(jump(
                    "h-windowed-jump",
                    "Ir à linha 600 e coluna 800",
                    104. * 800.,
                    44. * 600.,
                    demo.shown.len() <= 600,
                ))
                .child(jump("h-windowed-home", "Voltar ao início", 0., 0., false));
        }
        39 if s.filter_demo.is_some() => {
            let d = s.filter_demo.as_ref().unwrap();
            let cols = columns();
            let mut table = ui::DataTable::from_shared_rows(
                "h-filter-edit",
                &cols,
                s.large_rows.as_ref().unwrap().clone(),
            )
            .virtual_rows::<super::State>(264.)
            .banded()
            .label("Registros fictícios editáveis")
            .selected(&s.selected)
            .sort(s.sort.clone())
            .filter(
                ui::TableFilter::new("h-filter-edit-query", "Filtrar nomes", &d.query)
                    .counts(s.large_rows.as_ref().unwrap().len(), d.master.len())
                    .error(&d.filter_error)
                    .on_edit(|root: &mut super::State| {
                        &mut root.data.filter_demo.as_mut().unwrap().query
                    })
                    .on_apply(|root: &mut super::State, _| root.data.apply_filter(false))
                    .on_clear(|root: &mut super::State, _| root.data.apply_filter(true)),
            )
            .filter_controls(
                ui::row()
                    .gap(tok::SPACE.s)
                    .align(ui::Align::Center)
                    .child(
                        ui::CheckBox::new("h-filter-edit-group", d.group_zero, "Somente Grupo 0")
                            .on_toggle(|root: &mut super::State, _| {
                                let d = root.data.filter_demo.as_mut().unwrap();
                                d.group_zero = !d.group_zero;
                                root.data.refresh_filtered();
                            })
                            .build(&t),
                    )
                    .child(caption(&t, "Somente Grupo 0")),
            )
            .on_select(|root: &mut super::State, id, _| root.data.selected = vec![id])
            .on_sort(|root: &mut super::State, column, direction, _| {
                root.data.sort = Some(ui::Sort { column, direction });
                root.data.refresh_filtered();
            })
            .editable_columns(&["name"])
            .on_edit_cell(|root: &mut super::State, address, _| root.data.open_cell(address));
            if let Some((address, revision)) = &d.session {
                table = table.cell_editor(
                    ui::TableCellEdit::new(address.clone(), *revision, d.revision, &d.cell_draft)
                        .error(&d.cell_error)
                        .on_draft(|root: &mut super::State| {
                            &mut root.data.filter_demo.as_mut().unwrap().cell_draft
                        })
                        .on_action(|root: &mut super::State, address, revision, action, tx| {
                            root.data.cell_action(address, revision, action, tx)
                        }),
                );
            }
            body = body
                .child(caption(
                    &t,
                    "10.000 registros fictícios · filtro e edição local explícitos",
                ))
                .child(table.build(&t).max_w(560.));
        }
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
        84 if s.virtual_list_messages => {
            let theme = t;
            const LINES: [&str; 4] = [
                "Chegou o relatório da semana.",
                "Conferi os números com a planilha e bateu tudo, menos a linha de frete.",
                "Pode mandar a versão final quando estiver pronta?",
                "Combinado. Ajusto o frete, gero o PDF de novo e te envio ainda hoje à tarde, junto com o resumo.",
            ];
            let list = ui::VirtualList::new(
                "h-virtual-list",
                "Conversa fictícia",
                &s.virtual_list_items,
                360.,
                96.,
                move |_: &super::State, row| {
                    let n: usize = row.id[1..].parse().unwrap_or(0);
                    ui::MessageBubble::new(
                        format!("h-msg-{}", row.id),
                        if n.is_multiple_of(2) { "Ana" } else { "Você" },
                        ui::text(LINES[n % LINES.len()])
                            .style(tok::TYPE.body)
                            .color(theme.tone().text)
                            .wrap(),
                    )
                    .time(format!("{:02}:{:02}", 9 + n / 60 % 9, n % 60))
                    .build(&theme)
                },
            )
            .auto_height()
            .follow_end(true);
            body = body
                .child(caption(
                    &t,
                    "Conversa · segue o fim enquanto o leitor está lá",
                ))
                .child(list.build(&t))
                .child(caption(
                    &t,
                    format!("{} mensagens lógicas", s.virtual_list_items.len()),
                ));
        }
        84 => {
            let theme = t;
            let mut list = ui::VirtualList::new(
                "h-virtual-list",
                "Registros fictícios",
                &s.virtual_list_items,
                260.,
                44.,
                move |root: &super::State, row| {
                    if root.data.virtual_list_passive {
                        let id = row.id.clone();
                        ui::Button::row(
                            format!("h-list-action-{id}"),
                            format!("Conferir {}", row.label),
                        )
                        .disabled(root.data.virtual_list_disabled)
                        .on_press(move |root: &mut super::State, _| {
                            root.data.variant += 1;
                            root.data.message =
                                format!("Conferido {id} · Ações locais: {}", root.data.variant);
                        })
                        .build(&theme)
                    } else {
                        ui::text(row.label.clone())
                            .style(tok::TYPE.body)
                            .color(theme.tone().text)
                            .wrap()
                    }
                },
            );
            list = list.loading(s.virtual_list_loading);
            if !s.virtual_list_passive {
                list = list
                    .selected(Some(&s.group))
                    .on_pick(|root: &mut super::State, id, _| {
                        root.data.variant += 1;
                        root.data.group = id.clone();
                        root.data.message =
                            format!("Selecionado {id} · Ações locais: {}", root.data.variant);
                    });
            }
            body = body
                .child(caption(
                    &t,
                    if s.virtual_list_passive {
                        "Lista de ações independentes (conteúdo do app)"
                    } else {
                        "Seleção do host · Home/End e PgUp/PgDn movem a seleção"
                    },
                ))
                .child(list.build(&t))
                .child(caption(
                    &t,
                    format!("{} registros lógicos", s.virtual_list_items.len()),
                ));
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
                                    ui::col()
                                        .gap(tok::SPACE.xs)
                                        .child(
                                            ui::text("Cartão A")
                                                .style(tok::TYPE.body_strong)
                                                .color(t.tone().text)
                                                .wrap(),
                                        )
                                        .child(caption(&t, "Revisão pendente")),
                                )
                                .description("Detalhe fictício: revisão pendente"),
                                ui::CardListItem::new(
                                    "b",
                                    "Cartão B",
                                    ui::col()
                                        .gap(tok::SPACE.xs)
                                        .child(
                                            ui::text("Cartão B")
                                                .style(tok::TYPE.body_strong)
                                                .color(t.tone().text)
                                                .wrap(),
                                        )
                                        .child(caption(&t, "Somente leitura")),
                                )
                                .passive(true),
                            ],
                        ),
                        ui::Group::new("beta", "Grupo Beta", vec![]),
                    ],
                )
                .grid(true)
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
        45 if s.trace.is_some() => {
            body = body.child(trace_view(
                s.trace.as_ref().unwrap(),
                &t,
                cx.reduced_motion,
                |root: &mut super::State| root.data.trace.as_mut().unwrap(),
            ));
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
            let limit = [3, 5, 1][s.variant];
            body = body
                .max_w(620.)
                .gap(tok::SPACE.s)
                .child(
                    ui::col()
                        .w_full()
                        .pad(tok::SPACE.m)
                        .radius(tok::RADIUS.tile)
                        .fill(t.tone().tile)
                        .gap(tok::SPACE.s)
                        .child(caption(&t, "Equipe fictícia"))
                        .child(
                            ui::AvatarGroup::new("h-avatars", &members)
                                .max_visible(limit)
                                .expanded(s.members)
                                .on_members(|root: &mut super::State, _| {
                                    let s = &mut root.data;
                                    s.members = !s.members
                                })
                                .build(&t),
                        )
                        .child(caption(
                            &t,
                            format!(
                                "{} membros · {} visíveis",
                                members.len(),
                                limit.min(members.len())
                            ),
                        )),
                )
                .child(
                    next(&t, "h-avatar-count", "Alternar limite", 3)
                        .max_w(180.)
                        .fill(t.tone().card)
                        .border(1., t.tone().sep)
                        .radius(tok::RADIUS.control),
                )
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

#[cfg(test)]
mod trace_tests {
    use super::*;
    use ui::testing::{Harness, Key};

    fn trace_harness(empty: bool) -> Harness<TraceState> {
        Harness::new(
            TraceState::new(empty),
            |s, cx| {
                trace_view(
                    s,
                    &ui::Theme::new(cx.system_dark, ui::Accent::Blue),
                    cx.reduced_motion,
                    |s| s,
                )
            },
            (360., 900.),
            false,
        )
    }

    #[test]
    fn trace_host_events_select_expand_copy_and_keep_order() {
        let mut h = trace_harness(false);
        assert_eq!(h.find("trace-timeline").unwrap().role, "list");
        assert!(
            h.find("trace-timeline-input").unwrap().rect.y
                < h.find("trace-timeline-check").unwrap().rect.y
        );
        h.press("trace-timeline-check");
        assert_eq!(h.state().selected.as_deref(), Some("check"));
        assert!(h.state().expanded);
        assert!(h.find("trace-detail-body").is_some());
        assert!(
            h.find("trace-timeline-check")
                .unwrap()
                .label
                .contains("Pendente")
        );
        let payload = h.state().events[1].payload.clone();
        h.update(|_, tx| tx.focus("trace-payload-copy"));
        h.key(Key::Space);
        h.frame(0.);
        assert_eq!(h.state().copied, Some(("check".into(), payload)));
        h.key(Key::Escape);
        h.frame(0.);
        assert!(!h.state().expanded);
        assert!(h.find("trace-detail-body").is_none());
        assert!(h.find("trace-detail-heading").unwrap().focused);
        h.key(Key::Enter);
        h.frame(0.);
        assert!(h.state().expanded);
        h.press("trace-append");
        assert_eq!(h.state().selected.as_deref(), Some("check"));
        assert!(h.state().expanded);
        assert_eq!(h.state().events.last().unwrap().item.id, "event-1");
        h.update(|s, _| {
            s.events[1].item.status = Some(("Concluido".into(), ui::StatusKind::Success))
        });
        h.frame(0.);
        assert!(
            h.find("trace-timeline-check")
                .unwrap()
                .label
                .contains("Concluido")
        );
        h.update(|_, tx| tx.focus("trace-timeline-input"));
        h.key(Key::Enter);
        h.frame(0.);
        assert_eq!(h.state().selected.as_deref(), Some("input"));
        assert!(h.find("trace-detail-body").is_some());
    }

    #[test]
    fn trace_empty_and_stale_selection_do_not_invent_details() {
        let mut h = trace_harness(true);
        assert!(h.find("trace-timeline-empty").is_some());
        assert!(h.find("trace-detail-heading").is_none());
        h.press("trace-append");
        assert_eq!(h.state().events.len(), 1);
        assert!(h.find("trace-timeline-event-1").is_some());
        assert!(h.find("trace-detail-heading").is_none());
        h.frame(1.);
        h.press("trace-timeline-event-1");
        assert_eq!(h.state().selected.as_deref(), Some("event-1"));
        h.update(|s, _| s.events.clear());
        h.frame(0.);
        assert!(h.find("trace-timeline-empty").is_some());
        assert!(h.find("trace-detail-heading").is_none());
    }

    #[test]
    fn trace_copy_status_tracks_exact_payload_revision() {
        let mut h = trace_harness(false);
        h.press("trace-payload-copy");
        let original = h.state().copied.clone().unwrap();
        assert_eq!(h.find("trace-payload-copy").unwrap().label, "Copiado");
        h.update(|s, _| s.events[0].payload = "{\"type\":\"changed\"}".into());
        h.frame(0.);
        assert_eq!(h.state().copied, Some(original));
        assert_eq!(h.find("trace-payload-copy").unwrap().label, "Copiar");
        h.press("trace-payload-copy");
        assert_eq!(
            h.state().copied,
            Some(("input".into(), "{\"type\":\"changed\"}".into()))
        );
        assert_eq!(h.find("trace-payload-copy").unwrap().label, "Copiado");
    }
}
