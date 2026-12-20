use super::*;
use crate::testing::Harness;

fn nodes() -> Vec<SankeyNode> {
    vec![
        SankeyNode::new("a", "Source", 0),
        SankeyNode::new("b", "Source", 0),
        SankeyNode::new("c", "Middle", 2),
        SankeyNode::new("d", "End", 5),
        SankeyNode::new("a", "Duplicate", 1),
    ]
}

fn edges() -> Vec<SankeyEdge> {
    vec![
        SankeyEdge::new("first", "a", "c", Some(10.)),
        SankeyEdge::new("second", "b", "c", Some(5.)),
        SankeyEdge::new("third", "c", "d", Some(15.)),
        SankeyEdge::new("zero", "a", "d", Some(0.)),
        SankeyEdge::new("missing", "b", "d", None),
        SankeyEdge::new("negative", "b", "d", Some(-2.)),
        SankeyEdge::new("reverse", "d", "a", Some(3.)),
        SankeyEdge::new("unknown", "a", "x", Some(3.)),
        SankeyEdge::new("first", "a", "d", Some(6.)),
    ]
}

#[test]
fn sankey_preserves_weights_and_passive_semantics() {
    for dark in [false, true] {
        let h = Harness::new(
            (),
            |_, cx| {
                SankeyChart::new("flow", "Flows", &nodes(), &edges())
                    .build(&Theme::new(cx.system_dark, Accent::Blue))
            },
            (320., 1100.),
            dark,
        );
        assert_eq!(h.a11y("flow").unwrap()["name"], "Flows");
        assert!(h.find("flow-plot").is_some());
        assert_eq!(h.a11y("flow-edge-0").unwrap()["value"], "10");
        assert_eq!(h.a11y("flow-edge-1").unwrap()["value"], "5");
        assert_eq!(h.a11y("flow-edge-2").unwrap()["value"], "15");
        assert_eq!(h.a11y("flow-edge-3").unwrap()["value"], "0");
        assert_eq!(h.a11y("flow-edge-4").unwrap()["value"], "Sem dado");
        for i in 5..=8 {
            let ax = h.a11y(&format!("flow-edge-{i}")).unwrap();
            assert_eq!(ax["role"], "list-item");
            assert!(ax["value"].as_str().unwrap().contains("inv"));
        }
        assert_eq!(h.a11y("flow-edge-0").unwrap()["role"], "list-item");
        assert_eq!(h.a11y("flow-node-0").unwrap()["name"], "Source");
        assert!(h.find("flow-node-4").is_none());
        let scroll = h.find("flow-scroll").unwrap().rect;
        assert!(scroll.w <= 320.);
    }
}

#[test]
fn sankey_empty_and_zero_flows_do_not_invent_ribbons() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = Theme::new(cx.system_dark, Accent::Blue);
            col()
                .child(
                    SankeyChart::new(
                        "zero",
                        "Zero",
                        &nodes(),
                        &[SankeyEdge::new("zero", "a", "c", Some(0.))],
                    )
                    .build(&t),
                )
                .child(SankeyChart::new("empty", "Empty", &[], &[]).build(&t))
        },
        (360., 1400.),
        false,
    );
    assert!(h.find("zero-plot").is_some());
    assert!(h.find("zero-status").is_some());
    assert!(h.find("empty-plot").is_none());
    assert!(h.find("empty-status").is_some());
}

#[test]
fn sankey_empty_labels_use_node_ids_and_parallel_rows_have_distinct_names() {
    let h = Harness::new(
        (),
        |_, cx| {
            let nodes = [SankeyNode::new("a", "  ", 0), SankeyNode::new("b", "", 1)];
            let edges = [
                SankeyEdge::new("edge-A", "a", "b", Some(1.)),
                SankeyEdge::new("edge-B", "a", "b", Some(1.)),
            ];
            SankeyChart::new("flow", "Flow", &nodes, &edges)
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 1000.),
        false,
    );
    assert_eq!(h.a11y("flow-node-0").unwrap()["name"], "a");
    assert_eq!(h.a11y("flow-node-1").unwrap()["name"], "b");
    for (i, id) in ["edge-A", "edge-B"].into_iter().enumerate() {
        let ax = h.a11y(&format!("flow-edge-{i}")).unwrap();
        assert!(ax["name"].as_str().unwrap().contains(id));
        assert_eq!(ax["value"], "1");
    }
}

#[test]
fn sankey_narrow_scrolls_geometry_and_preserves_subpixel_values() {
    let mut h = Harness::new(
        (),
        |_, cx| {
            let edges = [
                SankeyEdge::new("large", "a", "c", Some(f64::MAX)),
                SankeyEdge::new("tiny", "c", "d", Some(f64::MIN_POSITIVE)),
            ];
            SankeyChart::new("flow", "Flow", &nodes(), &edges)
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (320., 1100.),
        false,
    );
    let scroll = h.find("flow-scroll").unwrap().rect;
    let before = h.find("flow-diagram").unwrap().rect.x;
    h.wheel_at(scroll.x + 100., scroll.y + 40., -230., 0.);
    for _ in 0..30 {
        h.frame(1. / 60.);
    }
    let after = h.find("flow-diagram").unwrap().rect.x;
    assert!(
        after < before,
        "diagram should advance within the horizontal viewport: {before} {after}"
    );
    let value = h.a11y("flow-edge-1").unwrap()["value"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(value.contains("precisão") && value.contains("e-308"));
}
