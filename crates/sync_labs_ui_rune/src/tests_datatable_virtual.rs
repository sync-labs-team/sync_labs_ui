use super::*;
use crate::testing::{Harness, Key};
use std::rc::Rc;

#[derive(Clone)]
struct VirtualState {
    rows: Rc<[Row]>,
    selected: Vec<String>,
    picks: Vec<String>,
    sort: Option<Sort>,
    presentation: TablePresentation,
    layout: ColumnLayout,
    viewport: f32,
    body_height: f32,
    state: TableState,
}

fn columns() -> Vec<Column> {
    vec![
        Column::new("name", "Name").mandatory(true).width(120.),
        Column::new("qty", "Quantity")
            .width(160.)
            .align(CellAlign::End),
        Column::new("status", "Status").width(180.),
    ]
}

fn rows(n: usize) -> Rc<[Row]> {
    (0..n)
        .map(|i| {
            Row::new(
                format!("r{i:05}"),
                vec![format!("Item {i:05}"), i.to_string(), "Ready".into()],
            )
        })
        .collect::<Vec<_>>()
        .into()
}

fn fixture(n: usize) -> VirtualState {
    VirtualState {
        rows: rows(n),
        selected: vec![],
        picks: vec![],
        sort: None,
        presentation: TablePresentation::default(),
        layout: ColumnLayout {
            order: vec!["name".into(), "qty".into(), "status".into()],
            pinned_left: Some("name".into()),
        },
        viewport: 320.,
        body_height: 320.,
        state: TableState::Ready,
    }
}

fn view(s: &VirtualState, cx: &Ctx) -> Node {
    DataTable::from_shared_rows("virtual", &columns(), s.rows.clone())
        .virtual_rows::<VirtualState>(s.body_height)
        .label("Records")
        .selected(&s.selected)
        .sort(s.sort.clone())
        .presentation(&s.presentation)
        .column_layout(&s.layout, Some(s.viewport))
        .state(s.state.clone())
        .on_select(|s: &mut VirtualState, id, _| {
            s.selected = vec![id.clone()];
            s.picks.push(id);
        })
        .on_sort(|s: &mut VirtualState, column, direction, _| {
            s.sort = Some(Sort { column, direction });
            let mut ordered = s.rows.to_vec();
            ordered.reverse();
            s.rows = ordered.into();
        })
        .build(&Theme::new(cx.system_dark, Accent::Blue))
}

fn settle(h: &mut Harness<VirtualState>) {
    for _ in 0..40 {
        h.frame(1. / 60.);
    }
}
fn mounted(h: &Harness<VirtualState>) -> usize {
    h.all()
        .iter()
        .filter(|e| e.key.starts_with("virtual-row-"))
        .count()
}

