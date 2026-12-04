mod common;

#[test]
fn outline_is_small_and_keeps_keys() {
    let text = sync_labs_ui_check::outline(&common::fixture("painel"));
    assert!(text.len() < 3000, "{} bytes", text.len());
    assert!(
        text.lines()
            .any(|line| line.contains("pn-sheet-close") && line.contains("button"))
    );
}
