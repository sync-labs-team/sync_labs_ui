use super::*;
use crate::testing::Harness;
use crate::theme::colour;
use sync_labs_ui_tokens as tok;

fn theme(cx: &Ctx) -> Theme {
    Theme::new(cx.system_dark, Accent::Blue)
}

fn chart(kind: &str, dark: bool) -> Harness<String> {
    Harness::new(
        kind.to_owned(),
        |kind, cx| {
            let t = theme(cx);
            let points = [ChartPoint::new("A", 10.), ChartPoint::new("B", 5.)];
            let series = [ChartSeries::new("s", "Series", points.to_vec())];
            match kind.as_str() {
                "line" => LineChart::new("chart", "Line", &series)
                    .area(true)
                    .build(&t),
                "funnel" => FunnelChart::new("chart", "Funnel", &points).build(&t),
                "spark" => Sparkline::new("chart", "Spark", &points).build(&t),
                "bar" => BarChart::new("chart", "Bar", &series).build(&t),
                "donut" => DonutChart::new("chart", "Donut", &points).build(&t),
                "heat" => Heatmap::new("chart", "Heat", &["A"], &["B"], &[Some(5.)]).build(&t),
                _ => unreachable!(),
            }
        },
        (600., 800.),
        dark,
    )
}

fn chart_fill(kind: &str) {
    for dark in [false, true] {
        let h = chart(kind, dark);
        assert_eq!(
            h.inspect("chart").unwrap().fill,
            colour(Theme::new(dark, Accent::Blue).tone().card),
            "{kind} background"
        );
    }
}

fn chart_radius(kind: &str, radius: f32) {
    for dark in [false, true] {
        let h = chart(kind, dark);
        assert_eq!(h.inspect("chart").unwrap().radius, radius, "{kind} radius");
    }
}

#[test]
fn line_area_background() {
    chart_fill("line");
}
#[test]
fn line_area_radius() {
    chart_radius("line", tok::RADIUS.check);
}
#[test]
fn funnel_background() {
    chart_fill("funnel");
}
#[test]
fn funnel_radius() {
    chart_radius("funnel", tok::RADIUS.check);
}
#[test]
fn sparkline_background() {
    chart_fill("spark");
}
#[test]
fn sparkline_radius() {
    chart_radius("spark", tok::RADIUS.check);
}

fn unchanged_frame(kind: &str) {
    chart_fill(kind);
    chart_radius(kind, tok::RADIUS.card);
    for dark in [false, true] {
        let h = chart(kind, dark);
        let q = Theme::new(dark, Accent::Blue);
        assert_eq!(
            h.inspect("chart").unwrap().border_color,
            Some(colour(q.tone().sep)),
            "{kind} border color"
        );
        assert_eq!(
            h.solid_border_widths("chart"),
            [1.; 4],
            "{kind} solid border width"
        );
    }
}

#[test]
fn bar_frame_unchanged() {
    unchanged_frame("bar");
}
#[test]
fn donut_frame_unchanged() {
    unchanged_frame("donut");
}
#[test]
fn heatmap_frame_unchanged() {
    unchanged_frame("heat");
}

fn series(dark: bool, selected: bool) -> Harness<bool> {
    Harness::new(
        selected,
        |selected, cx| {
            let data = ChartData {
                series: vec![SeriesPoint {
                    id: "a".into(),
                    time_label: "T1".into(),
                    value: Some(10.),
                }],
                ..ChartData::default()
            };
            InteractiveSeriesChart::new("series", "Series", &data)
                .mode(SupportedView::Line)
                .crosshair(selected.then_some("a"))
                .on_crosshair(|s: &mut bool, _, _| *s = true)
                .build(&theme(cx))
        },
        (600., 800.),
        dark,
    )
}

#[test]
fn series_shell_background() {
    for dark in [false, true] {
        for selected in [false, true] {
            let h = series(dark, selected);
            assert_eq!(h.inspect("series-point-a").unwrap().item_selected, selected);
            assert_eq!(
                h.inspect("series").unwrap().fill,
                colour(Theme::new(dark, Accent::Blue).tone().card),
                "series background"
            );
        }
    }
}

#[test]
fn series_shell_radius() {
    for dark in [false, true] {
        for selected in [false, true] {
            let h = series(dark, selected);
            assert_eq!(
                h.inspect("series").unwrap().radius,
                tok::RADIUS.check,
                "series radius"
            );
        }
    }
}

