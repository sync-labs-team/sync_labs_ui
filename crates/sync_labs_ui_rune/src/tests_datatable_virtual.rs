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
