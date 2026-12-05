use super::*;
use crate::testing::{Harness, Key};
use std::rc::Rc;

struct State {
    all: Rc<[Row]>,
    shown: Rc<[Row]>,
    query: TextEdit,
    active_query: String,
    filter_error: String,
    high_only: bool,
    reordered: bool,
    dense_narrow: bool,
    selected: Vec<String>,
    picks: usize,
    session: Option<(CellAddress, u64)>,
    draft: TextEdit,
    revision: u64,
    error: String,
    saved: usize,
    cancelled: usize,
    hidden: bool,
}
fn fixture() -> State {
    let all: Rc<[Row]> = (0..10_000)
        .map(|i| {
            Row::new(
                format!("r{i:05}"),
                vec![format!("Item {i:05}"), i.to_string()],
            )
        })
        .collect::<Vec<_>>()
        .into();
    State {
        shown: all.clone(),
        all,
        query: TextEdit::new(""),
        active_query: String::new(),
        filter_error: String::new(),
        high_only: false,
        reordered: false,
        dense_narrow: false,
        selected: vec![],
        picks: 0,
        session: None,
        draft: TextEdit::new(""),
        revision: 0,
        error: String::new(),
        saved: 0,
        cancelled: 0,
        hidden: false,
    }
}
fn filter(s: &mut State) {
    if s.query.text().chars().count() > 64 {
        s.filter_error = "Query too long".into();
        return;
    }
    s.filter_error.clear();
    s.active_query = s.query.text().to_owned();
    s.shown = s
        .all
        .iter()
        .filter(|r| r.cells[0].contains(&s.active_query) && (!s.high_only || r.cells[1] == "9999"))
        .cloned()
        .collect::<Vec<_>>()
        .into();
}
fn action(
    s: &mut State,
    address: CellAddress,
    revision: u64,
    action: CellEditAction,
    tx: &mut Tx<'_>,
) {
    if s.session.as_ref() != Some(&(address.clone(), revision)) {
        return;
    }
    match action {
        CellEditAction::Cancel => {
            s.session = None;
            s.error.clear();
            s.cancelled += 1;
        }
        CellEditAction::Commit if revision == s.revision => {
            if s.draft.text().trim().is_empty() {
                s.error = "Required".into();
                return;
            }
            let mut rows = s.all.to_vec();
            if let Some(row) = rows.iter_mut().find(|r| r.id == address.row_id) {
                if address.column_id != "name" {
                    return;
                }
                row.cells[0] = s.draft.text().to_owned();
                s.all = rows.into();
                s.saved += 1;
                s.session = None;
                s.error.clear();
                s.revision += 1;
                s.shown = s
                    .all
                    .iter()
                    .filter(|r| {
                        r.cells[0].contains(&s.active_query)
                            && (!s.high_only || r.cells[1] == "9999")
                    })
                    .cloned()
                    .collect::<Vec<_>>()
                    .into();
            }
        }
        CellEditAction::Commit => {}
    }
    if s.session.is_none() && !s.hidden && s.shown.iter().any(|r| r.id == address.row_id) {
        tx.focus_when_shown(&address.edit_control_key("ft"));
    }
}
fn view(s: &State, cx: &Ctx) -> Node {
    let cols = [
        Column::new("name", "Name").width(if s.dense_narrow { 64. } else { 200. }),
        Column::new("value", "Value").width(100.).mandatory(true),
    ];
    let mut presentation = TablePresentation::default();
    if s.dense_narrow {
        presentation.density = Density::Dense;
    }
    if s.hidden {
        let specs = cols.iter().map(Column::spec).collect::<Vec<_>>();
        presentation = presentation
            .edited(PresentationEdit::Visibility("name".into(), false), &specs)
            .unwrap();
    }
    let t = Theme::new(cx.system_dark, Accent::Blue);
    let mut table = DataTable::from_shared_rows("ft", &cols, s.shown.clone())
        .virtual_rows::<State>(240.)
        .presentation(&presentation)
        .filter(
            TableFilter::new("ft-filter", "Filter records", &s.query)
                .counts(s.shown.len(), s.all.len())
                .error(&s.filter_error)
                .on_edit(|s: &mut State| &mut s.query)
                .on_apply(|s: &mut State, _| filter(s))
                .on_clear(|s: &mut State, _| {
                    s.query.clear();
                    s.high_only = false;
                    filter(s);
                }),
        )
        .filter_controls(
            CheckBox::new("ft-extra-filter", s.high_only, "Only Value 9999")
                .on_toggle(|s: &mut State, _| {
                    s.high_only = !s.high_only;
                    filter(s);
                })
                .build(&t),
        )
        .selected(&s.selected)
        .on_select(|s: &mut State, id, _| {
            s.picks += 1;
            s.selected = vec![id];
        })
        .editable_columns(&["name"])
        .on_edit_cell(|s: &mut State, address, _| {
            let row = s.shown.iter().find(|r| r.id == address.row_id).unwrap();
            s.draft.set_text(&row.cells[0]);
            s.error.clear();
            s.revision += 1;
            s.session = Some((address, s.revision));
            true
        });
    if s.reordered && !s.hidden {
        table = table.column_layout(
            &ColumnLayout {
                order: vec!["value".into(), "name".into()],
                pinned_left: Some("value".into()),
            },
            Some(540.),
        );
    }
    if let Some((address, revision)) = &s.session {
        table = table.cell_editor(
            TableCellEdit::new(address.clone(), *revision, s.revision, &s.draft)
                .error(&s.error)
                .on_draft(|s: &mut State| &mut s.draft)
                .on_action(action),
        );
    }
    table.build(&t)
}
fn settle(h: &mut Harness<State>) {
    for _ in 0..40 {
        h.frame(1. / 60.);
    }
}
fn replace(h: &mut Harness<State>, key: &str, value: &str) {
    h.press(key);
    h.key(Key::Ctrl('a'));
    if value.is_empty() {
        h.key(Key::Char('\u{8}'));
    } else {
        for c in value.chars() {
            h.key(Key::Char(c));
        }
    }
    settle(h);
}
#[test]
fn table_filter_draft_apply_clear_is_host_prepared() {
    let mut h = Harness::new(fixture(), view, (540., 680.), false);
    settle(&mut h);
    assert_eq!(h.a11y("ft-table").unwrap()["rowCount"], 10001);
    assert!(h.find("ft-extra-filter").is_some());
    assert_eq!(h.find("ft-filter-label").unwrap().text, "Filter records");
    replace(&mut h, "ft-filter-field-input", "Item 09999");
    assert_eq!(h.state().query.text(), "Item 09999");
    assert_eq!(h.state().shown.len(), 10000);
    h.press("ft-filter-apply");
    settle(&mut h);
    assert_eq!(h.a11y("ft-table").unwrap()["rowCount"], 2);
    assert!(h.find("ft-row-r09999").is_some());
    assert!(h.find("ft-row-r00000").is_none());
    h.press("ft-filter-clear");
    settle(&mut h);
    assert_eq!(h.state().shown.len(), 10000);
    assert!(h.state().query.text().is_empty());
    h.press("ft-extra-filter");
    settle(&mut h);
    assert_eq!(h.state().shown.len(), 1);
    assert_eq!(h.state().shown[0].id, "r09999");
    h.press("ft-filter-clear");
    settle(&mut h);
    assert_eq!(h.state().shown.len(), 10000);
    h.press("ft-filter-field-input");
    h.key(Key::Ctrl('a'));
    h.paste(&"x".repeat(65));
    settle(&mut h);
    h.press("ft-filter-apply");
    settle(&mut h);
    assert_eq!(h.state().shown.len(), 10000);
    assert_eq!(h.a11y("ft-filter-error").unwrap()["role"], "alert");
    replace(&mut h, "ft-filter-field-input", "No record");
    h.key(Key::Enter);
    settle(&mut h);
    assert_eq!(h.state().shown.len(), 0);
    assert_eq!(h.find("ft-state").unwrap().text, "Sem dados");
    h.press("ft-filter-clear");
    settle(&mut h);
    assert_eq!(h.a11y("ft-table").unwrap()["rowCount"], 10001);
}
#[test]
fn table_edit_inline_commit_cancel_and_stale_scope() {
    let mut h = Harness::new(fixture(), view, (540., 680.), false);
    settle(&mut h);
    assert!(h.find("ft-edit-6:r00000-value").is_none());
    assert!(h.find("ft-edit-6:r00000-name").unwrap().rect.h >= 24.);
    h.press("ft-edit-6:r00000-name");
    settle(&mut h);
    assert_eq!(h.state().picks, 0);
    assert_eq!(
        h.state().session.as_ref().unwrap().0,
        CellAddress::new("r00000", "name")
    );
    assert!(h.find("ft-editor-input").unwrap().focused);
    assert_eq!(h.a11y("ft-editor-input").unwrap()["role"], "text-input");
    assert!(h.find("ft-editor-input").unwrap().rect.h >= 24.);
    assert!(h.find("ft-editor-input").unwrap().rect.y >= h.find("ft-row-r00000").unwrap().rect.y);
    replace(&mut h, "ft-editor-input", "New name");
    assert_eq!(h.state().all[0].cells[0], "Item 00000");
    h.key(Key::Escape);
    settle(&mut h);
    assert!(h.state().session.is_none());
    assert_eq!(h.state().cancelled, 1);
    assert!(h.find("ft-edit-6:r00000-name").unwrap().focused);
    assert_eq!(h.state().all[0].cells[0], "Item 00000");
    h.press("ft-edit-6:r00000-name");
    settle(&mut h);
    h.update(|s, _| s.draft.clear());
    settle(&mut h);
    h.press("ft-edit-save");
    settle(&mut h);
    assert_eq!(h.state().saved, 0);
    assert_eq!(h.state().error, "Required");
    replace(&mut h, "ft-editor-input", "Updated");
    h.key(Key::Enter);
    settle(&mut h);
    assert_eq!(h.state().saved, 1);
    assert_eq!(h.state().all[0].cells[0], "Updated");
    assert!(h.find("ft-edit-6:r00000-name").unwrap().focused);
    assert!(h.state().session.is_none());
    h.press("ft-edit-6:r00000-name");
    settle(&mut h);
    h.update(|s, _| s.revision += 1);
    settle(&mut h);
    assert!(h.find("ft-editor-input").is_none());
    assert!(!h.inspect("ft-edit-save").unwrap().focusable);
    h.press("ft-edit-cancel");
    settle(&mut h);
    assert!(h.state().session.is_none());
    assert_eq!(h.state().saved, 1);
    assert_eq!(h.state().all[0].cells[0], "Updated");
}
#[test]
fn table_edit_virtual_offscreen_reveal_keeps_draft_and_hidden_fails_closed() {
    let mut h = Harness::new(fixture(), view, (540., 680.), false);
    settle(&mut h);
    h.press("ft-edit-6:r00000-name");
    settle(&mut h);
    replace(&mut h, "ft-editor-input", "Draft");
    h.key(Key::Left);
    h.key(Key::Right);
    settle(&mut h);
    assert!(h.find("ft-editor-input").unwrap().focused);
    assert_eq!(h.state().draft.text(), "Draft");
    h.update(|s, _| s.reordered = true);
    settle(&mut h);
    assert!(h.find("ft-editor-input").is_some());
    assert_eq!(h.a11y("ft-cell-r00000-name").unwrap()["columnIndex"], 2);
    let body = h.find("ft-body").unwrap().rect;
    h.wheel_at(body.x + 60., body.y + 100., 0., -44. * 1000.);
    settle(&mut h);
    assert!(h.find("ft-editor-input").is_none());
    assert_eq!(h.state().draft.text(), "Draft");
    assert!(h.state().session.is_some());
    assert_eq!(h.state().saved, 0);
    h.press("ft-edit-reveal");
    settle(&mut h);
    assert!(h.find("ft-editor-input").unwrap().focused);
    assert_eq!(h.state().draft.text(), "Draft");
    h.update(|s, _| s.hidden = true);
    settle(&mut h);
    assert!(h.find("ft-editor-input").is_none());
    assert!(!h.inspect("ft-edit-save").unwrap().focusable);
    h.press("ft-edit-cancel");
    settle(&mut h);
    assert_eq!(h.state().saved, 0);
    assert!(h.state().session.is_none());
}