fn depth(dark: bool, compact: bool, selected: bool) -> Harness<(bool, bool)> {
    Harness::new(
        (compact, selected),
        |&(compact, selected), cx| {
            let levels = [
                DepthLevel::new("a", DepthSide::Left, "10", Some("2".into()))
                    .bar_fraction(Some(0.5)),
                DepthLevel::new("b", DepthSide::Right, "11", Some("3".into()))
                    .bar_fraction(Some(0.75)),
            ];
            let presentation = TablePresentation {
                density: if compact {
                    Density::Compact
                } else {
                    Density::Comfortable
                },
                ..TablePresentation::default()
            };
            DepthLadder::new("depth", "Depth", &levels)
                .presentation(&presentation)
                .selected(selected.then_some("a"))
                .on_select(|s: &mut (bool, bool), _, _| s.1 = true)
                .build(&theme(cx))
        },
        (if compact { 360. } else { 900. }, 800.),
        dark,
    )
}

#[test]
fn depth_side_background() {
    for dark in [false, true] {
        for compact in [false, true] {
            let h = depth(dark, compact, false);
            for key in ["depth-bar-a", "depth-bar-b"] {
                assert_eq!(
                    h.inspect_parent(key).unwrap().fill,
                    colour(Theme::new(dark, Accent::Blue).tone().card),
                    "{key} side background"
                );
            }
        }
    }
}

#[test]
fn depth_side_radius() {
    for dark in [false, true] {
        for compact in [false, true] {
            let h = depth(dark, compact, false);
            for key in ["depth-bar-a", "depth-bar-b"] {
                assert_eq!(
                    h.inspect_parent(key).unwrap().radius,
                    tok::RADIUS.check,
                    "{key} side radius"
                );
            }
        }
    }
}

#[test]
fn depth_row_radius() {
    for dark in [false, true] {
        for compact in [false, true] {
            for selected in [false, true] {
                let h = depth(dark, compact, selected);
                for key in ["depth-table-row-a", "depth-table-row-b"] {
                    assert_eq!(h.inspect(key).unwrap().radius, 3., "{key} row radius");
                }
            }
        }
    }
}

#[test]
fn depth_row_start_border() {
    for dark in [false, true] {
        for compact in [false, true] {
            for selected in [false, true] {
                let h = depth(dark, compact, selected);
                let q = Theme::new(dark, Accent::Blue);
                for key in ["depth-table-row-a", "depth-table-row-b"] {
                    let row = h.inspect(key).unwrap();
                    assert_eq!(
                        row.item_selected,
                        selected && key.ends_with("-a"),
                        "{key} selected"
                    );
                    assert_eq!(
                        row.border_color,
                        Some(colour(q.tone().sep)),
                        "{key} border color"
                    );
                    assert_eq!(h.solid_border_widths(key)[3], 3., "{key} solid start width");
                }
            }
        }
    }
}

#[test]
fn data_table_row_shape_unchanged() {
    for dark in [false, true] {
        let h = Harness::new(
            (),
            |_, cx| {
                let cols = [Column::new("name", "Name"), Column::new("qty", "Qty")];
                let rows = [
                    Row::new("a", vec!["A".into(), "2".into()]),
                    Row::new("b", vec!["B".into(), "3".into()]),
                ];
                DataTable::new("table", &cols, &rows).build(&theme(cx))
            },
            (900., 800.),
            dark,
        );
        for key in ["table-row-a", "table-row-b"] {
            assert_eq!(h.inspect(key).unwrap().radius, 0., "{key} radius");
            assert_eq!(h.solid_border_widths(key), [1., 0., 0., 0.], "{key} border");
        }
    }
}

#[test]
fn event_tape_row_shape_unchanged() {
    for dark in [false, true] {
        let h = Harness::new(
            (),
            |_, cx| {
                EventTape::new(
                    "tape",
                    "Tape",
                    &[
                        EventItem::new("a", "T1", "A", vec!["2".into()]),
                        EventItem::new("b", "T2", "B", vec!["3".into()]),
                    ],
                )
                .build(&theme(cx))
            },
            (900., 800.),
            dark,
        );
        for key in ["tape-table-row-a", "tape-table-row-b"] {
            assert_eq!(h.inspect(key).unwrap().radius, 0., "{key} radius");
            assert_eq!(h.solid_border_widths(key), [1., 0., 0., 0.], "{key} border");
        }
    }
}

