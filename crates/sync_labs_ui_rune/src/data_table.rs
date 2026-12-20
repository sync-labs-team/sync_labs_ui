use crate::button::{Act, act, ring};
use crate::theme::{colour, text_style};
use crate::{CellAddress, Node, TableCellEdit, TableFilter, Theme, Tx};
use rune as r;
use std::{borrow::Cow, collections::HashSet, rc::Rc};
pub use sync_labs_ui_core::table::{
    CellAlign, ColumnLayout, ColumnLayoutEdit, ColumnLayoutError, ColumnSpec, ColumnView, Density,
    PresentationEdit, PresentationError, TableFont, TablePresentation,
};
use sync_labs_ui_tokens as tok;

/// Viewport separator ring of 1px (data-table option 3, `data-table-3.html`, `.table-scroll`).
pub(crate) const VIEWPORT_RING: f32 = 1.;

#[derive(Clone, Debug)]
pub struct Column {
    pub id: String,
    pub label: String,
    pub required: bool,
    pub width: f32,
    pub align: CellAlign,
}
impl Column {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            required: false,
            width: 120.,
            align: CellAlign::Start,
        }
    }
    pub fn mandatory(mut self, v: bool) -> Self {
        self.required = v;
        self
    }
    pub fn width(mut self, v: f32) -> Self {
        self.width = v;
        self
    }
    pub fn align(mut self, v: CellAlign) -> Self {
        self.align = v;
        self
    }
    pub fn spec(&self) -> ColumnSpec {
        ColumnSpec::new(self.id.clone())
            .mandatory(self.required)
            .width(self.width)
            .align(self.align)
    }
}
#[derive(Clone, Debug)]
pub struct Row {
    pub id: String,
    pub cells: Vec<String>,
}
impl Row {
    pub fn new(id: impl Into<String>, cells: Vec<String>) -> Self {
        Self {
            id: id.into(),
            cells,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDirection {
    Ascending,
    Descending,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sort {
    pub column: String,
    pub direction: SortDirection,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum TableState {
    #[default]
    Ready,
    Loading,
    Error(String),
}
type Pick = Rc<dyn Fn(String) -> Act>;
type SortPick = Rc<dyn Fn(String, SortDirection) -> Act>;
type Edit = Rc<dyn Fn(PresentationEdit) -> Act>;
type LayoutEdit = Rc<dyn Fn(ColumnLayoutEdit) -> Act>;
type CellOpen = Rc<dyn Fn(CellAddress) -> Act>;

#[derive(Clone, Copy)]
struct VirtualRows {
    body_height: f32,
    columns: bool,
    mount: fn(r::El, Rc<RowPaint>) -> r::El,
}

fn table_font(size: f32, font: TableFont, header: bool, numeric: bool) -> r::TextStyle {
    let base = tok::Text {
        size: if header { size * 0.85 } else { size },
        line: size * 1.4,
        tnum: numeric,
        weight: if header { 600 } else { 400 },
        ..tok::TYPE.body
    };
    let style = text_style(base);
    if font == TableFont::Mono {
        style.mono()
    } else {
        style
    }
}

/// An immutable host snapshot plus the validated presentation for this build.
/// Both the eager and lazy paths use the same row paint and semantic keys.
struct RowPaint {
    key: String,
    rows: Rc<[Row]>,
    indices: Vec<usize>,
    visible: Vec<(usize, ColumnView)>,
    labels: Vec<String>,
    selected: Vec<String>,
    width: f32,
    height: f32,
    size: f32,
    font: TableFont,
    pinned: Option<String>,
    sticky: bool,
    banded: bool,
    event_table: bool,
    theme: Theme,
    pick: Option<Pick>,
    decor: Option<fn(r::El, &Theme) -> r::El>,
    editable: Vec<String>,
    cell_open: Option<CellOpen>,
    editor: Option<Rc<TableCellEdit>>,
    editing: bool,
    window_columns: bool,
    encoded_columns: HashSet<String>,
}

// Legacy keys are injective unless one schema column is a proper dash-suffix
// of another. Use the full schema so hiding or reordering columns never changes keys.
fn ambiguous_columns(schema: &[ColumnSpec]) -> HashSet<String> {
    let ids: HashSet<&str> = schema.iter().map(|c| c.id.as_str()).collect();
    schema
        .iter()
        .filter(|c| {
            c.id.match_indices('-')
                .any(|(i, _)| ids.contains(&c.id[i + 1..]))
        })
        .map(|c| c.id.clone())
        .collect()
}

fn addressed_key(table: &str, kind: &str, row: &str, column: &str, encoded: bool) -> String {
    if encoded {
        format!("{table}-{kind}@{}:{row}{column}", row.len())
    } else {
        format!("{table}-{kind}-{row}-{column}")
    }
}

impl RowPaint {
    fn row_key(&self, index: usize) -> String {
        format!("{}-row-{}", self.key, self.rows[self.indices[index]].id)
    }

    fn cell_key(&self, index: usize, at: usize) -> String {
        addressed_key(
            &self.key,
            "cell",
            &self.rows[self.indices[index]].id,
            &self.visible[at].1.id,
            self.encoded_columns.contains(&self.visible[at].1.id),
        )
    }

    fn paint(self: &Rc<Self>, index: usize, virtualized: bool) -> r::El {
        let t = &self.theme;
        let q = t.tone();
        let row = &self.rows[self.indices[index]];
        let selected = self.selected.contains(&row.id);
        let row_name = row
            .cells
            .first()
            .filter(|v| !v.is_empty())
            .cloned()
            .unwrap_or_else(|| row.id.clone());
        let row_fill = if selected {
            q.fill2
        } else if self.banded && (index + 1).is_multiple_of(2) {
            q.side
        } else {
            q.card
        };
        // The inline field has a 24pt input plus vertical TextField padding. Keep it
        // inside the row even at Dense; Rune updates the virtual row's measured height.
        let height = if self
            .editor
            .as_ref()
            .is_some_and(|e| e.address.row_id == row.id)
        {
            self.height.max(24. + 2. * tok::SPACE.s + 1.)
        } else {
            self.height
        };
        let mut el = r::row()
            .key(self.row_key(index))
            .role("row")
            .label(row_name.clone())
            .row_index(index + 2)
            .focus_selected(selected)
            .a11y_value(if selected {
                "Selecionada"
            } else {
                "Não selecionada"
            })
            .w(self.width)
            .min_h(height)
            .center_y()
            .fill(colour(row_fill))
            .border_sides([1., 0., 0., 0.], colour(q.sep));
        if self.event_table {
            el = el.w_full().min_w(self.width);
        }
        if let Some(decor) = self.decor {
            el = decor(el, t);
        }
        if self.window_columns {
            let keys = self.clone();
            let widths = self.clone();
            let paint = self.clone();
            let strip = r::row()
                .key(format!(
                    "{}-column-window@{}:{}",
                    self.key,
                    row.id.len(),
                    row.id
                ))
                .w(self.width)
                .h(height - 1.)
                .center_y()
                .gap(0.)
                .virtual_cols_erased(
                    self.visible.len(),
                    self.visible[0].1.width,
                    move |_, at| Cow::Owned(keys.cell_key(index, at)),
                    move |_, at| paint.paint_cell(index, at, row_fill, &row_name),
                )
                .virtual_row_heights_erased(move |_, at| widths.visible[at].1.width)
                .virtual_overscan(0.75, 0.5);
            el = el.h(height).max_h(height).child(strip);
        } else {
            for at in 0..self.visible.len() {
                el = el.child(self.paint_cell(index, at, row_fill, &row_name));
            }
        }
        if let Some(f) = &self.pick {
            el = f(row.id.clone()).apply(ring(el, t, -2.));
            if virtualized {
                // Rune's default focus group sees only mounted rows. Reveal the logical
                // destination by its stable key, leaving selection to explicit activation.
                let previous = index.checked_sub(1).map(|i| (i, self.row_key(i)));
                let next =
                    (index + 1 < self.indices.len()).then(|| (index + 1, self.row_key(index + 1)));
                let first = (0, self.row_key(0));
                let last_index = self.indices.len() - 1;
                let last = (last_index, self.row_key(last_index));
                let columns = self.window_columns;
                let height = self.height;
                let scope = if columns {
                    format!("{}-viewport", self.key)
                } else {
                    format!("{}-body", self.key)
                };
                let row_key = self.row_key(index);
                el = el.on_key_any(move |ev, tx| {
                    if tx.focused() != Some(row_key.as_str())
                        || ev.mods.ctrl
                        || ev.mods.cmd
                        || ev.mods.alt
                        || ev.mods.shift
                    {
                        return false;
                    }
                    let dest = match ev.key {
                        r::Key::Up | r::Key::Left => previous.as_ref(),
                        r::Key::Down | r::Key::Right => next.as_ref(),
                        r::Key::Home => Some(&first),
                        r::Key::End => Some(&last),
                        _ => return false,
                    };
                    if let Some((target, key)) = dest {
                        if columns {
                            tx.scroll_to_y(scope.clone(), *target as f32 * height);
                        } else {
                            tx.scroll_into_view_in(scope.clone(), key.clone());
                        }
                        tx.focus_when_shown(key.clone(), true);
                        true
                    } else {
                        false
                    }
                });
            }
        }
        el
    }

    fn paint_cell(&self, index: usize, at: usize, row_fill: tok::Rgba, row_name: &str) -> r::El {
        let t = &self.theme;
        let q = t.tone();
        let row = &self.rows[self.indices[index]];
        let (ci, v) = &self.visible[at];
        let value = row.cells.get(*ci).map(String::as_str).unwrap_or("Ausente");
        let mut cell = r::text(value)
            .key(self.cell_key(index, at))
            .role("cell")
            .column_index(at + 1)
            .font(table_font(
                self.size,
                self.font,
                false,
                v.align == CellAlign::End,
            ))
            .color(colour(
                if self.event_table && v.id == "kind" && self.pick.is_some() {
                    q.accent_text
                } else {
                    q.text
                },
            ))
            .w(v.width)
            .px(tok::SPACE.s)
            .align(if v.align == CellAlign::End {
                r::Align::End
            } else {
                r::Align::Start
            });
        cell = if self.window_columns {
            cell.min_w(v.width).max_w(v.width).truncate().label(value)
        } else {
            cell.wrap()
        };
        if self.event_table {
            cell = cell.grow(1.).min_w(v.width);
        }
        if self.editable.contains(&v.id) {
            let address = CellAddress::new(row.id.clone(), v.id.clone());
            let name = format!("{} · {}", row_name, self.labels[*ci]);
            let wrapper = || {
                r::row()
                    .key(self.cell_key(index, at))
                    .role("cell")
                    .column_index(at + 1)
                    .w(v.width)
                    .center_y()
            };
            if let Some(editor) = &self.editor
                && editor.address == address
            {
                cell = wrapper().child(
                    editor
                        .inline(&self.key, format!("Editar {name}"), t)
                        .w_full(),
                );
            } else if !self.editing
                && let Some(open) = &self.cell_open
            {
                let edit_key = address.edit_control_key(&self.key);
                let narrow = v.width < 96.;
                let control = if narrow {
                    r::col().items_start()
                } else {
                    r::row().center_y()
                };
                let content = r::text(value)
                    .key(format!("{edit_key}-value"))
                    .font(table_font(
                        self.size,
                        self.font,
                        false,
                        v.align == CellAlign::End,
                    ))
                    .color(colour(q.text))
                    .wrap()
                    .a11y_hidden()
                    .align(if v.align == CellAlign::End {
                        r::Align::End
                    } else {
                        r::Align::Start
                    });
                let content = if narrow {
                    content.w_full()
                } else {
                    content.grow(1.).shrink()
                };
                let control = control
                    .key(edit_key.clone())
                    .role("button")
                    .label(format!("Editar {name}: {value}"))
                    .min_h(24.)
                    .w_full()
                    .px(tok::SPACE.xs)
                    .gap(tok::SPACE.xxs)
                    .child(content)
                    .child(
                        r::text("Editar")
                            .key(format!("{edit_key}-hint"))
                            .font(text_style(tok::TYPE.callout))
                            .color(colour(q.accent_text))
                            .wrap()
                            .a11y_hidden(),
                    );
                cell = wrapper().child(open(address).apply(ring(control, t, -2.)));
            }
        }
        if self.sticky && self.pinned.as_deref() == Some(v.id.as_str()) {
            // Opaque backdrop prevents scrolled text bleeding through; the child keeps its AX identity.
            cell = r::row()
                .key(addressed_key(
                    &self.key,
                    "pinned-bg",
                    &row.id,
                    &v.id,
                    self.encoded_columns.contains(&v.id),
                ))
                .role("presentation")
                .w(v.width)
                .self_stretch()
                .sticky_left(0.)
                .fill(colour(q.card))
                .child(
                    cell.self_stretch()
                        .align_y(r::Align::Center)
                        .fill(colour(row_fill)),
                );
        }
        cell
    }
}

/// Header geometry and host actions are shared by the eager and lazy paths.
struct HeaderPaint {
    key: String,
    columns: Vec<(ColumnView, String, f32)>,
    sort: Option<Sort>,
    sort_pick: Option<SortPick>,
    virtual_last: Option<(String, usize)>,
    theme: Theme,
    size: f32,
    height: f32,
    font: TableFont,
    pinned: Option<String>,
    sticky: bool,
    event_table: bool,
    window_columns: bool,
}

impl HeaderPaint {
    fn column_key(&self, at: usize) -> String {
        format!("{}-head-{}", self.key, self.columns[at].0.id)
    }

    fn paint(&self, at: usize) -> r::El {
        let t = &self.theme;
        let q = t.tone();
        let (v, name, _) = &self.columns[at];
        let ordering = self
            .sort
            .as_ref()
            .filter(|s| s.column == v.id)
            .map(|s| s.direction);
        let label = match ordering {
            Some(SortDirection::Ascending) => format!("{} ↑", name),
            Some(SortDirection::Descending) => format!("{} ↓", name),
            None => name.clone(),
        };
        let mut cell = r::row()
            .key(self.column_key(at))
            .role("columnheader")
            .column_index(at + 1)
            .label(name.clone())
            .sorted(ordering.map(|d| d == SortDirection::Ascending))
            .w(v.width)
            .min_h(32.)
            .px(tok::SPACE.s)
            .center_y()
            .child({
                let text = r::text(label)
                    .font(table_font(self.size, self.font, true, false))
                    .color(colour(if self.event_table { q.text2 } else { q.text }))
                    .align(if self.event_table && v.align == CellAlign::End {
                        r::Align::End
                    } else {
                        r::Align::Start
                    })
                    .w_full()
                    .a11y_hidden();
                if self.window_columns {
                    text.truncate()
                } else {
                    text.wrap()
                }
            });
        if self.window_columns {
            cell = cell
                .min_w(v.width)
                .max_w(v.width)
                .h(self.height)
                .max_h(self.height);
        }
        if self.event_table {
            cell = cell.grow(1.).min_w(v.width);
        }
        if let Some(f) = &self.sort_pick {
            cell = f(
                v.id.clone(),
                if ordering == Some(SortDirection::Ascending) {
                    SortDirection::Descending
                } else {
                    SortDirection::Ascending
                },
            )
            .apply(ring(cell, t, -2.));
            if self.window_columns {
                let key = self.column_key(at);
                let slot = |i| (self.column_key(i), self.columns[i].2);
                let previous = at.checked_sub(1).map(slot);
                let next = (at + 1 < self.columns.len()).then(|| slot(at + 1));
                let first = slot(0);
                let last = slot(self.columns.len() - 1);
                let last_row = self.virtual_last.clone();
                let height = self.height;
                let viewport = format!("{}-viewport", self.key);
                cell = cell.on_key_any(move |ev, tx| {
                    if tx.focused() != Some(key.as_str())
                        || ev.mods.ctrl
                        || ev.mods.cmd
                        || ev.mods.alt
                        || ev.mods.shift
                    {
                        return false;
                    }
                    if ev.key == r::Key::End
                        && let Some((row, index)) = &last_row
                    {
                        tx.scroll_to_y(viewport.clone(), *index as f32 * height);
                        tx.focus_when_shown(row.clone(), true);
                        return true;
                    }
                    let dest = match ev.key {
                        r::Key::Left => previous.as_ref(),
                        r::Key::Right => next.as_ref(),
                        r::Key::Home => Some(&first),
                        r::Key::End => Some(&last),
                        _ => None,
                    };
                    if let Some((target, x)) = dest {
                        tx.scroll_to_x(viewport.clone(), *x);
                        tx.focus_when_shown(target.clone(), true);
                        true
                    } else {
                        false
                    }
                });
            } else if let Some((last, _)) = &self.virtual_last {
                let last = last.clone();
                let scope = format!("{}-body", self.key);
                cell = cell.on_key_any(move |ev, tx| {
                    if ev.key == r::Key::End
                        && !(ev.mods.ctrl || ev.mods.cmd || ev.mods.alt || ev.mods.shift)
                    {
                        tx.scroll_into_view_in(scope.clone(), last.clone());
                        tx.focus_when_shown(last.clone(), true);
                        true
                    } else {
                        false
                    }
                });
            }
        }
        if self.sticky && self.pinned.as_deref() == Some(v.id.as_str()) {
            cell = cell.self_stretch().sticky_left(0.).fill(colour(q.tile));
        }
        cell
    }
}

fn mount_rows<S: 'static>(stack: r::El, paint: Rc<RowPaint>) -> r::El {
    let keys = paint.clone();
    let fixed_height = paint.window_columns.then_some(paint.height);
    let stack = stack
        .growth(r::GrowthSpec::default())
        .virtual_rows::<S>(
            paint.indices.len(),
            paint.height,
            move |_, i| Cow::Owned(keys.row_key(i)),
            move |_, i| paint.paint(i, true),
        )
        .virtual_overscan(0.75, 0.5);
    if let Some(height) = fixed_height {
        stack.virtual_row_heights_erased(move |_, _| height)
    } else {
        stack
    }
}

/// Application owns rows, order, sorting, selection, draft and applied presentation.
/// Column edits affect this instance only; the renderer never sorts or persists rows.
/// Cell author keys preserve the row/column spelling unless a column ID has another
/// full schema column ID as a proper dash-suffix. Those columns use a separate
/// length-prefixed address key; host IDs are unchanged.
/// ```
/// use sync_labs_ui_rune::{DataTable,Column,Row,Theme,Accent};
/// let _=DataTable::new("table",&[Column::new("title","Title")],&[Row::new("a",vec!["Demo".into()])]).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct DataTable {
    key: String,
    label: String,
    columns: Vec<Column>,
    rows: Rc<[Row]>,
    selected: Vec<String>,
    sort: Option<Sort>,
    state: TableState,
    presentation: TablePresentation,
    pick: Option<Pick>,
    sort_pick: Option<SortPick>,
    edit: Option<Edit>,
    layout: Option<ColumnLayout>,
    viewport_width: Option<f32>,
    layout_edit: Option<LayoutEdit>,
    controls: bool,
    banded: bool,
    event_table: bool,
    row_decor: Option<fn(r::El, &Theme) -> r::El>,
    virtual_rows: Option<VirtualRows>,
    filter: Option<TableFilter>,
    filter_controls: Option<Node>,
    editable: Vec<String>,
    cell_open: Option<CellOpen>,
    cell_editor: Option<Rc<TableCellEdit>>,
}
impl DataTable {
    pub fn new(key: impl Into<String>, columns: &[Column], rows: &[Row]) -> Self {
        Self::from_shared_rows(key, columns, Rc::from(rows))
    }
    /// Reuse an immutable, host-owned row snapshot without cloning every row on each view.
    /// Replace the snapshot when the app filters, sorts or edits data.
    pub fn from_shared_rows(key: impl Into<String>, columns: &[Column], rows: Rc<[Row]>) -> Self {
        Self {
            key: key.into(),
            label: "Tabela".into(),
            columns: columns.to_vec(),
            rows,
            selected: Vec::new(),
            sort: None,
            state: TableState::Ready,
            presentation: TablePresentation::default(),
            pick: None,
            sort_pick: None,
            edit: None,
            layout: None,
            viewport_width: None,
            layout_edit: None,
            controls: false,
            banded: false,
            event_table: false,
            row_decor: None,
            virtual_rows: None,
            filter: None,
            filter_controls: None,
            editable: Vec::new(),
            cell_open: None,
            cell_editor: None,
        }
    }
    /// Opt into a vertically bounded, lazy row window. The header stays outside the body
    /// scroll; horizontal column layout and pinning remain shared with the header. Pass
    /// the exact application state type `S`, as with the component's callbacks. The body
    /// height is clamped to 44..1200 logical points (non-finite values use 320). Rows beyond
    /// the viewport and overscan are not built or in the accessibility tree; row count and indices describe the
    /// whole prepared dataset. Arrow/Home/End on a row reveal logical neighbours without
    /// selecting; Enter/Space/pointer activate the host callback. Use `from_shared_rows`
    /// with reusable host snapshots for large datasets. Keys are checked on each commit.
    /// ```
    /// use sync_labs_ui_rune::{DataTable, Column, Row, Theme, Accent};
    /// let rows: std::rc::Rc<[Row]> = vec![Row::new("a", vec!["A".into()])].into();
    /// let _ = DataTable::from_shared_rows("records", &[Column::new("name", "Name")], rows)
    ///     .virtual_rows::<()>(320.).build(&Theme::new(false, Accent::Blue));
    /// ```
    pub fn virtual_rows<S: 'static>(self, body_height: f32) -> Self {
        self.virtual_window::<S>(body_height, false)
    }

    /// Opt into lazy windows on both axes with a sticky header and fixed-density
    /// single-line cells. Values and names remain complete in the accessibility tree;
    /// width, order and visibility are taken from the validated host presentation.
    /// A requested pin, inline editing or custom decorated/event rows suspend horizontal
    /// windowing with a visible status and keep the existing row-only behavior.
    /// Presentation controls are outside the window. The last windowing method wins.
    /// ```
    /// use sync_labs_ui_rune::{DataTable, Column, Row, Theme, Accent};
    /// let rows: std::rc::Rc<[Row]> = vec![Row::new("a", vec!["A".into()])].into();
    /// let _ = DataTable::from_shared_rows("records", &[Column::new("name", "Name")], rows)
    ///     .virtual_cells::<()>(320.).build(&Theme::new(false, Accent::Blue));
    /// ```
    pub fn virtual_cells<S: 'static>(self, body_height: f32) -> Self {
        self.virtual_window::<S>(body_height, true)
    }

    fn virtual_window<S: 'static>(mut self, body_height: f32, columns: bool) -> Self {
        self.virtual_rows = Some(VirtualRows {
            body_height: if body_height.is_finite() {
                body_height.clamp(44., 1200.)
            } else {
                320.
            },
            columns,
            mount: mount_rows::<S>,
        });
        self
    }
    /// Opt into data-table option 3 (`data-table-3.html`): even `.demo-table` rows
    /// use side fill, and `.table-scroll` has a separator ring.
    pub fn banded(mut self) -> Self {
        self.banded = true;
        self
    }
    pub(crate) fn event_table(mut self) -> Self {
        self.event_table = true;
        self
    }
    pub fn label(mut self, v: impl Into<String>) -> Self {
        self.label = v.into();
        self
    }
    pub fn selected(mut self, ids: &[String]) -> Self {
        self.selected = ids.to_vec();
        self
    }
    pub fn sort(mut self, s: Option<Sort>) -> Self {
        self.sort = s;
        self
    }
    pub fn state(mut self, s: TableState) -> Self {
        self.state = s;
        self
    }
    pub fn presentation(mut self, p: &TablePresentation) -> Self {
        self.presentation = p.clone();
        self
    }
    /// Opt into display order and one pinned leading column. Pass actual viewport width
    /// in logical points; unknown or insufficient width suspends the pin without changing it.
    /// ```
    /// use sync_labs_ui_rune::{DataTable, Column, ColumnLayout, Theme, Accent};
    /// let layout = ColumnLayout { order: vec!["sensor".into()], pinned_left: Some("sensor".into()) };
    /// let _ = DataTable::new("measurements", &[Column::new("sensor", "Sensor")], &[])
    ///     .column_layout(&layout, Some(480.)).build(&Theme::new(false, Accent::Blue));
    /// ```
    pub fn column_layout(mut self, layout: &ColumnLayout, viewport_width: Option<f32>) -> Self {
        self.layout = Some(layout.clone());
        self.viewport_width = viewport_width;
        self
    }
    /// Emit layout intents from the opt-in presentation controls. The host validates
    /// layout and presentation together and commits/resets/cancels both via PresentationEdit.
    pub fn on_column_layout_edit<S: 'static>(
        mut self,
        f: impl Fn(&mut S, ColumnLayoutEdit, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.layout_edit = Some(Rc::new(move |edit| {
            let f = f.clone();
            act(move |s, tx| f(s, edit.clone(), tx))
        }));
        self
    }
    pub fn presentation_controls(mut self, on: bool) -> Self {
        self.controls = on;
        self
    }
    pub(crate) fn row_decor(mut self, decor: fn(r::El, &Theme) -> r::El) -> Self {
        self.row_decor = Some(decor);
        self
    }
    pub fn on_select<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.pick = Some(Rc::new(move |id| {
            let f = f.clone();
            act(move |s, tx| f(s, id.clone(), tx))
        }));
        self
    }
    pub fn on_sort<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, SortDirection, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.sort_pick = Some(Rc::new(move |id, direction| {
            let f = f.clone();
            act(move |s, tx| f(s, id.clone(), direction, tx))
        }));
        self
    }
    pub fn on_presentation<S: 'static>(
        mut self,
        f: impl Fn(&mut S, PresentationEdit, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.edit = Some(Rc::new(move |edit| {
            let f = f.clone();
            act(move |s, tx| f(s, edit.clone(), tx))
        }));
        self
    }
    /// Optional query toolbar; the app retains and applies its query to prepare rows.
    pub fn filter(mut self, filter: TableFilter) -> Self {
        self.filter = Some(filter);
        self
    }
    /// Additional host-composed filters (e.g. per-column selectors), outside the row window.
    pub fn filter_controls(mut self, controls: Node) -> Self {
        self.filter_controls = Some(controls);
        self
    }
    /// Declare editable column IDs. Default has no editing actions.
    pub fn editable_columns<T: AsRef<str>>(mut self, ids: &[T]) -> Self {
        self.editable = ids.iter().map(|id| id.as_ref().to_owned()).collect();
        self
    }
    /// Explicit open request; return true only after creating the session. The table then
    /// requests focus of the inline editor.
    pub fn on_edit_cell<S: 'static>(
        mut self,
        f: impl Fn(&mut S, CellAddress, &mut Tx<'_>) -> bool + 'static,
    ) -> Self {
        let f = Rc::new(f);
        let input = format!("{}-editor-input", self.key);
        self.cell_open = Some(Rc::new(move |address| {
            let f = f.clone();
            let input = input.clone();
            act(move |s, tx| {
                if f(s, address.clone(), tx) {
                    tx.focus_when_shown(&input);
                }
            })
        }));
        self
    }
    /// Active host session. If target/revision is unavailable, only cancel is offered.
    pub fn cell_editor(mut self, editor: TableCellEdit) -> Self {
        self.cell_editor = Some(Rc::new(editor));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let schema: Vec<_> = self.columns.iter().map(Column::spec).collect();
        let mut root = r::col().key(self.key.clone()).w_full().gap(tok::SPACE.s);
        if let Some(filter) = self.filter {
            root = root.child(filter.build(t));
        }
        if let Some(controls) = self.filter_controls {
            root = root.child(controls.el);
        }
        let Ok(p) = self.presentation.validated(&schema) else {
            if let Some(editor) = &self.cell_editor {
                root = root.child(editor.panel(
                    &self.key,
                    &editor.address.column_id,
                    false,
                    self.virtual_rows.is_some(),
                    t,
                ));
            }
            return Node::from_el(
                root.child(
                    r::text("Configuração de tabela inválida")
                        .key(format!("{}-state", self.key))
                        .role("alert")
                        .color(colour(q.red_text))
                        .wrap(),
                ),
            );
        };
        let layout = match self
            .layout
            .as_ref()
            .map(|l| l.validated(&schema, &p))
            .transpose()
        {
            Ok(l) => l,
            Err(_) => {
                if let Some(editor) = &self.cell_editor {
                    root = root.child(editor.panel(
                        &self.key,
                        &editor.address.column_id,
                        false,
                        self.virtual_rows.is_some(),
                        t,
                    ));
                }
                return Node::from_el(
                    root.child(
                        r::text("Ordem ou fixação de colunas inválida")
                            .key(format!("{}-state", self.key))
                            .role("alert")
                            .color(colour(q.red_text))
                            .wrap(),
                    ),
                );
            }
        };
        let order: Vec<_> = match &layout {
            Some(l) => l
                .order
                .iter()
                .map(|id| schema.iter().position(|s| &s.id == id).unwrap())
                .collect(),
            None => (0..schema.len()).collect(),
        };
        let visible: Vec<_> = order
            .iter()
            .copied()
            .filter(|&i| p.columns[i].visible)
            .map(|i| (i, &p.columns[i]))
            .collect();
        let pinned = layout.as_ref().and_then(|l| l.pinned_left.as_deref());
        let sticky = pinned.is_some()
            && self.viewport_width.is_some_and(|w| {
                let remaining = if visible.len() > 1 { 48. } else { 0. };
                w.is_finite() && w >= visible[0].1.width + remaining
            });
        if pinned.is_some() && !sticky {
            root = root.child(
                r::text("Fixação suspensa por largura; redimensione ou desafixe")
                    .key(format!("{}-pin-status", self.key))
                    .role("status")
                    .color(colour(q.text2))
                    .wrap(),
            );
        }
        if visible.is_empty() {
            if let Some(editor) = &self.cell_editor {
                root = root.child(editor.panel(
                    &self.key,
                    &editor.address.column_id,
                    false,
                    self.virtual_rows.is_some(),
                    t,
                ));
            }
            return Node::from_el(
                root.child(
                    r::text("Sem colunas")
                        .key(format!("{}-state", self.key))
                        .role("status")
                        .color(colour(q.text2))
                        .wrap(),
                ),
            );
        }
        let requested_columns = self.virtual_rows.is_some_and(|v| v.columns);
        let window_columns = requested_columns
            && pinned.is_none()
            && self.editable.is_empty()
            && self.cell_open.is_none()
            && self.cell_editor.is_none()
            && self.row_decor.is_none()
            && !self.event_table;
        if requested_columns && !window_columns {
            root = root.child(
                r::text("Janela horizontal suspensa para fixação, edição ou linhas especiais")
                    .key(format!("{}-column-window-status", self.key))
                    .role("status")
                    .color(colour(q.text2))
                    .wrap(),
            );
        }
        let width = visible.iter().map(|(_, c)| c.width).sum::<f32>();
        let size = p.font_size();
        let height: f32 = match p.density {
            Density::Comfortable => 44.,
            Density::Compact => 36.,
            Density::Dense => 32.,
        };
        let height = if window_columns {
            height.max((size * 1.4).ceil() + 1.)
        } else {
            height
        };
        let mut seen = HashSet::new();
        let indices = if self.state == TableState::Ready {
            self.rows
                .iter()
                .enumerate()
                .filter_map(|(i, row)| {
                    (!row.id.is_empty() && seen.insert(row.id.as_str())).then_some(i)
                })
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        let editing = self.cell_editor.is_some();
        let mut active_editor = None;
        if let Some(editor) = &self.cell_editor {
            let target_row = indices
                .iter()
                .find(|&&i| self.rows[i].id == editor.address.row_id)
                .map(|&i| &self.rows[i]);
            let target_col = visible
                .iter()
                .find(|(_, v)| v.id == editor.address.column_id)
                .map(|(i, _)| &self.columns[*i]);
            let valid = editor.enabled()
                && target_row.is_some()
                && target_col.is_some()
                && self.editable.contains(&editor.address.column_id);
            let label = format!(
                "{} · {}",
                editor.address.row_id,
                target_col
                    .map(|c| c.label.as_str())
                    .unwrap_or(&editor.address.column_id)
            );
            root =
                root.child(editor.panel(&self.key, &label, valid, self.virtual_rows.is_some(), t));
            if valid {
                active_editor = Some(editor.clone());
            }
        }
        let row_count = indices.len();
        let virtual_last = if self.virtual_rows.is_some() && self.pick.is_some() {
            indices.last().map(|&i| {
                (
                    format!("{}-row-{}", self.key, self.rows[i].id),
                    indices.len() - 1,
                )
            })
        } else {
            None
        };
        let mut table = r::col()
            .role("table")
            .focus_group()
            .label(self.label)
            .key(format!("{}-table", self.key))
            .w(width.max(48.))
            .radius(tok::RADIUS.card)
            .fill(colour(q.card));
        let mut header = r::row()
            .role("row")
            .row_index(1)
            .key(format!("{}-header", self.key))
            .w(width.max(48.))
            .min_h(height)
            .fill(colour(if self.event_table { q.side } else { q.tile }));
        if self.event_table {
            table = table.w_full();
            header = header.w_full().min_w(width.max(48.));
        }
        let mut offset = 0.;
        let header_columns = visible
            .iter()
            .map(|&(i, v)| {
                let left = offset;
                offset += v.width;
                ((*v).clone(), self.columns[i].label.clone(), left)
            })
            .collect();
        let header_paint = Rc::new(HeaderPaint {
            key: self.key.clone(),
            columns: header_columns,
            sort: self.sort.clone(),
            sort_pick: self.sort_pick.clone(),
            virtual_last,
            theme: *t,
            size,
            height,
            font: p.font,
            pinned: pinned.map(str::to_owned),
            sticky,
            event_table: self.event_table,
            window_columns,
        });
        if window_columns {
            let keys = header_paint.clone();
            let widths = header_paint.clone();
            let paint = header_paint.clone();
            header = header
                .h(height)
                .max_h(height)
                .sticky_top(0.)
                .gap(0.)
                .virtual_cols_erased(
                    header_paint.columns.len(),
                    header_paint.columns[0].0.width,
                    move |_, at| Cow::Owned(keys.column_key(at)),
                    move |_, at| paint.paint(at),
                )
                .virtual_row_heights_erased(move |_, at| widths.columns[at].0.width)
                .virtual_overscan(0.75, 0.5);
        } else {
            for at in 0..visible.len() {
                header = header.child(header_paint.paint(at));
            }
        }
        table = table.child(header);
        let paint = Rc::new(RowPaint {
            key: self.key.clone(),
            rows: self.rows,
            indices,
            visible: visible
                .iter()
                .map(|(i, view)| (*i, (*view).clone()))
                .collect(),
            labels: self.columns.iter().map(|c| c.label.clone()).collect(),
            selected: self.selected,
            width: width.max(48.),
            height,
            size,
            font: p.font,
            pinned: pinned.map(str::to_owned),
            sticky,
            banded: self.banded,
            event_table: self.event_table,
            theme: *t,
            pick: self.pick,
            decor: self.row_decor,
            editable: self.editable,
            cell_open: self.cell_open,
            editor: active_editor,
            editing,
            window_columns,
            encoded_columns: ambiguous_columns(&schema),
        });
        if row_count > 0 {
            if let Some(virtual_rows) = self.virtual_rows {
                let list = (virtual_rows.mount)(
                    r::col().key(format!("{}-rows", self.key)).w(width.max(48.)),
                    paint.clone(),
                );
                if window_columns {
                    table = table.child(list);
                } else {
                    let body = r::col()
                        .key(format!("{}-body", self.key))
                        .w(width.max(48.))
                        .h(virtual_rows.body_height)
                        .scroll(r::ScrollSpec {
                            stick_bottom: false,
                        })
                        .child(list);
                    table = table.child(body);
                }
            } else {
                for i in 0..row_count {
                    table = table.child(paint.paint(i, false));
                }
            }
        }
        let status = match self.state {
            TableState::Loading => Some(("Carregando".to_owned(), false)),
            TableState::Error(msg) => Some((msg, true)),
            TableState::Ready if row_count == 0 => Some(("Sem dados".into(), false)),
            _ => None,
        };
        if let Some((msg, error)) = status {
            table = table.child(
                r::text(msg)
                    .key(format!("{}-state", self.key))
                    .role(if error { "alert" } else { "status" })
                    .color(colour(if error { q.red_text } else { q.text2 }))
                    .padding(tok::SPACE.m)
                    .wrap(),
            );
        }
        table = table.row_count(row_count + 1).column_count(visible.len());
        let mut viewport = if window_columns {
            r::col()
                .w_full()
                .h(self.virtual_rows.unwrap().body_height + height)
                .scroll_xy()
        } else {
            r::row().w_full().scroll_x()
        };
        if self.banded || self.event_table || layout.is_some() || self.virtual_rows.is_some() {
            viewport = viewport.key(format!("{}-viewport", self.key));
        }
        if self.event_table {
            viewport = viewport
                .radius(tok::RADIUS.field)
                .clip_rounded(tok::RADIUS.field)
                .border(1., colour(q.sep));
        } else if self.banded {
            viewport = viewport
                // data-table-3.html: `.table-scroll{border-radius:10px}`.
                .radius(tok::RADIUS.field)
                .clip_rounded(tok::RADIUS.field)
                .box_shadow(r::Shadow {
                    x: 0.,
                    y: 0.,
                    blur: 0.,
                    spread: VIEWPORT_RING,
                    color: colour(q.sep),
                    inset: false,
                });
        }
        root = root.child(viewport.child(table));
        if self.controls
            && let Some(edit) = self.edit
        {
            let button = |id: &str, name: String, request: PresentationEdit, disabled: bool| {
                let checked = match &request {
                    PresentationEdit::Density(v) => Some(*v == p.density),
                    PresentationEdit::Font(_) => Some(p.font == TableFont::Mono),
                    PresentationEdit::Scale(v) => Some(*v == p.scale_pct),
                    PresentationEdit::Visibility(id, _) => {
                        p.columns.iter().find(|c| &c.id == id).map(|c| c.visible)
                    }
                    PresentationEdit::Align(id, _) => p
                        .columns
                        .iter()
                        .find(|c| &c.id == id)
                        .map(|c| c.align == CellAlign::End),
                    _ => None,
                };
                let mut el = r::row()
                    .key(format!("{}-pref-{id}", self.key))
                    .role("button")
                    .label(name.clone())
                    .min_w(32.)
                    .min_h(32.)
                    .padding(tok::SPACE.s)
                    .radius(tok::RADIUS.control)
                    .fill(colour(if checked == Some(true) {
                        q.fill2
                    } else {
                        q.fill
                    }))
                    .child(r::text(name).color(colour(q.text)).wrap().a11y_hidden());
                if let Some(on) = checked {
                    el = el.checked(on);
                }
                if disabled {
                    el.disabled(true)
                } else {
                    edit(request).apply(ring(el, t, -2.))
                }
            };
            let mut options = r::col()
                .role("group")
                .label("Preferências desta instância")
                .w_full()
                .gap(tok::SPACE.s)
                .padding(tok::SPACE.s)
                .fill(colour(q.tile))
                .radius(tok::RADIUS.card);
            let mut modes = r::row().w_full().flex_wrap().gap(tok::SPACE.xs);
            for density in [Density::Dense, Density::Compact, Density::Comfortable] {
                modes = modes.child(button(
                    &format!("density-{density:?}"),
                    format!("{density:?}"),
                    PresentationEdit::Density(density),
                    false,
                ));
            }
            modes = modes
                .child(button(
                    "font",
                    format!("Fonte {:?}", p.font),
                    PresentationEdit::Font(if p.font == TableFont::Mono {
                        TableFont::System
                    } else {
                        TableFont::Mono
                    }),
                    false,
                ))
                .child(button(
                    "size-less",
                    format!("Tamanho {} −", p.base_size),
                    PresentationEdit::BaseSize(p.base_size.saturating_sub(1)),
                    p.base_size <= 10,
                ))
                .child(button(
                    "size-more",
                    format!("Tamanho {} +", p.base_size),
                    PresentationEdit::BaseSize(p.base_size.saturating_add(1)),
                    p.base_size >= 16,
                ));
            for scale in [100, 125, 150] {
                modes = modes.child(button(
                    &format!("scale-{scale}"),
                    format!("{scale}%"),
                    PresentationEdit::Scale(scale),
                    false,
                ));
            }
            options = options.child(modes);
            for (at, &i) in order.iter().enumerate() {
                let (c, spec, column) = (&p.columns[i], &schema[i], &self.columns[i]);
                let mut controls = r::row()
                    .w_full()
                    .flex_wrap()
                    .gap(tok::SPACE.xs)
                    .child(button(
                        &format!("visible-{}", c.id),
                        format!("{} {}", if c.visible { "✓" } else { "○" }, column.label),
                        PresentationEdit::Visibility(c.id.clone(), !c.visible),
                        spec.mandatory
                            || (c.visible && visible.len() == 1)
                            || pinned == Some(c.id.as_str()),
                    ))
                    .child(button(
                        &format!("narrow-{}", c.id),
                        format!("Largura {}: {} −", column.label, c.width),
                        PresentationEdit::Width(c.id.clone(), c.width - 24.),
                        c.width <= 48.,
                    ))
                    .child(button(
                        &format!("wide-{}", c.id),
                        format!("Largura {}: {} +", column.label, c.width),
                        PresentationEdit::Width(c.id.clone(), c.width + 24.),
                        c.width >= 640.,
                    ))
                    .child(button(
                        &format!("align-{}", c.id),
                        format!("Alinhar {} {:?}", column.label, c.align),
                        PresentationEdit::Align(
                            c.id.clone(),
                            if c.align == CellAlign::End {
                                CellAlign::Start
                            } else {
                                CellAlign::End
                            },
                        ),
                        false,
                    ));
                if let (Some(layout), Some(edit)) = (&layout, &self.layout_edit) {
                    let layout_button =
                        |suffix: &str,
                         name: String,
                         request: Option<ColumnLayoutEdit>,
                         checked: Option<bool>| {
                            let mut el = r::row()
                                .key(format!("{}-pref-{suffix}-{}", self.key, c.id))
                                .role("button")
                                .label(name.clone())
                                .min_w(32.)
                                .min_h(32.)
                                .padding(tok::SPACE.s)
                                .radius(tok::RADIUS.control)
                                .fill(colour(if checked == Some(true) {
                                    q.fill2
                                } else {
                                    q.fill
                                }))
                                .child(r::text(name).color(colour(q.text)).wrap().a11y_hidden());
                            if let Some(on) = checked {
                                el = el.checked(on);
                            }
                            match request
                                .filter(|req| layout.edited(req.clone(), &schema, &p).is_ok())
                            {
                                Some(req) => edit(req).apply(ring(el, t, -2.)),
                                None => el.disabled(true),
                            }
                        };
                    let adjacent = |other: Option<&usize>| {
                        other.map(|&j| ColumnLayoutEdit::SwapAdjacent {
                            id: c.id.clone(),
                            other: schema[j].id.clone(),
                        })
                    };
                    let is_pinned = pinned == Some(c.id.as_str());
                    controls = controls
                        .child(layout_button(
                            "left",
                            format!("Mover {} para esquerda", column.label),
                            adjacent(at.checked_sub(1).and_then(|j| order.get(j))),
                            None,
                        ))
                        .child(layout_button(
                            "right",
                            format!("Mover {} para direita", column.label),
                            adjacent(order.get(at + 1)),
                            None,
                        ))
                        .child(layout_button(
                            "pin",
                            format!(
                                "{} {}",
                                if is_pinned { "Desafixar" } else { "Fixar" },
                                column.label
                            ),
                            Some(if is_pinned {
                                ColumnLayoutEdit::Unpin
                            } else {
                                ColumnLayoutEdit::Pin(c.id.clone())
                            }),
                            Some(is_pinned),
                        ));
                }
                options = options.child(controls);
            }
            options = options.child(
                r::row()
                    .flex_wrap()
                    .gap(tok::SPACE.s)
                    .child(button(
                        "apply",
                        "Aplicar".into(),
                        PresentationEdit::Apply,
                        false,
                    ))
                    .child(button(
                        "cancel",
                        "Cancelar".into(),
                        PresentationEdit::Cancel,
                        false,
                    ))
                    .child(button(
                        "reset",
                        "Restaurar".into(),
                        PresentationEdit::Reset,
                        false,
                    )),
            );
            root = root.child(options);
        }
        Node::from_el(root)
    }
}
