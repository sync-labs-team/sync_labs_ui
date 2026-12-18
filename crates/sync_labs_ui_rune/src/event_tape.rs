use crate::theme::{colour, text_style};
use crate::{
    Button, CellAlign, Column, DataTable, Freshness, Node, PresentationEdit, Row, StatusKind,
    StatusPill, TablePresentation, TableState, Theme, Tx,
};
use rune as r;
use std::collections::HashSet;
use sync_labs_ui_tokens as tok;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventStatus {
    pub label: String,
    pub kind: StatusKind,
}
/// One app-provided event. Timestamp, kind and fields retain the order provided by the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventItem {
    pub id: String,
    pub time_label: String,
    pub kind_label: String,
    pub cells: Vec<String>,
    pub status: Option<EventStatus>,
}
impl EventItem {
    pub fn new(
        id: impl Into<String>,
        time_label: impl Into<String>,
        kind_label: impl Into<String>,
        cells: Vec<String>,
    ) -> Self {
        Self {
            id: id.into(),
            time_label: time_label.into(),
            kind_label: kind_label.into(),
            cells,
            status: None,
        }
    }
    pub fn status(mut self, v: EventStatus) -> Self {
        self.status = Some(v);
        self
    }
}
/// Schema of the event table, for validated host presentation edits.
pub fn event_columns(extra_columns: &[Column]) -> Vec<Column> {
    let mut columns = vec![
        Column::new("time", "Hora").mandatory(true).width(90.),
        Column::new("kind", "Evento").mandatory(true).width(130.),
    ];
    columns.push(
        Column::new("value-0", "Valor")
            .mandatory(true)
            .align(CellAlign::End)
            .width(100.),
    );
    // Preserve positional schema; DataTable validates duplicate/empty IDs atomically.
    columns.extend_from_slice(extra_columns);
    columns.push(Column::new("status", "Estado").width(110.));

    columns
}
/// A host-ordered event list. Pause/follow/presentation only request host state changes.
/// ```
/// use sync_labs_ui_rune::{EventTape,EventItem,Theme,Accent};
/// let v=[EventItem::new("a","T1","Demo",vec!["0".into()])];
/// let _=EventTape::new("tape","Events",&v).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct EventTape<'a> {
    key: String,
    label: String,
    events: &'a [EventItem],
    presentation: TablePresentation,
    extra_columns: Vec<Column>,
    follow: bool,
    paused: bool,
    freshness: Freshness,
    origin: (Option<String>, Option<String>),
    selected: Option<String>,
    pick: Option<Box<dyn FnOnce(DataTable) -> DataTable>>,
    edit: Option<Box<dyn FnOnce(DataTable) -> DataTable>>,
    follow_action: Option<Box<dyn FnOnce(Button, bool) -> Button>>,
    pause_action: Option<Box<dyn FnOnce(Button, bool) -> Button>>,
}
impl<'a> EventTape<'a> {
    pub fn new(key: impl Into<String>, label: impl Into<String>, events: &'a [EventItem]) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            events,
            presentation: TablePresentation::default(),
            extra_columns: vec![],
            follow: false,
            paused: false,
            freshness: Freshness::Missing,
            origin: (None, None),
            selected: None,
            pick: None,
            edit: None,
            follow_action: None,
            pause_action: None,
        }
    }
    /// Stable host schema; extra cell values map positionally, independent of rows.
    pub fn extra_columns(mut self, columns: &[Column]) -> Self {
        self.extra_columns = columns.to_vec();
        self
    }
    pub fn presentation(mut self, v: &TablePresentation) -> Self {
        self.presentation = v.clone();
        self
    }
    pub fn selected(mut self, id: Option<&str>) -> Self {
        self.selected = id.map(str::to_owned);
        self
    }
    /// Explicit host observation metadata, never inferred from rows.
    pub fn origin(mut self, source: Option<&str>, observed: Option<&str>) -> Self {
        self.origin = (source.map(str::to_owned), observed.map(str::to_owned));
        self
    }
    pub fn freshness(mut self, v: Freshness) -> Self {
        self.freshness = v;
        self
    }
    pub fn follow_latest(mut self, on: bool) -> Self {
        self.follow = on;
        self
    }
    pub fn paused(mut self, on: bool) -> Self {
        self.paused = on;
        self
    }
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.pick = Some(Box::new(move |t| t.on_select(f)));
        self
    }
    pub fn on_presentation<S: 'static>(
        mut self,
        f: impl Fn(&mut S, PresentationEdit, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.edit = Some(Box::new(move |t| t.on_presentation(f)));
        self
    }
    pub fn on_follow<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.follow_action = Some(Box::new(move |b, on| {
            b.on_press(move |s: &mut S, tx| f(s, on, tx))
        }));
        self
    }
    pub fn on_pause<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx<'_>) + 'static) -> Self {
        self.pause_action = Some(Box::new(move |b, on| {
            b.on_press(move |s: &mut S, tx| f(s, on, tx))
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key;
        let mut root = r::col()
            .key(key.clone())
            .role("group")
            .label(self.label.clone())
            .a11y_value(format!(
                "{}; {}",
                if self.paused { "Pausado" } else { "Ativo" },
                if self.follow {
                    "Seguindo"
                } else {
                    "Modo manual"
                }
            ))
            .w_full()
            .gap(tok::SPACE.s)
            .child(
                r::text(self.label.clone())
                    .font(text_style(tok::TYPE.section))
                    .color(colour(q.text)),
            )
            .child(
                StatusPill::new(format!("{key}-status"), "Eventos", self.freshness.kind())
                    .freshness(self.freshness)
                    .origin(
                        self.origin.0.as_deref().unwrap_or("Sem fonte"),
                        self.origin.1.as_deref().unwrap_or("Sem horario"),
                    )
                    .build(t)
                    .el,
            );
        let mut pause = Button::row(
            format!("{key}-pause"),
            if self.paused { "Retomar" } else { "Pausar" },
        )
        .disabled(self.pause_action.is_none());
        if let Some(f) = self.pause_action {
            pause = f(pause, !self.paused)
        }
        let mut follow = Button::row(
            format!("{key}-follow"),
            if self.follow {
                "Parar de seguir"
            } else {
                "Seguir mais recentes"
            },
        )
        .disabled(self.follow_action.is_none());
        if let Some(f) = self.follow_action {
            follow = f(follow, !self.follow)
        }
        root = root.child(
            r::row()
                .w_full()
                .flex_wrap()
                .gap(tok::SPACE.s)
                .child(pause.build(t).el.checked(self.paused).w(130.))
                .child(follow.build(t).el.checked(self.follow).w(180.)),
        );
        let mut seen = HashSet::new();
        let events: Vec<_> = self
            .events
            .iter()
            .filter(|v| !v.id.is_empty() && seen.insert(&v.id))
            .collect();
        if self.follow && !self.paused {
            let latest = events
                .last()
                .map(|e| format!("{} | {}", e.time_label, e.kind_label))
                .unwrap_or_else(|| "Sem dado".into());
            root = root.child(
                r::text(format!("Mais recente: {latest}"))
                    .key(format!("{key}-latest"))
                    .role("status")
                    .wrap()
                    .color(colour(q.text2)),
            );
        }
        let columns = event_columns(&self.extra_columns);
        let count = columns.len().saturating_sub(3);
        let rows: Vec<_> = events
            .iter()
            .map(|v| {
                let mut cells = vec![v.time_label.clone(), v.kind_label.clone()];
                cells.extend(
                    (0..count)
                        .map(|i| v.cells.get(i).cloned().unwrap_or_else(|| "Sem dado".into())),
                );
                cells.push(
                    v.status
                        .as_ref()
                        .map(|s| {
                            format!(
                                "{} | {}",
                                s.label,
                                match s.kind {
                                    StatusKind::Neutral => "Neutro",
                                    StatusKind::Success => "Sucesso",
                                    StatusKind::Warn => "Aviso",
                                    StatusKind::Error => "Erro",
                                }
                            )
                        })
                        .unwrap_or_else(|| "Sem dado".into()),
                );
                Row::new(v.id.clone(), cells)
            })
            .collect();
        let selected = if let Some(id) = self.selected {
            if rows.iter().any(|r| r.id == id) {
                vec![id]
            } else {
                root = root.child(
                    r::text("Selecao removida; primeiro evento disponivel")
                        .key(format!("{key}-fallback"))
                        .role("status")
                        .color(colour(q.text2)),
                );
                rows.first().map(|r| vec![r.id.clone()]).unwrap_or_default()
            }
        } else {
            vec![]
        };
        let mut table = DataTable::new(format!("{key}-table"), &columns, &rows)
            .event_table()
            .label(self.label)
            .presentation(&self.presentation)
            .presentation_controls(self.edit.is_some())
            .selected(&selected)
            .state(match self.freshness {
                Freshness::Loading => TableState::Loading,
                Freshness::Error if rows.is_empty() => {
                    TableState::Error("Eventos indisponiveis".into())
                }
                _ => TableState::Ready,
            });
        if let Some(f) = self.pick {
            table = f(table)
        }
        if let Some(f) = self.edit {
            table = f(table)
        }
        Node::from_el(root.child(table.build(t).el))
    }
}