#[test]
fn depth_row_background_card() {
    for dark in [false, true] {
        for compact in [false, true] {
            let h = depth(dark, compact, false);
            let q = Theme::new(dark, Accent::Blue);
            for key in ["depth-table-row-a", "depth-table-row-b"] {
                let row = h.inspect(key).unwrap();
                assert!(!row.item_selected, "{key} unselected");
                assert_eq!(row.fill, colour(q.tone().card), "{key} background");
            }
        }
    }
}

#[test]
fn depth_side_border() {
    for dark in [false, true] {
        for compact in [false, true] {
            let h = depth(dark, compact, false);
            let q = Theme::new(dark, Accent::Blue);
            for key in ["depth-bar-a", "depth-bar-b"] {
                assert_eq!(
                    h.inspect_parent(key).unwrap().border_color,
                    Some(colour(q.tone().sep)),
                    "{key} side border color"
                );
            }
        }
    }
}

#[test]
fn depth_side_inset() {
    for dark in [false, true] {
        for compact in [false, true] {
            let h = depth(dark, compact, false);
            let padding = if compact { tok::SPACE.xs } else { tok::SPACE.s };
            for key in ["depth-bar-a", "depth-bar-b"] {
                assert_eq!(
                    h.inspect_parent(key).unwrap().inset,
                    [padding + 1.; 4],
                    "{key} side inset"
                );
            }
        }
    }
}

fn sparkline_has_area(on: bool) -> bool {
    let points = [
        ChartPoint::new("A", 1.),
        ChartPoint::new("B", 3.),
        ChartPoint::new("C", 2.),
    ];
    let t = Theme::new(false, Accent::Blue);
    let spark = Sparkline::new("spark", "Trend", &points);
    let spark = if on { spark.area(true) } else { spark };
    let shape = spark.plot_shape(&t).unwrap();
    shape.ops.iter().any(|op| match op {
        rune::shape::Op::Fill { points, color, .. } if (color.a - 0.20).abs() < 0.001 => {
            assert!(points.iter().any(|p| (p[1] - 152.).abs() < 0.5));
            true
        }
        _ => false,
    })
}

#[test]
fn sparkline_opt_in_draws_area_to_baseline() {
    assert!(sparkline_has_area(true));
}

#[test]
fn sparkline_default_has_no_area() {
    assert!(!sparkline_has_area(false));
}

fn funnel_alignment(on: bool) -> Harness<bool> {
    Harness::new(
        on,
        |on, cx| {
            let points = [
                ChartPoint::new("A", 100.),
                ChartPoint::new("B", 60.),
                ChartPoint::new("C", 20.),
            ];
            let chart = FunnelChart::new("funnel", "Stages", &points);
            let chart = if *on { chart.align_start(true) } else { chart };
            chart.build(&theme(cx))
        },
        (600., 800.),
        false,
    )
}

fn assert_funnel_alignment(on: bool) {
    let h = funnel_alignment(on);
    let frame = h.inspect("funnel").unwrap();
    let content_start = frame.rect[0] + frame.inset[0];
    for (i, fraction) in [1., 0.6, 0.2].into_iter().enumerate() {
        let key = format!("funnel-stage-{i}");
        let stage = h.find(&key).unwrap().rect;
        let row = h.inspect_parent(&key).unwrap().rect;
        assert!((row[0] - content_start).abs() <= 0.5);
        let expected_x = if on {
            content_start
        } else {
            row[0] + (row[2] - stage.w) / 2.
        };
        assert!((stage.w - row[2] * fraction).abs() <= 0.5);
        assert!((stage.x - expected_x).abs() <= 0.5, "{key}: {stage:?}");
    }
}

#[test]
fn funnel_opt_in_aligns_stages_to_content_start() {
    assert_funnel_alignment(true);
}

#[test]
fn funnel_default_centres_each_stage() {
    assert_funnel_alignment(false);
}

#[test]
fn sparkline_area_flat_series_still_fills() {
    let points = [
        ChartPoint::new("A", 5.),
        ChartPoint::new("B", 5.),
        ChartPoint::new("C", 5.),
    ];
    let t = Theme::new(false, Accent::Blue);
    let shape = Sparkline::new("s", "T", &points)
        .area(true)
        .plot_shape(&t)
        .unwrap();
    // The plot is 160 high with an 8 pad: the bottom edge is y = 152.
    let filled = shape.ops.iter().any(|op| match op {
        rune::shape::Op::Fill { points, color, .. } if (color.a - 0.20).abs() < 0.001 => {
            points.iter().any(|p| (p[1] - 152.).abs() < 0.5)
        }
        _ => false,
    });
    assert!(filled, "flat sparkline area collapsed onto the line");
}