#[test]
fn virtual_table_mounts_window_and_navigates_full_logical_rows() {
    let mut h = Harness::new(fixture(10_000), view, (320., 500.), false);
    settle(&mut h);
    assert!(
        mounted(&h) > 0 && mounted(&h) < 100,
        "mounted {}",
        mounted(&h)
    );
    eprintln!("10000 rows initial mounted={}", mounted(&h));
    assert!(h.find("virtual-row-r00000").is_some());
    assert!(h.find("virtual-row-r09999").is_none());
    assert_eq!(h.a11y("virtual-table").unwrap()["rowCount"], 10_001);
    assert_eq!(h.a11y("virtual-row-r00000").unwrap()["rowIndex"], 2);
    let body = h.find("virtual-body").unwrap().rect;
    assert!((body.h - 320.).abs() < 1.);
    h.press("virtual-row-r00000");
    assert_eq!(h.state().picks, ["r00000"]);
    h.key(Key::Down);
    settle(&mut h);
    assert!(h.find("virtual-row-r00001").is_some_and(|e| e.focused));
    h.key(Key::Up);
    settle(&mut h);
    assert!(h.find("virtual-row-r00000").is_some_and(|e| e.focused));
    assert_eq!(h.state().picks, ["r00000"]);
    h.key(Key::End);
    settle(&mut h);
    assert!(h.find("virtual-row-r09999").is_some_and(|e| e.focused));
    eprintln!("End mounted={} last visible/focused", mounted(&h));
    assert_eq!(h.a11y("virtual-row-r09999").unwrap()["rowIndex"], 10_001);
    assert_eq!(
        h.state().picks,
        ["r00000"],
        "focus navigation must not select"
    );
    h.key(Key::Enter);
    settle(&mut h);
    assert_eq!(h.state().picks, ["r00000", "r09999"]);
    assert_eq!(h.state().selected, ["r09999"]);
    assert!(h.inspect("virtual-row-r09999").unwrap().item_selected);
    h.key(Key::Home);
    settle(&mut h);
    assert!(h.find("virtual-row-r00000").is_some_and(|e| e.focused));
    assert_eq!(h.state().picks.len(), 2);
    assert!(mounted(&h) < 100);
    // Home/End from a sortable header also preserves the full logical list.
    h.update(|_, tx| tx.focus("virtual-head-name"));
    settle(&mut h);
    h.key(Key::End);
    settle(&mut h);
    assert!(h.find("virtual-row-r09999").is_some_and(|e| e.focused));
    assert_eq!(h.state().picks.len(), 2);
    h.key(Key::Home);
    settle(&mut h);
    assert!(h.find("virtual-row-r00000").is_some_and(|e| e.focused));
    h.wheel_at(200., body.y + 100., 0., -44. * 1000.);
    settle(&mut h);
    let mounted_rows = h
        .all()
        .iter()
        .filter(|e| e.key.starts_with("virtual-row-"))
        .map(|e| e.key.clone())
        .collect::<Vec<_>>();
    assert!(
        mounted_rows
            .iter()
            .any(|k| k.as_str() > "virtual-row-r00500"),
        "{mounted_rows:?}"
    );
    assert!(mounted_rows.len() < 100);
    eprintln!(
        "distant scroll mounted={} first={:?} last={:?}",
        mounted_rows.len(),
        mounted_rows.first(),
        mounted_rows.last()
    );
    assert_eq!(h.state().selected, ["r09999"]);
}

#[test]
fn virtual_table_preserves_pin_sort_and_host_presentation() {
    let mut h = Harness::new(fixture(10_000), view, (320., 500.), false);
    settle(&mut h);
    let pin = h.find("virtual-head-name").unwrap().rect;
    let other = h.find("virtual-head-qty").unwrap().rect;
    h.wheel_at(200., pin.y + 20., -140., 0.);
    settle(&mut h);
    assert!((h.find("virtual-head-name").unwrap().rect.x - pin.x).abs() < 1.);
    assert!(h.find("virtual-head-qty").unwrap().rect.x < other.x - 20.);
    assert!((h.find("virtual-cell-r00000-name").unwrap().rect.x - pin.x).abs() < 1.);
    let body = h.find("virtual-body").unwrap().rect;
    h.wheel_at(200., body.y + 100., 0., -44. * 30.);
    settle(&mut h);
    let active = h
        .all()
        .into_iter()
        .find(|e| {
            e.key.starts_with("virtual-row-")
                && e.rect.y >= body.y
                && e.rect.y + e.rect.h <= body.y + body.h
        })
        .unwrap();
    let id = active.key.strip_prefix("virtual-row-").unwrap();
    assert!((h.find(&format!("virtual-cell-{id}-name")).unwrap().rect.x - pin.x).abs() < 1.);
    h.press_at(pin.x + 30., pin.y + 20.);
    settle(&mut h);
    assert_eq!(h.state().sort.as_ref().unwrap().column, "name");
    assert_eq!(h.state().rows[0].id, "r09999");
    // Reorder + resize are app-owned; the row's values remain tied to schema IDs.
    h.update(|s, _| {
        let specs = columns().iter().map(Column::spec).collect::<Vec<_>>();
        s.presentation = s
            .presentation
            .clone()
            .edited(PresentationEdit::Width("qty".into(), 180.), &specs)
            .unwrap();
        s.layout = ColumnLayout {
            order: vec!["qty".into(), "name".into(), "status".into()],
            pinned_left: Some("qty".into()),
        };
    });
    settle(&mut h);
    let q = h.find("virtual-head-qty").unwrap().rect;
    assert!((q.w - 180.).abs() < 1.);
    assert_eq!(h.a11y("virtual-head-qty").unwrap()["columnIndex"], 1);
    let active = h
        .all()
        .into_iter()
        .find(|e| {
            e.key.starts_with("virtual-row-")
                && e.rect.y >= body.y
                && e.rect.y + e.rect.h <= body.y + body.h
        })
        .unwrap();
    let id = active.key.strip_prefix("virtual-row-").unwrap();
    let index = h.state().rows.iter().position(|r| r.id == id).unwrap();
    assert_eq!(h.a11y(&active.key).unwrap()["rowIndex"], index + 2);
    let qty = h.find(&format!("virtual-cell-{id}-qty")).unwrap();
    assert_eq!(qty.text, h.state().rows[index].cells[1]);
    assert!((qty.rect.x - q.x).abs() < 1.);
    let wanted = id.to_owned();
    h.press_at(q.x + 20., active.rect.y + active.rect.h / 2.);
    settle(&mut h);
    assert_eq!(h.state().picks.last(), Some(&wanted));
    assert!(
        h.inspect(&format!("virtual-row-{wanted}"))
            .unwrap()
            .item_selected
    );
}

