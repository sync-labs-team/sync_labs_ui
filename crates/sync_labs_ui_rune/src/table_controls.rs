//! Opt-in host-owned filter and explicit cell-edit controls for DataTable.
use crate::theme::colour;
use crate::{Button, TextEdit, TextField, Theme, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;

type ButtonBind = Box<dyn FnOnce(Button) -> Button>;

/// Query controls only. The application owns the draft, applies/clears the query,
/// and supplies the resulting row snapshot and counts; the table never filters data itself.
/// ```
/// use sync_labs_ui_rune::{Accent, DataTable, Column, TableFilter, TextEdit, Theme};
/// let query = TextEdit::new("");
/// let table = DataTable::new("records", &[Column::new("name", "Name")], &[])
///     .filter(TableFilter::new("query", "Filter records", &query).counts(0, 0));
/// let _ = table.build(&Theme::new(false, Accent::Blue));
/// ```
pub struct TableFilter {
    key: String,
    label: String,
    field: TextField,
    counts: Option<(usize, usize)>,
    error: Option<String>,
    apply: Option<ButtonBind>,
    clear: Option<ButtonBind>,
}
impl TableFilter {
    pub fn new(key: impl Into<String>, label: impl Into<String>, query: &TextEdit) -> Self {
        let key = key.into();
        let label = label.into();
        Self {
            field: TextField::new(format!("{key}-field"), query, false).label(label.clone()),
            key,
            label,
            counts: None,
            error: None,
            apply: None,
            clear: None,
        }
    }
    /// Host-supplied counts of prepared matches and the unfiltered dataset.
    pub fn counts(mut self, shown: usize, total: usize) -> Self {
        self.counts = Some((shown, total));
        self
    }
    pub fn error(mut self, error: impl Into<String>) -> Self {
        let e = error.into();
        self.error = (!e.trim().is_empty()).then_some(e);
        self
    }
    pub fn on_edit<S: 'static>(
        mut self,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    ) -> Self {
        self.field = self.field.on_edit(access);
        self
    }
    /// Apply explicitly by Return in the field or by pressing the Apply button.
    pub fn on_apply<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        let f = Rc::new(f);
        let g = f.clone();
        self.field = self.field.on_submit(move |s, tx| g(s, tx));
        self.apply = Some(Box::new(move |b| b.on_press(move |s, tx| f(s, tx))));
        self
    }
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.clear = Some(Box::new(move |b| b.on_press(f)));
        self
    }
    pub(crate) fn build(self, t: &Theme) -> r::El {
        let mut root = r::col().key(self.key.clone()).w_full().gap(tok::SPACE.xs);
        root = root.child(
            r::text(self.label)
                .key(format!("{}-label", self.key))
                .color(colour(t.tone().text))
                .wrap(),
        );
        root = root.child(self.field.build(t).el);
        let mut actions = r::row().w_full().gap(tok::SPACE.xs).center_y();
        let apply = Button::row(format!("{}-apply", self.key), "Aplicar filtro")
            .fit_row(true)
            .disabled(self.apply.is_none());
        let clear = Button::row(format!("{}-clear", self.key), "Limpar filtro")
            .fit_row(true)
            .disabled(self.clear.is_none());
        actions = actions
            .child(
                if let Some(f) = self.apply {
                    f(apply)
                } else {
                    apply
                }
                .build(t)
                .el,
            )
            .child(
                if let Some(f) = self.clear {
                    f(clear)
                } else {
                    clear
                }
                .build(t)
                .el,
            );
        root = root.child(actions);
        if let Some((shown, total)) = self.counts {
            root = root.child(
                r::text(format!("{shown} / {total} registros"))
                    .key(format!("{}-count", self.key))
                    .role("status")
                    .color(colour(t.tone().text2))
                    .wrap(),
            );
        }
        if let Some(error) = self.error {
            root = root.child(
                r::text(error)
                    .key(format!("{}-error", self.key))
                    .role("alert")
                    .color(colour(t.tone().red_text))
                    .wrap(),
            );
        }
        root
    }
}

