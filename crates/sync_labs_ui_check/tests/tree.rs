mod common;

use std::collections::BTreeSet;
use sync_labs_ui_check::{
    Rgba, blend, contrast, parse_hex, parse_tree, preset_colors, token_colors,
};

#[test]
fn real_tree_parses() {
    let t = common::fixture("painel");
    assert!(t.elements.len() > 100 && !t.a11y.is_empty());
    let e = t
        .elements
        .iter()
        .find(|e| e.key.as_deref() == Some("pn-status-label-2"))
        .unwrap();
    assert_eq!(e.color, Some(Rgba(0x14, 0x17, 0x1c, 0xff)));
    assert_eq!(e.rect, Some([1013.23, 164.5, 49.53, 16.0]));
    assert_eq!(t.viewport, Some([1280.0, 800.0]));
}

#[test]
fn a11y_paths_use_roles_with_index() {
    let t = common::fixture("painel");
    assert!(!t.a11y[0].path.contains('[') && !t.a11y[0].path.contains('/'));
    let close = t
        .a11y
        .iter()
        .find(|n| n.key.as_deref() == Some("pn-sheet-close"))
        .unwrap();
    assert!(
        close.path.contains("group[") && close.path.ends_with("button[1]"),
        "{}",
        close.path
    );
    assert!(close.fields.iter().any(|f| f == "actions"));
}

#[test]
fn tolerant_reader_never_panics() {
    for json in [
        "{}",
        r#"{"elements": 3}"#,
        r#"{"elements":[{"rect":"x"}],"accessibility":[]}"#,
        r#"{"elements":[{"path":"a","novoCampo":1}],"accessibility":{"role":"window"}}"#,
    ] {
        assert!(parse_tree(json).is_ok(), "{json}");
    }
    assert!(parse_tree("[]").is_err() && parse_tree("nao").is_err());
}

#[test]
fn contrast_matches_wcag() {
    assert!((contrast([0, 0, 0], [255, 255, 255]) - 21.0).abs() < 0.01);
    assert!((contrast([0x14, 0x17, 0x1c], [0xf5, 0xa7, 0x42]) - 8.97).abs() < 0.01);
    assert!((contrast([0x1f, 0x5f, 0xcc], [0x14, 0x17, 0x1c]) - 3.05).abs() < 0.01);
}

#[test]
fn hex_and_blend() {
    assert_eq!(parse_hex("#14171C"), Some(Rgba(0x14, 0x17, 0x1c, 255)));
    assert_eq!(parse_hex("#ffffff80"), Some(Rgba(255, 255, 255, 0x80)));
    assert_eq!(parse_hex("#fff"), None);
    assert_eq!(parse_hex("14171c"), None);
    assert_eq!(
        blend(Rgba(255, 255, 255, 255), 0.5, [0, 0, 0]),
        [128, 128, 128]
    );
}

#[test]
fn token_colors_match_tokens_json() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../sync_labs_ui_tokens/tokens.json");
    let text = std::fs::read_to_string(path).unwrap();
    let mut expected = BTreeSet::new();
    for piece in text.split('"') {
        if let Some(c) = parse_hex(piece) {
            expected.insert([c.0, c.1, c.2]);
        }
    }
    assert!(expected.len() > 50);
    assert_eq!(token_colors(), &expected);
}

#[test]
fn preset_colors_match_presets_rs() {
    // The appearance presets are generated constants (Primer MIT), kept apart from the own tokens.
    let presets = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../sync_labs_ui_tokens/src/presets.rs");
    let presets = std::fs::read_to_string(presets).unwrap();
    let mut expected = BTreeSet::new();
    for piece in presets.split("Rgba(").skip(1) {
        let v: Vec<u8> = piece
            .split(')')
            .next()
            .unwrap()
            .split(", ")
            .map(|n| n.parse().unwrap())
            .collect();
        expected.insert([v[0], v[1], v[2]]);
    }
    assert!(expected.len() > 50);
    assert_eq!(preset_colors(), &expected);
}

#[test]
fn unstable_follows_d15() {
    let t = common::fixture("molas");
    assert_eq!(t.elements.iter().filter(|e| e.is_unstable()).count(), 19);
}