#[test]
fn virtual_table_handles_small_duplicate_empty_and_invalid_height() {
    let mut s = fixture(2);
    s.rows = vec![
        Row::new("".to_owned(), vec![]),
        s.rows[0].clone(),
        s.rows[0].clone(),
        s.rows[1].clone(),
    ]
    .into();
    s.body_height = f32::NAN;
    let mut h = Harness::new(s, view, (320., 500.), true);
    settle(&mut h);
    assert_eq!(mounted(&h), 2);
    assert_eq!(h.a11y("virtual-table").unwrap()["rowCount"], 3);
    assert!((h.find("virtual-body").unwrap().rect.h - 320.).abs() < 1.);
    h.update(|s, _| s.body_height = -50.);
    settle(&mut h);
    assert!((h.find("virtual-body").unwrap().rect.h - 44.).abs() < 1.);
    h.update(|s, _| s.rows = rows(0));
    settle(&mut h);
    assert_eq!(mounted(&h), 0);
    assert_eq!(h.find("virtual-state").unwrap().text, "Sem dados");
    assert_eq!(h.a11y("virtual-table").unwrap()["rowCount"], 1);
    h.update(|s, _| {
        s.rows = rows(10_000);
        s.state = TableState::Loading;
    });
    settle(&mut h);
    assert_eq!(mounted(&h), 0);
    assert_eq!(h.find("virtual-state").unwrap().text, "Carregando");
    h.update(|s, _| s.state = TableState::Error("Unavailable".into()));
    settle(&mut h);
    assert_eq!(mounted(&h), 0);
    assert_eq!(h.a11y("virtual-state").unwrap()["role"], "alert");
}

#[test]
fn virtual_table_updates_same_keys_visible_and_offscreen() {
    let mut h = Harness::new(fixture(10_000), view, (320., 500.), false);
    settle(&mut h);
    assert_eq!(
        h.find("virtual-cell-r00000-name").unwrap().text,
        "Item 00000"
    );
    assert!(h.find("virtual-cell-r09999-name").is_none());
    h.press("virtual-row-r00000");
    h.update(|s, _| {
        let mut revised = s.rows.to_vec();
        revised[0].cells[0] = "Visible updated".into();
        revised[9_999].cells[0] = "Offscreen updated".into();
        s.rows = revised.into();
    });
    settle(&mut h);
    assert_eq!(
        h.find("virtual-cell-r00000-name").unwrap().text,
        "Visible updated"
    );
    assert_eq!(
        h.a11y("virtual-row-r00000").unwrap()["name"],
        "Visible updated"
    );
    assert!(h.inspect("virtual-row-r00000").unwrap().item_selected);
    h.key(Key::End);
    settle(&mut h);
    assert_eq!(
        h.find("virtual-cell-r09999-name").unwrap().text,
        "Offscreen updated"
    );
    assert_eq!(
        h.a11y("virtual-row-r09999").unwrap()["name"],
        "Offscreen updated"
    );
    assert!(h.find("virtual-row-r09999").unwrap().focused);
    assert_eq!(h.state().selected, ["r00000"]);
    assert_eq!(h.state().picks, ["r00000"]);
    h.key(Key::Enter);
    settle(&mut h);
    assert_eq!(h.state().selected, ["r09999"]);
    h.key(Key::Home);
    settle(&mut h);
    assert_eq!(
        h.find("virtual-cell-r00000-name").unwrap().text,
        "Visible updated"
    );
    assert_eq!(h.state().selected, ["r09999"]);
}