/// Stable host identity of a cell, independent of its current visible row/column index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellAddress {
    pub row_id: String,
    pub column_id: String,
}
impl CellAddress {
    pub fn new(row_id: impl Into<String>, column_id: impl Into<String>) -> Self {
        Self {
            row_id: row_id.into(),
            column_id: column_id.into(),
        }
    }
    /// Stable key of the edit affordance, usable for returning focus after a session.
    pub fn edit_control_key(&self, table: &str) -> String {
        format!(
            "{table}-edit-{}:{}-{}",
            self.row_id.len(),
            self.row_id,
            self.column_id
        )
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellEditAction {
    Commit,
    Cancel,
}

type DraftBind = Rc<dyn Fn(TextField) -> TextField>;
type EditorButton = Rc<dyn Fn(Button, CellAddress, u64, CellEditAction) -> Button>;
type EditorField = Rc<dyn Fn(TextField, CellAddress, u64) -> TextField>;

/// One explicit inline cell-edit session, with a persistent action bar outside the row window.
/// Keep the draft and revision in the application. Use a fresh revision for each session and
/// invalidate it when an external change makes the draft stale. Commit's callback must revalidate identity,
/// revision and value before replacing its immutable row snapshot. Blur never commits.
/// Current revision mismatch, a filtered/removed row, or hidden/read-only column disables commit.
/// ```
/// use sync_labs_ui_rune::{Accent, CellAddress, Column, DataTable, Row, TableCellEdit, TextEdit, Theme};
/// let draft = TextEdit::new("New name");
/// let editor = TableCellEdit::new(CellAddress::new("record-a", "name"), 1, 1, &draft)
///     .on_draft(|state: &mut TextEdit| state)
///     .on_action(|_state: &mut TextEdit, _cell, _revision, _action, _tx| {
///         // Application validates and updates its own model, or cancels the draft.
///     });
/// let table = DataTable::new("records", &[Column::new("name", "Name")],
///                           &[Row::new("record-a", vec!["Original".into()])]);
/// let _ = table.editable_columns(&["name"]).cell_editor(editor).build(&Theme::new(false, Accent::Blue));
/// ```
pub struct TableCellEdit {
    pub(crate) address: CellAddress,
    revision: u64,
    pub(crate) current: bool,
    draft: TextEdit,
    error: Option<String>,
    bind: Option<DraftBind>,
    button: Option<EditorButton>,
    field: Option<EditorField>,
}
impl TableCellEdit {
    pub fn new(
        address: CellAddress,
        revision: u64,
        current_revision: u64,
        draft: &TextEdit,
    ) -> Self {
        Self {
            address,
            revision,
            current: revision == current_revision,
            draft: draft.snapshot(),
            error: None,
            bind: None,
            button: None,
            field: None,
        }
    }
    pub fn error(mut self, error: impl Into<String>) -> Self {
        let e = error.into();
        self.error = (!e.trim().is_empty()).then_some(e);
        self
    }
    pub fn on_draft<S: 'static>(
        mut self,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    ) -> Self {
        let access = Rc::new(access);
        self.bind = Some(Rc::new(move |field| {
            let access = access.clone();
            field.on_edit(move |s| access(s))
        }));
        self
    }
    /// Commit or Cancel with the captured stable cell identity and revision. The host decides
    /// whether a commit succeeds, reports validation errors, and ends the session. On successful
    /// completion, the host may return focus using `CellAddress::edit_control_key` if available.
    pub fn on_action<S: 'static>(
        mut self,
        f: impl Fn(&mut S, CellAddress, u64, CellEditAction, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        let g = f.clone();
        self.button = Some(Rc::new(move |b, cell, revision, action| {
            let g = g.clone();
            b.on_press(move |s, tx| g(s, cell.clone(), revision, action, tx))
        }));
        self.field = Some(Rc::new(move |field, cell, revision| {
            let submit = f.clone();
            let cancel = f.clone();
            let c = cell.clone();
            field
                .on_submit(move |s, tx| submit(s, c.clone(), revision, CellEditAction::Commit, tx))
                .map_input(move |el| {
                    el.on_input_key(move |s: &mut S, ev, tx| {
                        if ev.key == r::Key::Escape {
                            cancel(
                                s,
                                cell.clone(),
                                revision,
                                CellEditAction::Cancel,
                                &mut Tx::new(tx),
                            );
                            true
                        } else {
                            false
                        }
                    })
                })
        }));
        self
    }
    pub(crate) fn enabled(&self) -> bool {
        self.current && self.bind.is_some() && self.button.is_some() && self.field.is_some()
    }
    pub(crate) fn inline(&self, key: &str, label: String, t: &Theme) -> r::El {
        let mut field = TextField::new(format!("{key}-editor"), &self.draft, false)
            .label(label)
            .map_input(|el| el.h(24.));
        if let Some(bind) = &self.bind {
            field = bind(field);
        }
        if let Some(bind) = &self.field {
            field = bind(field, self.address.clone(), self.revision);
        }
        field.build(t).el
    }
    pub(crate) fn panel(
        &self,
        key: &str,
        label: &str,
        valid: bool,
        virtualized: bool,
        t: &Theme,
    ) -> r::El {
        let mut root = r::col()
            .key(format!("{key}-edit-panel"))
            .w_full()
            .gap(tok::SPACE.xs);
        root = root.child(
            r::text(format!("Edição: {label}"))
                .role("status")
                .color(colour(t.tone().text))
                .wrap(),
        );
        if !valid {
            root = root.child(
                r::text("Célula ou revisão indisponível; cancele a edição")
                    .key(format!("{key}-edit-error"))
                    .role("alert")
                    .color(colour(t.tone().red_text))
                    .wrap(),
            );
        } else if let Some(error) = &self.error {
            root = root.child(
                r::text(error)
                    .key(format!("{key}-edit-error"))
                    .role("alert")
                    .color(colour(t.tone().red_text))
                    .wrap(),
            );
        }
        let mut actions = r::row().w_full().center_y().gap(tok::SPACE.xs);
        for (suffix, label, action, disabled) in [
            ("save", "Salvar", CellEditAction::Commit, !valid),
            (
                "cancel",
                "Cancelar",
                CellEditAction::Cancel,
                self.button.is_none(),
            ),
        ] {
            let mut b = Button::row(format!("{key}-edit-{suffix}"), label)
                .fit_row(true)
                .disabled(disabled);
            if let Some(bind) = &self.button {
                b = bind(b, self.address.clone(), self.revision, action);
            }
            actions = actions.child(b.build(t).el);
        }
        if valid {
            let destination = format!("{key}-row-{}", self.address.row_id);
            let scope = format!("{key}-body");
            let input = format!("{key}-editor-input");
            actions = actions.child(
                Button::row(format!("{key}-edit-reveal"), "Revelar célula")
                    .fit_row(true)
                    .build(t)
                    .el
                    .on_press_tx_any(move |tx| {
                        if virtualized {
                            tx.scroll_into_view_in(scope.clone(), destination.clone());
                        } else {
                            tx.scroll_into_view(destination.clone());
                        }
                        tx.focus_when_shown(input.clone(), true);
                    })
                    .press_on_return(),
            );
        }
        root.child(actions)
    }
}