#[test]
fn table_edit_filtered_target_cancels_without_commit() {
    let mut h = Harness::new(fixture(), view, (540., 680.), true);
    settle(&mut h);
    h.press("ft-edit-6:r00000-name");
    settle(&mut h);
    replace(&mut h, "ft-editor-input", "Retained draft");
    replace(&mut h, "ft-filter-field-input", "Item 09999");
    h.press("ft-filter-apply");
    settle(&mut h);
    assert_eq!(h.state().shown.len(), 1);
    assert!(h.find("ft-editor-input").is_none());
    assert_eq!(h.state().draft.text(), "Retained draft");
    assert!(!h.inspect("ft-edit-save").unwrap().focusable);
    assert!(h.find("ft-edit-reveal").is_none());
    assert_eq!(h.a11y("ft-edit-error").unwrap()["role"], "alert");
    h.press("ft-edit-cancel");
    settle(&mut h);
    assert!(h.state().session.is_none());
    assert_eq!(h.state().saved, 0);
    assert_eq!(h.state().all[0].cells[0], "Item 00000");
}

#[test]
fn cell_address_edit_control_keys_do_not_collide() {
    assert_ne!(
        CellAddress::new("a-b", "c").edit_control_key("ft"),
        CellAddress::new("a", "b-c").edit_control_key("ft")
    );
}

#[test]
fn table_edit_dense_narrow_row_keeps_real_targets_and_bounds() {
    let mut state = fixture();
    state.dense_narrow = true;
    let mut h = Harness::new(state, view, (300., 680.), false);
    settle(&mut h);
    let edit = h.find("ft-edit-6:r00000-name").unwrap().rect;
    assert!(edit.w >= 24. && edit.h >= 24.);
    let content = h.find("ft-edit-6:r00000-name-value").unwrap().rect;
    let hint = h.find("ft-edit-6:r00000-name-hint").unwrap().rect;
    assert!(content.w > 0. && hint.w > 0. && hint.y >= content.y + content.h);
    h.press("ft-edit-6:r00000-name");
    settle(&mut h);
    let row = h.find("ft-row-r00000").unwrap().rect;
    let input = h.find("ft-editor-input").unwrap().rect;
    let next = h.find("ft-row-r00001").unwrap().rect;
    assert!(input.h >= 24. && input.w >= 24.);
    assert!(input.y >= row.y && input.y + input.h <= row.y + row.h + 0.2);
    assert!(next.y + 0.2 >= row.y + row.h);
    assert!(h.find("ft-editor-input").unwrap().focused);
}