const MATRIX_SIDE: usize = 1000;
const MATRIX_WIDTH: f32 = 80.;
const MATRIX_HEIGHT: f32 = 44.;

struct MatrixState {
    columns: Vec<Column>,
    rows: Rc<[Row]>,
    selected: Vec<String>,
    picks: Vec<String>,
    sort: Option<Sort>,
    sort_requests: Vec<(String, SortDirection)>,
    presentation: TablePresentation,
    layout: Option<ColumnLayout>,
}

fn matrix_state(row_count: usize, column_count: usize) -> MatrixState {
    MatrixState {
        columns: (0..column_count)
            .map(|i| Column::new(format!("c{i:04}"), format!("Col {i}")).width(MATRIX_WIDTH))
            .collect(),
        rows: (0..row_count)
            .map(|i| {
                Row::new(
                    format!("r{i:04}"),
                    (0..column_count).map(|j| format!("{i}:{j}")).collect(),
                )
            })
            .collect::<Vec<_>>()
            .into(),
        selected: vec![],
        picks: vec![],
        sort: None,
        sort_requests: vec![],
        presentation: TablePresentation::default(),
        layout: None,
    }
}

fn matrix_view(s: &MatrixState, cx: &mut rune::Cx<MatrixState>) -> rune::El {
    let t = Theme::new(crate::bridge::ctx(cx).system_dark, Accent::Blue);
    let mut table = DataTable::from_shared_rows("matrix", &s.columns, s.rows.clone())
        .virtual_cells::<MatrixState>(176.)
        .label("Matrix")
        .selected(&s.selected)
        .sort(s.sort.clone())
        .presentation(&s.presentation)
        .on_select(|s: &mut MatrixState, id, _| {
            s.selected = vec![id.clone()];
            s.picks.push(id);
        })
        .on_sort(|s: &mut MatrixState, column, direction, _| {
            s.sort_requests.push((column.clone(), direction));
            s.sort = Some(Sort { column, direction });
        });
    if let Some(layout) = &s.layout {
        table = table.column_layout(layout, Some(320.));
    }
    crate::bridge::el(table.build(&t))
}

fn matrix_geometry(rt: &rune::Runtime<MatrixState>, phase: &str) -> (usize, usize) {
    let all = rt.elements();
    let rect = |key: &str| {
        all.iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap()
            .rect
    };
    let viewport = rect("matrix-viewport");
    let header = rect("matrix-header");
    let mut heads = std::collections::BTreeMap::<String, [f32; 4]>::new();
    let mut rows = std::collections::BTreeMap::<String, Vec<(String, [f32; 4])>>::new();
    for e in all.iter().filter(|e| !e.exiting) {
        let Some(key) = e.key.as_deref() else {
            continue;
        };
        if let Some(col) = key.strip_prefix("matrix-head-") {
            heads.insert(col.into(), e.rect);
        }
        if let Some((row, col)) = key
            .strip_prefix("matrix-cell-")
            .and_then(|k| k.split_once('-'))
        {
            rows.entry(row.into())
                .or_default()
                .push((col.into(), e.rect));
        }
    }
    assert!(
        !heads.is_empty() && heads.len() < 40,
        "{phase}: mounted {} of 1000 header columns",
        heads.len()
    );
    assert!(
        !rows.is_empty() && rows.len() < 40,
        "{phase}: mounted {} of 1000 rows",
        rows.len()
    );
    assert!(
        (header[1] - viewport[1]).abs() < 0.5,
        "{phase}: header not sticky"
    );
    let mut max_columns = heads.len();
    let mut y_coverage = Vec::new();
    for (row, cells) in &rows {
        max_columns = max_columns.max(cells.len());
        assert!(
            cells.len() < 40,
            "{phase}: {row} mounted {} columns",
            cells.len()
        );
        let mut intervals = Vec::new();
        for (col, cell) in cells {
            let a = cell[0].max(viewport[0]);
            let b = (cell[0] + cell[2]).min(viewport[0] + viewport[2]);
            if b > a {
                intervals.push((a, b));
                let h = heads
                    .get(col)
                    .unwrap_or_else(|| panic!("{phase}: missing header {col}"));
                assert!(
                    (h[0] - cell[0]).abs() < 0.5 && (h[2] - cell[2]).abs() < 0.5,
                    "{phase}: {row}/{col} header {h:?} vs cell {cell:?}"
                );
            }
        }
        intervals.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut cursor = viewport[0];
        for (a, b) in intervals {
            assert!(a - cursor <= 0.5, "{phase}: blank X in {row} at {cursor}");
            cursor = cursor.max(b);
        }
        assert!(
            viewport[0] + viewport[2] - cursor <= 0.5,
            "{phase}: blank X tail in {row}"
        );
        let rr = rect(&format!("matrix-row-{row}"));
        let a = rr[1].max(header[1] + header[3]);
        let b = (rr[1] + rr[3]).min(viewport[1] + viewport[3]);
        if b > a {
            y_coverage.push((a, b));
        }
    }
    y_coverage.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut cursor = header[1] + header[3];
    for (a, b) in y_coverage {
        assert!(a - cursor <= 0.5, "{phase}: blank Y at {cursor}");
        cursor = cursor.max(b);
    }
    assert!(
        viewport[1] + viewport[3] - cursor <= 0.5,
        "{phase}: blank Y tail"
    );
    (rows.len(), max_columns)
}

