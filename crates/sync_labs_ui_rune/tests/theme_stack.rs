// Own file = own process: the theme table is process-wide, so any other test could build it first on a bigger stack.
#[test]
fn resolved_themes_build_within_a_small_stack() {
    std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(|| {
            let _ = sync_labs_ui_rune::Theme::new(false, sync_labs_ui_rune::Accent::Blue).tone();
        })
        .unwrap()
        .join()
        .unwrap();
}
