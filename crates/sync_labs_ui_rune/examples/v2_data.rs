#[path = "vitrine_v2/data.rs"]
mod data;
use rune as r;
use sync_labs_ui_rune as ui;
struct State {
    data: data::State,
}
fn main() {
    r::run(r::AppSpec::<State> {
        scenes: &[
            ("v2-39-data-table", |s| s.data = data::State::new(39)),
            ("v2-39-data-table-virtual", |s| {
                s.data = data::State::virtual_table()
            }),
            ("v2-39-data-table-filter-edit", |s| {
                s.data = data::State::filter_edit_table(false)
            }),
            ("v2-39-data-table-filter-edit-active", |s| {
                s.data = data::State::filter_edit_table(true)
            }),
            ("v2-40-board", |s| s.data = data::State::new(40)),
            ("v2-41-grouped-card-list", |s| s.data = data::State::new(41)),
            ("v2-84-virtual-list", |s| {
                s.data = data::State::virtual_list(false, false)
            }),
            ("v2-84-virtual-list-passive", |s| {
                s.data = data::State::virtual_list(true, false)
            }),
            ("v2-84-virtual-list-disabled", |s| {
                s.data = data::State::virtual_list(true, true)
            }),
            ("v2-84-virtual-list-empty", |s| {
                s.data = data::State::virtual_list_empty()
            }),
            ("v2-84-virtual-list-loading", |s| {
                s.data = data::State::virtual_list_loading()
            }),
            ("v2-84-virtual-list-loading-rows", |s| {
                s.data = data::State::virtual_list_loading_rows()
            }),
            ("v2-84-virtual-list-messages", |s| {
                s.data = data::State::virtual_list_messages()
            }),
            ("v2-42-stat-kpi", |s| s.data = data::State::new(42)),
            ("v2-43-badge-status-pill", |s| s.data = data::State::new(43)),
            ("v2-44-chip", |s| s.data = data::State::new(44)),
            ("v2-45-timeline", |s| s.data = data::State::new(45)),
            ("v2-45-timeline-trace", |s| {
                s.data = data::State::trace(false)
            }),
            ("v2-45-timeline-trace-empty", |s| {
                s.data = data::State::trace(true)
            }),
            ("v2-46-graph-data::view", |s| s.data = data::State::new(46)),
            ("v2-47-avatar-group", |s| s.data = data::State::new(47)),
            ("v2-52-divider", |s| s.data = data::State::new(52)),
            ("v2-41-card-list", |s| s.data = data::State::new(41)),
            ("v2-43-badge-status", |s| s.data = data::State::new(43)),
        ],
        fonts: &ui::FONTS,
        families: ("Inter", "JetBrains Mono"),
        ..r::AppSpec::new(
            "v2-data",
            (1280., 800.),
            || State {
                data: data::State::new(39),
            },
            data::view,
        )
    });
}