#[test]
fn data_table_bidirectional_window_covers_large_matrix_every_frame() {
    let mut rt = rune::Runtime::new(
        matrix_state(MATRIX_SIDE, MATRIX_SIDE),
        matrix_view,
        (320., 280.),
        rune::Env::new(false, 1.),
    );
    rt.frame(0.);
    let initial = matrix_geometry(&rt, "initial");
    let mut max = initial;
    for (label, dx, dy) in [
        ("X", -MATRIX_WIDTH * 800., 0.),
        ("Y", 0., -MATRIX_HEIGHT * 600.),
    ] {
        rt.wheel_xy(100., 100., dx, dy);
        for frame in 0..80 {
            rt.frame(if frame == 0 { 0. } else { 1. / 60. });
            let n = matrix_geometry(&rt, &format!("{label} frame {frame}"));
            max = (max.0.max(n.0), max.1.max(n.1));
        }
    }
    assert!(rt.find("matrix-head-c0800").is_some());
    assert!(rt.find("matrix-cell-r0600-c0800").is_some());
    assert!(rt.find("matrix-cell-r0000-c0000").is_none());
    rt.update(|_, tx| {
        tx.scroll_to_instant("matrix-viewport", MATRIX_WIDTH * 250., MATRIX_HEIGHT * 400.)
    });
    rt.frame(0.);
    matrix_geometry(&rt, "joint jump first frame");
    assert!(rt.find("matrix-cell-r0400-c0250").is_some());
    rt.set_viewport((520., 320.), 1.);
    rt.frame(0.);
    matrix_geometry(&rt, "resize first frame");
    rt.update(|_, tx| tx.scroll_to_instant("matrix-viewport", 0., 0.));
    rt.frame(0.);
    matrix_geometry(&rt, "home first frame");
    assert!(rt.find("matrix-cell-r0000-c0000").is_some());
    eprintln!("DataTable 1M cells: initial {initial:?}, maximum {max:?} row/column windows");
}

fn matrix_ax<'a>(node: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    if node["key"] == key {
        return Some(node);
    }
    node["children"]
        .as_array()?
        .iter()
        .find_map(|n| matrix_ax(n, key))
}

fn matrix_rect(rt: &rune::Runtime<MatrixState>, key: &str) -> [f32; 4] {
    rt.elements()
        .iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("missing {key}"))
        .rect
}

fn matrix_press(rt: &mut rune::Runtime<MatrixState>, key: &str) {
    let [x, y, w, h] = matrix_rect(rt, key);
    let point = (x + w / 2., y + h / 2.);
    rt.pointer_move(point.0, point.1);
    rt.pointer_down(point.0, point.1);
    rt.pointer_up(point.0, point.1);
    rt.frame(0.);
}

