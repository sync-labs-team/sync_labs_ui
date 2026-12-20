use crate::sankey::{EdgeStatus, SankeyEdge, SankeyNode, layout};

#[test]
fn flow_widths_are_global_and_stacks_do_not_overlap() {
    let nodes = [
        SankeyNode::new("a", "A", 0),
        SankeyNode::new("b", "B", 0),
        SankeyNode::new("c", "C", 2),
        SankeyNode::new("d", "D", 7),
    ];
    let edges = [
        SankeyEdge::new("1", "a", "c", Some(f64::MAX)),
        SankeyEdge::new("2", "b", "c", Some(f64::MAX / 2.)),
        SankeyEdge::new("3", "c", "d", Some(f64::MAX)),
    ];
    let g = layout(&nodes, &edges);
    let a = g.ribbons[0];
    let b = g.ribbons[1];
    let c = g.ribbons[2];
    assert_eq!(a.thickness, c.thickness);
    assert!((a.thickness - 2. * b.thickness).abs() < 0.001);
    assert!(a.thickness.is_finite() && a.thickness > 0.);
    assert!((b.to_y - a.to_y - a.thickness).abs() < 0.001);
    assert_eq!(g.nodes[2].column, 1);
    assert_eq!(g.nodes[3].column, 2);
    assert!(g.nodes[0].y + g.nodes[0].height < g.nodes[1].y);
}

#[test]
fn invalid_rows_remain_explicit_and_never_make_ribbons() {
    let nodes = [
        SankeyNode::new("a", "A", 0),
        SankeyNode::new("b", "B", 1),
        SankeyNode::new("a", "Duplicate", 4),
        SankeyNode::new("", "Empty", 1),
        SankeyNode::new("  ", "Blank", 2),
    ];
    let edges = [
        SankeyEdge::new("a", "a", "b", Some(1.)),
        SankeyEdge::new("a", "a", "b", Some(9.)),
        SankeyEdge::new("zero", "a", "b", Some(0.)),
        SankeyEdge::new("missing", "a", "b", None),
        SankeyEdge::new("negative", "a", "b", Some(-1.)),
        SankeyEdge::new("nan", "a", "b", Some(f64::NAN)),
        SankeyEdge::new("back", "b", "a", Some(1.)),
        SankeyEdge::new("unknown", "b", "x", Some(1.)),
        SankeyEdge::new("", "a", "b", Some(1.)),
        SankeyEdge::new("  ", "a", "b", Some(1.)),
    ];
    let g = layout(&nodes, &edges);
    assert_eq!(g.nodes.len(), 2);
    assert_eq!(g.ribbons.len(), 1);
    assert_eq!(
        g.status,
        [
            EdgeStatus::Valid,
            EdgeStatus::Invalid,
            EdgeStatus::Zero,
            EdgeStatus::Missing,
            EdgeStatus::Invalid,
            EdgeStatus::Invalid,
            EdgeStatus::Invalid,
            EdgeStatus::Invalid,
            EdgeStatus::Invalid,
            EdgeStatus::Invalid
        ]
    );
}
