//! Bidirectional observation list. Fractions, sides and rows are supplied by the host.
use crate::theme::{colour, text_style};
use crate::{
    CellAlign, Column, DataTable, Density, Freshness, Node, PresentationEdit, Row, StatusPill,
    TablePresentation, TableState, Theme, Tx,
};
use rune as r;
use std::collections::HashSet;
use sync_labs_ui_core::chart::unit;
use sync_labs_ui_tokens as tok;

/// Row radius (depth-ladder-3.html, `.depth-row{border-radius:3px}`): not a token.
const ROW_RADIUS: f32 = 3.;
/// Row start border (depth-ladder-3.html, `.depth-row{border-inline-start:3px solid var(--sep)}`): not a token.
const ROW_START_BORDER: f32 = 3.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepthSide {
    Left,
    Right,
}
impl DepthSide {
    fn label(self) -> &'static str {
        match self {
            Self::Left => "Esquerda",
            Self::Right => "Direita",
        }
    }
}
/// One labelled observation with an optional host-provided visual fraction.
#[derive(Clone, Debug, PartialEq)]
pub struct DepthLevel {
    pub id: String,
    pub side: DepthSide,
    pub level: String,
    pub quantity: Option<String>,
    pub extras: Vec<String>,
    pub bar_fraction: Option<f32>,
}
impl DepthLevel {
    pub fn new(
        id: impl Into<String>,
        side: DepthSide,
        level: impl Into<String>,
        quantity: Option<String>,
    ) -> Self {
        Self {
            id: id.into(),
            side,
            level: level.into(),
            quantity,
            extras: vec![],
            bar_fraction: None,
        }
    }
    pub fn bar_fraction(mut self, v: Option<f32>) -> Self {
        self.bar_fraction = v;
        self
    }
    pub fn extras(mut self, v: Vec<String>) -> Self {
        self.extras = v;
        self
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CenterLabel {
    pub label: String,
    pub value: Option<String>,
}
fn shown(v: Option<&str>) -> String {
    v.unwrap_or("Sem dado").to_owned()
}
fn share(v: Option<f32>) -> Option<f64> {
    unit(v.map(f64::from))
}
fn percent(v: Option<f64>) -> String {
    v.map(|v| format!("{:.1}%", v * 100.).replace(".0%", "%"))
        .unwrap_or_else(|| "Sem dado".into())
}
/// Schema of the depth table, for validated host presentation edits.
pub fn depth_columns(extra_columns: &[Column]) -> Vec<Column> {
    let mut columns = vec![
        Column::new("side", "Lado").mandatory(true).width(82.),
        Column::new("level", "Nivel")
            .mandatory(true)
            .align(CellAlign::End)
            .width(92.),
        Column::new("quantity", "Quantidade")
            .mandatory(true)
            .align(CellAlign::End)
            .width(112.),
        Column::new("fraction", "Barra")
            .align(CellAlign::End)
            .width(90.),
    ];
    // Preserve positional schema; DataTable validates duplicate/empty IDs atomically.
    columns.extend_from_slice(extra_columns);

    columns
}
/// Host supplied left/right visual levels with an ordinary configurable DataTable. Row selection
/// is only a consultation event; nothing is aggregated, re-ordered, executed or persisted.
/// ```
/// use sync_labs_ui_rune::{DepthLadder,DepthLevel,DepthSide,Theme,Accent};
/// let v=[DepthLevel::new("a",DepthSide::Left,"10",Some("0".into()))];
/// let _=DepthLadder::new("depth","Samples",&v).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct DepthLadder<'a> {
    key: String,
    label: String,
    levels: &'a [DepthLevel],
    center: Option<CenterLabel>,
    presentation: TablePresentation,
    extra_columns: Vec<Column>,
    bars: bool,
    freshness: Freshness,
    origin: (Option<String>, Option<String>),
    selected: Option<String>,
    pick: Option<Box<dyn FnOnce(DataTable) -> DataTable>>,
    edit: Option<Box<dyn FnOnce(DataTable) -> DataTable>>,
}
impl<'a> DepthLadder<'a> {
    pub fn new(key: impl Into<String>, label: impl Into<String>, levels: &'a [DepthLevel]) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            levels,
            center: None,
            presentation: TablePresentation::default(),
            extra_columns: vec![],
            bars: true,
            freshness: Freshness::Missing,
            origin: (None, None),
            selected: None,
            pick: None,
            edit: None,
        }
    }
    pub fn center(mut self, v: Option<CenterLabel>) -> Self {
        self.center = v;
        self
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
    pub fn bars(mut self, on: bool) -> Self {
        self.bars = on;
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
    pub fn selected(mut self, id: Option<&str>) -> Self {
        self.selected = id.map(str::to_owned);
        self
    }
    pub fn on_select<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.pick = Some(Box::new(move |table| table.on_select(f)));
        self
    }
    pub fn on_presentation<S: 'static>(
        mut self,
        f: impl Fn(&mut S, PresentationEdit, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.edit = Some(Box::new(move |table| table.on_presentation(f)));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key;
        let mut root = r::col()
            .key(key.clone())
            .role("group")
            .label(self.label.clone())
            .w_full()
            .gap(tok::SPACE.s)
            .child(
                r::text(self.label.clone())
                    .font(text_style(tok::TYPE.section))
                    .color(colour(q.text)),
            )
            .child(
                StatusPill::new(format!("{key}-status"), "Dados", self.freshness.kind())
                    .freshness(self.freshness)
                    .origin(
                        self.origin.0.as_deref().unwrap_or("Sem fonte"),
                        self.origin.1.as_deref().unwrap_or("Sem horario"),
                    )
                    .build(t)
                    .el,
            );
        let mut seen = HashSet::new();
        let levels: Vec<_> = self
            .levels
            .iter()
            .filter(|v| !v.id.is_empty() && seen.insert(&v.id))
            .collect();
        if self.bars {
            let compact = self.presentation.density == Density::Compact;
            let side = |side: DepthSide| {
                let mut result = r::col()
                    .w(100.)
                    .grow(1.)
                    .shrink()
                    .min_w(0.)
                    .fill(colour(q.card))
                    // .depth-side{border-radius:5px} (depth-ladder-3.html): nearest token radius.check, 1 px off.
                    .radius(tok::RADIUS.check)
                    .border(1., colour(q.sep))
                    .border_layout()
                    // .depth-side (depth-ladder-3.html): padding 8 px = space.s; compact 5 px,
                    // nearest token space.xs, 1 px off.
                    .padding(if compact { tok::SPACE.xs } else { tok::SPACE.s })
                    .gap(tok::SPACE.xs)
                    .child(
                        r::text(side.label())
                            .font(text_style(tok::TYPE.callout_strong))
                            .color(colour(q.text)),
                    );
                for v in levels.iter().filter(|v| v.side == side) {
                    let fraction = share(v.bar_fraction);
                    let mut track = r::row().w_full().h(8.).radius(4.).fill(colour(q.fill2));
                    if side == DepthSide::Left {
                        track = track.justify_end();
                    }
                    if let Some(f) = fraction {
                        track = track.child(r::el().w_frac(f as f32).h_full().radius(4.).fill(
                            colour(if side == DepthSide::Left {
                                q.accent
                            } else {
                                q.orange
                            }),
                        ));
                    }
                    result = result.child(
                        r::col()
                            .key(format!("{key}-bar-{}", v.id))
                            .role("group")
                            .label(format!(
                                "{} {}: {}",
                                side.label(),
                                v.level,
                                percent(fraction)
                            ))
                            .w_full()
                            .child(
                                r::text(format!("{}: {}", v.level, percent(fraction)))
                                    .color(colour(q.text2))
                                    .wrap(),
                            )
                            .child(track),
                    );
                }
                result
            };
            let center = self
                .center
                .as_ref()
                .map(|v| format!("{}: {}", v.label, shown(v.value.as_deref())))
                .unwrap_or_else(|| "Centro: Sem dado".into());
            root = root.child(
                r::row()
                    .w_full()
                    .flex_wrap()
                    .gap(tok::SPACE.s)
                    .child(side(DepthSide::Left))
                    .child(
                        r::col()
                            .w(90.)
                            .shrink()
                            .padding(tok::SPACE.xs)
                            .radius(tok::RADIUS.control)
                            .fill(colour(q.card))
                            .child(
                                r::text(center)
                                    .key(format!("{key}-center"))
                                    .font(text_style(tok::TYPE.callout_strong))
                                    .color(colour(q.text))
                                    .wrap(),
                            ),
                    )
                    .child(side(DepthSide::Right)),
            );
        } else if let Some(center) = self.center {
            root = root.child(
                r::text(format!(
                    "{}: {}",
                    center.label,
                    shown(center.value.as_deref())
                ))
                .key(format!("{key}-center"))
                .color(colour(q.text))
                .wrap(),
            )
        }
        let columns = depth_columns(&self.extra_columns);
        let extra = columns.len().saturating_sub(4);
        let rows: Vec<_> = levels
            .iter()
            .map(|v| {
                let mut cells = vec![
                    v.side.label().into(),
                    v.level.clone(),
                    shown(v.quantity.as_deref()),
                    percent(share(v.bar_fraction)),
                ];
                cells.extend((0..extra).map(|i| {
                    v.extras
                        .get(i)
                        .cloned()
                        .unwrap_or_else(|| "Sem dado".into())
                }));
                Row::new(v.id.clone(), cells)
            })
            .collect();
        let selected = self.selected.into_iter().collect::<Vec<_>>();
        let mut table = DataTable::new(format!("{key}-table"), &columns, &rows)
            .row_decor(|el, t| {
                el.radius(ROW_RADIUS)
                    .border_sides([1., 0., 0., ROW_START_BORDER], colour(t.tone().sep))
            })
            .label(self.label)
            .selected(&selected)
            .presentation(&self.presentation)
            .presentation_controls(self.edit.is_some())
            .state(match self.freshness {
                Freshness::Loading => TableState::Loading,
                Freshness::Error if rows.is_empty() => {
                    TableState::Error("Dados indisponiveis".into())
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