fn matrix_key(rt: &mut rune::Runtime<MatrixState>, key: rune::Key) {
    rt.key(rune::KeyEvent::from(key));
    rt.frame(0.);
}

fn matrix_focused(rt: &rune::Runtime<MatrixState>, key: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.key.as_deref() == Some(key) && e.focused)
}

#[test]
fn data_table_bidirectional_sort_selection_and_axis_specific_keyboard_reveal() {
    let mut rt = rune::Runtime::new(
        matrix_state(1000, 1000),
        matrix_view,
        (320., 280.),
        rune::Env::new(false, 1.),
    );
    rt.frame(0.);
    rt.update(|_, tx| {
        tx.scroll_to_instant("matrix-viewport", MATRIX_WIDTH * 250., MATRIX_HEIGHT * 400.)
    });
    rt.frame(0.);
    let ax = rt.accessibility_json();
    let table = matrix_ax(&ax, "matrix-table").unwrap();
    assert_eq!(table["role"], "table");
    assert_eq!(table["rowCount"], 1001);
    assert_eq!(table["columnCount"], 1000);
    assert_eq!(
        matrix_ax(table, "matrix-head-c0250").unwrap()["columnIndex"],
        251
    );
    let row = matrix_ax(table, "matrix-row-r0400").unwrap();
    assert_eq!(row["rowIndex"], 402);
    let cell = matrix_ax(row, "matrix-cell-r0400-c0250").unwrap();
    assert_eq!(cell["columnIndex"], 251);
    assert_eq!(cell["name"], "400:250");
    assert!(matrix_ax(table, "matrix-cell-r0000-c0000").is_none());

    let y = matrix_rect(&rt, "matrix-row-r0401")[1];
    matrix_press(&mut rt, "matrix-head-c0250");
    assert_eq!(
        rt.state.sort_requests,
        [("c0250".into(), SortDirection::Ascending)]
    );
    assert!(matrix_focused(&rt, "matrix-head-c0250"));
    matrix_key(&mut rt, rune::Key::Right);
    assert!(matrix_focused(&rt, "matrix-head-c0251"));
    assert!(
        (matrix_rect(&rt, "matrix-row-r0401")[1] - y).abs() < 0.5,
        "header X reveal must preserve Y"
    );
    assert_eq!(rt.state.sort_requests.len(), 1);
    matrix_geometry(&rt, "header right");
    matrix_key(&mut rt, rune::Key::Enter);
    assert_eq!(
        rt.state.sort_requests.last(),
        Some(&("c0251".into(), SortDirection::Ascending))
    );
    let x = matrix_rect(&rt, "matrix-head-c0251")[0];
    matrix_press(&mut rt, "matrix-cell-r0401-c0251");
    assert_eq!(rt.state.picks, ["r0401"]);
    assert!(matrix_focused(&rt, "matrix-row-r0401"));
    matrix_key(&mut rt, rune::Key::Down);
    assert!(matrix_focused(&rt, "matrix-row-r0402"));
    assert!(
        (matrix_rect(&rt, "matrix-head-c0251")[0] - x).abs() < 0.5,
        "row Y reveal must preserve X"
    );
    assert_eq!(rt.state.picks, ["r0401"]);
    matrix_geometry(&rt, "row down");
    matrix_key(&mut rt, rune::Key::End);
    assert!(matrix_focused(&rt, "matrix-row-r0999"));
    assert!((matrix_rect(&rt, "matrix-head-c0251")[0] - x).abs() < 0.5);
    matrix_key(&mut rt, rune::Key::Enter);
    assert_eq!(rt.state.selected, ["r0999"]);
    assert_eq!(rt.state.picks, ["r0401", "r0999"]);
    matrix_key(&mut rt, rune::Key::Home);
    assert!(matrix_focused(&rt, "matrix-row-r0000"));
    assert!((matrix_rect(&rt, "matrix-head-c0251")[0] - x).abs() < 0.5);
    rt.set_viewport((520., 320.), 1.);
    rt.frame(0.);
    assert!(matrix_focused(&rt, "matrix-row-r0000"));
    assert_eq!(rt.state.selected, ["r0999"]);
    matrix_geometry(&rt, "keyboard resize");
}

