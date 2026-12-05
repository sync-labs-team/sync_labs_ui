use std::{collections::BTreeSet, path::Path, process::Command};

#[test]
fn generated_catalog_covers_all_declared_ids() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["catalog", "--check"])
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let data: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("components.json")).unwrap()).unwrap();
    let entries = data["components"].as_array().unwrap();
    let ids: BTreeSet<_> = entries
        .iter()
        .map(|e| e["id"].as_str().unwrap().to_owned())
        .collect();
    let last: usize = std::fs::read_to_string(root.join("crates/xtask/catalog-last-id.txt"))
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let expected: BTreeSet<_> = std::iter::once("theme".to_string())
        .chain((1..=last).map(|id| format!("{id:02}")))
        .collect();
    assert_eq!(ids, expected);
    assert_eq!(entries.len(), last + 1);
    let item = |id| entries.iter().find(|e| e["id"] == id).unwrap();
    assert_eq!(item("81")["scene"], "v2-81-toggle-group");
    assert_eq!(item("82")["scene"], "v2-82-input-otp");
    assert_eq!(item("81")["runtime_proof"], "pending");
    assert_eq!(item("82")["runtime_proof"], "pending");
    assert_eq!(item("theme")["scene"], "v2-theme");
    assert_eq!(item("theme")["implementation"], "candidate");
    for id in [
        "01", "02", "03", "04", "05", "06", "07", "08", "23", "24", "35", "36", "37", "53", "63",
    ] {
        let component = item(id);
        assert_eq!(component["implementation"], "candidate", "{id}");
        assert_eq!(component["scene_declared"], true, "{id}");
        assert!(
            component["paths"].as_array().unwrap().iter().any(|p| {
                let p = p.as_str().unwrap();
                p.ends_with("examples/vitrine_v2/b.rs") || p.ends_with("examples/vitrine_v2/c.rs")
            }),
            "{id}: candidate needs its real scene source"
        );
    }
    for (id, scene) in [
        ("06", "v2-06-text-field-error"),
        ("06", "v2-06-text-field-pending"),
        ("07", "v2-07-editable-text-error"),
        ("23", "v2-23-sidebar-grouped"),
        ("37", "v2-37-fit-grid-narrow"),
    ] {
        assert!(
            item(id)["scenes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s == scene)
        );
    }
    for (ids, module) in [
        (
            &["25", "26", "54", "55", "56", "57", "58", "59", "64", "66"][..],
            "d.rs",
        ),
        (&["09", "27", "38", "65"][..], "p2_new.rs"),
        (
            &[
                "10", "11", "12", "13", "14", "15", "17", "19", "20", "21", "22",
            ][..],
            "forms.rs",
        ),
    ] {
        for id in ids {
            let candidate = item(id);
            assert_eq!(candidate["implementation"], "candidate", "{id}");
            assert_eq!(candidate["scene_declared"], true, "{id}");
            assert!(
                candidate["paths"].as_array().unwrap().iter().any(|p| p
                    .as_str()
                    .unwrap()
                    .ends_with(&format!("examples/vitrine_v2/{module}"))),
                "{id}: real scene source required"
            );
        }
    }
    assert!(
        item("63")["aliases"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x == "Popover")
    );
    assert!(
        item("63")["aliases"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x == "Menu")
    );
    assert!(
        item("80")["aliases"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x == "InstrumentCard")
    );
    for (id, symbol, alias) in [
        ("71", "LineChart", "AreaChart"),
        ("77", "InteractiveSeriesChart", "OhlcChart"),
    ] {
        assert!(
            item(id)["aliases"]
                .as_array()
                .unwrap()
                .iter()
                .any(|a| a == alias)
        );
        assert!(
            item(id)["symbols"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s == symbol)
        );
        assert!(
            !item(id)["symbols"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s == alias)
        );
    }
    assert_ne!(item("16")["scene"], item("66")["scene"]);
    for entry in entries {
        assert_eq!(entry["implementation"], "candidate", "{}", entry["id"]);
        assert_eq!(entry["scene_declared"], true);
        assert_eq!(entry["runtime_proof"], "pending");
        assert_eq!(entry["approval"], "pending");
        assert!(!entry["symbols"].as_array().unwrap().is_empty());
        assert!(!entry["paths"].as_array().unwrap().is_empty());
        assert!(
            entry["example"]
                .as_str()
                .unwrap()
                .contains(entry["scene"].as_str().unwrap())
        );
    }
    let llms = std::fs::read_to_string(root.join("llms.txt")).unwrap();
    assert!(
        llms.contains("components.json")
            && llms.contains("v2-theme")
            && llms.contains("v2-80-quote-strip")
    );
}
