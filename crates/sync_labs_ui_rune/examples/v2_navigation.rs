#[path = "vitrine_v2/navigation.rs"]
mod navigation;
use rune as r;
use sync_labs_ui_rune as ui;
#[derive(Default)]
struct State {
    navigation: navigation::State,
}
fn main() {
    r::run(r::AppSpec::<State> {
        scenes: &[
            ("v2-28-tabs", |s| s.navigation = navigation::State::new(28)),
            ("v2-29-bottom-nav", |s| {
                s.navigation = navigation::State::new(29)
            }),
            ("v2-30-stepper", |s| {
                s.navigation = navigation::State::new(30)
            }),
            ("v2-31-pagination", |s| {
                s.navigation = navigation::State::new(31)
            }),
            ("v2-32-breadcrumbs", |s| {
                s.navigation = navigation::State::new(32)
            }),
            ("v2-33-link", |s| s.navigation = navigation::State::new(33)),
            ("v2-34-tree", |s| s.navigation = navigation::State::new(34)),
            ("v2-34-tree-virtual", |s| {
                s.navigation = navigation::State::tree_virtual()
            }),
            ("v2-34-tree-edit-reorder", |s| {
                s.navigation = navigation::State::tree_edit()
            }),
            ("v2-34-tree-lazy-loading", |s| {
                s.navigation = navigation::State::tree_lazy(ui::TreeLoadState::Loading)
            }),
            ("v2-34-tree-lazy-error", |s| {
                s.navigation =
                    navigation::State::tree_lazy(ui::TreeLoadState::Failed("Amostra".into()))
            }),
            ("v2-98-menubar", |s| {
                s.navigation = navigation::State::new(98)
            }),
            ("v2-63-popover-menu-arbitrary", |s| {
                s.navigation = navigation::State::new(163)
            }),
            ("v2-98-menubar-open", |s| {
                s.navigation = navigation::State::menubar_open(false)
            }),
            ("v2-98-menubar-nested", |s| {
                s.navigation = navigation::State::menubar_open(true)
            }),
            ("v2-63-popover-menu-arbitrary-open", |s| {
                s.navigation = navigation::State::popover_open()
            }),
        ],
        fonts: &ui::FONTS,
        families: ("Inter", "JetBrains Mono"),
        ..r::AppSpec::new(
            "v2-navigation",
            (1280., 800.),
            || State {
                navigation: navigation::State::new(28),
            },
            navigation::view,
        )
    });
}