#[test]
fn data_table_bidirectional_known_widths_follow_host_order_visibility_and_resize() {
    let mut state = matrix_state(120, 1000);
    for (i, column) in state.columns.iter_mut().enumerate() {
        column.width = [48., 80., 160., 320.][i % 4];
    }
    let specs = state.columns.iter().map(Column::spec).collect::<Vec<_>>();
    state.presentation = TablePresentation::default().validated(&specs).unwrap();
    state.layout = Some(ColumnLayout {
        order: state.columns.iter().map(|c| c.id.clone()).collect(),
        pinned_left: None,
    });
    let left = state.columns.iter().take(250).map(|c| c.width).sum::<f32>();
    let mut rt = rune::Runtime::new(state, matrix_view, (320., 280.), rune::Env::new(false, 1.));
    rt.frame(0.);
    matrix_geometry(&rt, "varying widths initial");
    rt.update(|_, tx| tx.scroll_to_instant("matrix-viewport", left, MATRIX_HEIGHT * 60.));
    rt.frame(0.);
    matrix_geometry(&rt, "varying widths jump");
    assert!((matrix_rect(&rt, "matrix-head-c0250")[2] - 160.).abs() < 0.5);
    rt.update(|s, _| {
        s.presentation.columns[250].width = 240.;
        s.presentation.columns[251].visible = false;
        s.layout.as_mut().unwrap().order.swap(249, 250);
    });
    rt.frame(0.);
    matrix_geometry(&rt, "width/order/visibility first frame");
    let ax = rt.accessibility_json();
    let table = matrix_ax(&ax, "matrix-table").unwrap();
    assert_eq!(table["columnCount"], 999);
    assert!(matrix_ax(table, "matrix-head-c0251").is_none());
    assert_eq!(
        matrix_ax(table, "matrix-head-c0250").unwrap()["columnIndex"],
        250
    );
    assert!((matrix_rect(&rt, "matrix-head-c0250")[2] - 240.).abs() < 0.5);
    rt.set_viewport((520., 300.), 1.);
    rt.frame(0.);
    matrix_geometry(&rt, "known widths resize frame 0");
    rt.update(|s, tx| {
        let row = s.rows[60].clone();
        s.rows = vec![row.clone(), Row::new("replacement", row.cells.clone())].into();
        tx.scroll_to_y("matrix-viewport", 0.);
    });
    rt.frame(0.);
    let ax = rt.accessibility_json();
    let table = matrix_ax(&ax, "matrix-table").unwrap();
    assert_eq!(table["rowCount"], 3);
    assert_eq!(matrix_ax(table, "matrix-row-r0060").unwrap()["rowIndex"], 2);
    assert!(matrix_ax(table, "matrix-row-r0000").is_none());
}

#[test]
fn data_table_bidirectional_large_text_has_fixed_row_extent_and_full_accessible_value() {
    let mut state = matrix_state(100, 80);
    let full = "Long host value with a line break\nthat must never alter the row extent";
    Rc::make_mut(&mut state.rows)[0].cells[0] = full.into();
    state.presentation.density = Density::Dense;
    state.presentation.scale_pct = 200;
    state.presentation.base_size = 16;
    let mut rt = rune::Runtime::new(state, matrix_view, (320., 280.), rune::Env::new(false, 1.));
    rt.frame(0.);
    let row_height = matrix_rect(&rt, "matrix-row-r0000")[3];
    assert!(
        row_height >= 45. && row_height <= 47.,
        "row height {row_height}"
    );
    assert!((matrix_rect(&rt, "matrix-row-r0001")[3] - row_height).abs() < 0.5);
    let tree = rt.accessibility_json();
    assert_eq!(
        matrix_ax(&tree, "matrix-cell-r0000-c0000").unwrap()["name"],
        full
    );
    matrix_geometry(&rt, "large text");
    rt.update(|s, _| {
        s.presentation.density = Density::Comfortable;
        s.presentation.scale_pct = 100;
    });
    rt.frame(0.);
    matrix_geometry(&rt, "changed density and font first frame");
    assert!((matrix_rect(&rt, "matrix-row-r0000")[3] - 44.).abs() < 0.5);
}

