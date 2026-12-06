//! Neutral sensor table with host-owned presentation and column layout drafts.
use rune as r;
use sync_labs_ui_rune as ui;
use ui::*;

#[derive(Default)]
struct State {
    layout: ColumnLayout,
    presentation: TablePresentation,
    applied: (ColumnLayout, TablePresentation),
    opt_in: bool,
    controls: bool,
    viewport: f32,
    selected: Vec<String>,
    sort: Option<Sort>,
    state: TableState,
}
fn columns() -> Vec<Column> {
    vec![
        Column::new("sensor", "Sensor").mandatory(true).width(180.),
        Column::new("source", "Source").width(180.),
        Column::new("category", "Category").width(180.),
        Column::new("value", "Value")
            .width(180.)
            .align(CellAlign::End),
        Column::new("status", "Status").width(120.),
    ]
}
fn initial() -> State {
    State {
        viewport: 480.,
        selected: vec!["a".into()],
        sort: Some(Sort {
            column: "sensor".into(),
            direction: SortDirection::Ascending,
        }),
        ..Default::default()
    }
}
fn pin(s: &mut State) {
    s.opt_in = true;
    s.layout = ColumnLayout {
        order: vec![
            "status".into(),
            "sensor".into(),
            "source".into(),
            "category".into(),
            "value".into(),
        ],
        pinned_left: Some("status".into()),
    };
    s.applied = (s.layout.clone(), s.presentation.clone());
}
fn view(s: &State, cx: &mut r::Cx<State>) -> r::El {
    let t = Theme::new(ui::bridge::ctx(cx).system_dark, Accent::Blue);
    let cols = columns();
    let specs = cols.iter().map(Column::spec).collect::<Vec<_>>();
    let rows = [
        Row::new(
            "a",
            vec![
                "Sensor A".into(),
                "Origin with a long line of text that wraps on several lines of the table".into(),
                "Indoor".into(),
                "0".into(),
                "Ready".into(),
            ],
        ),
        Row::new(
            "b",
            vec![
                "Sensor B".into(),
                "Node B".into(),
                "Outdoor".into(),
                "Ausente".into(),
                "Offline".into(),
            ],
        ),
        Row::new(
            "c",
            vec![
                "Sensor C".into(),
                "Node C".into(),
                "Indoor".into(),
                "12".into(),
                "Ready".into(),
            ],
        ),
    ];
    let rows = if s.state == TableState::Ready {
        &rows[..]
    } else {
        &[]
    };
    let mut table = DataTable::new("measurements", &cols, rows)
        .label("Sensor measurements")
        .banded()
        .selected(&s.selected)
        .sort(s.sort.clone())
        .state(s.state.clone())
        .presentation(&s.presentation)
        .presentation_controls(s.controls)
        .on_sort(|s: &mut State, column, direction, _| s.sort = Some(Sort { column, direction }))
        .on_select(|s: &mut State, id, _| s.selected = vec![id])
        .on_presentation({
            let specs = specs.clone();
            move |s: &mut State, edit, _| match edit {
                PresentationEdit::Apply => s.applied = (s.layout.clone(), s.presentation.clone()),
                PresentationEdit::Cancel => (s.layout, s.presentation) = s.applied.clone(),
                PresentationEdit::Reset => (s.layout, s.presentation) = Default::default(),
                edit => {
                    if let Ok(p) = s.presentation.clone().edited(edit, &specs)
                        && s.layout.validated(&specs, &p).is_ok()
                    {
                        s.presentation = p;
                    }
                }
            }
        });
    if s.opt_in {
        table = table
            .column_layout(&s.layout, Some(s.viewport))
            .on_column_layout_edit(move |s: &mut State, edit, _| {
                if let Ok(layout) = s.layout.edited(edit, &specs, &s.presentation) {
                    s.layout = layout;
                }
            });
    }
    ui::bridge::el(
        col()
            .w_full()
            .h_full()
            .fill(t.tone().page)
            .pad(16.)
            .scroll_y()
            .child(col().w(s.viewport).child(table.build(&t))),
    )
}
fn main() {
    r::run(r::AppSpec::<State> {
        scenes: &[
            ("default", |_| {}),
            ("ordered-default", |s| s.opt_in = true),
            ("pin", pin),
            ("narrow", |s| {
                pin(s);
                s.viewport = 150.;
            }),
            ("edit", |s| {
                pin(s);
                s.controls = true;
            }),
            ("loading", |s| s.state = TableState::Loading),
            ("loading-ordered", |s| {
                s.state = TableState::Loading;
                s.opt_in = true;
            }),
            ("error", |s| {
                s.state = TableState::Error("No connection".into())
            }),
            ("error-ordered", |s| {
                s.state = TableState::Error("No connection".into());
                s.opt_in = true;
            }),
        ],
        fonts: &ui::FONTS,
        families: ("Inter", "JetBrains Mono"),
        ..r::AppSpec::new("measurement-table", (720., 900.), initial, view)
    });
}
