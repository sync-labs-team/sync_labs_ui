#[path = "vitrine_v2/data.rs"]
mod data;
use rune as r;
use sync_labs_ui_rune as ui;
struct State {
    data: data::State,
}
fn app_spec() -> r::AppSpec<State> {
    r::AppSpec::<State> {
        scenes: &[
            ("v2-39-data-table", |s| s.data = data::State::new(39)),
            ("v2-39-data-table-windowed", |s| {
                s.data = data::State::windowed_table()
            }),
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
            ("v2-46-graph-view", |s| s.data = data::State::new(46)),
            // Keep the original standalone spelling for callers of this example.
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
    }
}

fn main() {
    r::run(app_spec());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standalone_graph_scene_routes_canonical_key_and_legacy_alias() {
        let spec = app_spec();
        for name in ["v2-46-graph-view", "v2-46-graph-data::view"] {
            let (_, setup) = spec
                .scenes
                .iter()
                .find(|(key, _)| *key == name)
                .unwrap_or_else(|| panic!("missing graph scene {name}"));
            let mut state = (spec.init)();
            setup(&mut state);
            let mut rt = r::Runtime::with_text(
                state,
                spec.view,
                (1280., 800.),
                r::Env::new(false, 1.),
                r::text::TextSystem::new(spec.fonts, spec.families),
            );
            rt.frame(0.);
            assert!(
                rt.elements()
                    .iter()
                    .any(|e| e.key.as_deref() == Some("h-graph-node-a"))
            );
        }
    }
}