#[test]
fn data_table_bidirectional_pin_and_special_rows_keep_explicit_legacy_fallback() {
    let mut state = matrix_state(120, 80);
    state.layout = Some(ColumnLayout {
        order: state.columns.iter().map(|c| c.id.clone()).collect(),
        pinned_left: Some("c0000".into()),
    });
    let mut rt = rune::Runtime::new(state, matrix_view, (320., 350.), rune::Env::new(false, 1.));
    rt.frame(0.);
    let ax = rt.accessibility_json();
    assert_eq!(
        matrix_ax(&ax, "matrix-column-window-status").unwrap()["role"],
        "status"
    );
    assert!(rt.find("matrix-body").is_some());
    assert!(rt.find("matrix-head-c0079").is_some());
    let x = matrix_rect(&rt, "matrix-head-c0000")[0];
    let viewport = matrix_rect(&rt, "matrix-viewport");
    rt.wheel_xy(viewport[0] + 100., viewport[1] + 70., -3000., 0.);
    for _ in 0..60 {
        rt.frame(1. / 60.);
    }
    assert!((matrix_rect(&rt, "matrix-head-c0000")[0] - x).abs() < 0.5);
    assert!((matrix_rect(&rt, "matrix-cell-r0000-c0000")[0] - x).abs() < 0.5);
    assert!(rt.find("matrix-row-r0119").is_none());
    rt.update(|s, _| s.layout.as_mut().unwrap().pinned_left = None);
    rt.frame(0.);
    assert!(rt.find("matrix-column-window-status").is_none());
    assert!(rt.find("matrix-body").is_none());
    matrix_geometry(&rt, "unpin returns to both axes");
}

#[test]
fn data_table_bidirectional_decorated_rows_preserve_legacy_decoration() {
    let h = Harness::new(
        (),
        |_, cx| {
            DataTable::new(
                "special",
                &[Column::new("c", "Col")],
                &[Row::new("a", vec!["A".into()])],
            )
            .virtual_cells::<()>(88.)
            .row_decor(|el, _| el.radius(7.))
            .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 240.),
        false,
    );
    assert_eq!(
        h.a11y("special-column-window-status").unwrap()["role"],
        "status"
    );
    assert!(h.find("special-body").is_some());
    assert_eq!(h.inspect("special-row-a").unwrap().radius, 7.);
}

#[test]
fn data_table_bidirectional_empty_loading_error_and_sparse_rows_are_truthful() {
    let mut h = Harness::new(
        (TableState::Ready, Vec::<Row>::new()),
        |s, cx| {
            DataTable::new(
                "states",
                &[Column::new("name", "Name"), Column::new("qty", "Quantity")],
                &s.1,
            )
            .virtual_cells::<(TableState, Vec<Row>)>(88.)
            .state(s.0.clone())
            .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 200.),
        false,
    );
    assert_eq!(h.a11y("states-table").unwrap()["rowCount"], 1);
    assert_eq!(h.a11y("states-table").unwrap()["columnCount"], 2);
    assert_eq!(h.find("states-state").unwrap().text, "Sem dados");
    h.update(|s, _| s.0 = TableState::Loading);
    h.frame(0.);
    assert_eq!(h.find("states-state").unwrap().text, "Carregando");
    assert_eq!(h.a11y("states-state").unwrap()["role"], "status");
    h.update(|s, _| s.0 = TableState::Error("Host error".into()));
    h.frame(0.);
    assert_eq!(h.a11y("states-state").unwrap()["role"], "alert");
    assert_eq!(h.find("states-state").unwrap().text, "Host error");
    h.update(|s, _| {
        s.0 = TableState::Ready;
        s.1 = vec![
            Row::new("a", vec!["Only".into()]),
            Row::new("a", vec!["Duplicate".into()]),
            Row::new("", vec!["Blank".into()]),
        ];
    });
    h.frame(0.);
    assert_eq!(h.a11y("states-table").unwrap()["rowCount"], 2);
    assert_eq!(h.a11y("states-cell-a-name").unwrap()["name"], "Only");
    assert_eq!(h.a11y("states-cell-a-qty").unwrap()["name"], "Ausente");
}
