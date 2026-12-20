use super::*;
use crate::testing::{Harness, Key};
fn theme(cx: &Ctx) -> Theme {
    Theme::new(cx.system_dark, Accent::Blue)
}
fn points() -> Vec<ChartPoint> {
    vec![
        ChartPoint::new("A", -5.),
        ChartPoint::missing("B"),
        ChartPoint::new("C", 0.),
        ChartPoint::new("D", 10.),
    ]
}
fn series() -> Vec<ChartSeries> {
    vec![ChartSeries::new("s", "Sample", points())]
}
#[test]
fn chart_points_report_missing_separately_from_zero() {
    let h = Harness::new(
        (),
        |_, cx| {
            col()
                .child(BarChart::new("bar", "Bars", &series()).build(&theme(cx)))
                .child(
                    LineChart::new("line", "Line", &series())
                        .area(true)
                        .build(&theme(cx)),
                )
        },
        (360., 900.),
        false,
    );
    for key in ["bar", "line"] {
        assert_eq!(h.find(key).unwrap().role, "group");
        assert_eq!(
            h.find(&format!("{key}-point-0-1")).unwrap().label,
            "Sample: B, Sem dado"
        );
        assert_eq!(
            h.find(&format!("{key}-point-0-2")).unwrap().label,
            "Sample: C, 0"
        );
        let rect = h.find(&format!("{key}-plot")).unwrap().rect;
        assert!(rect.w <= 360.5 && rect.w > 0.);
    }
}
#[test]
fn funnel_and_donut_invalid_empty_and_zero_are_explicit() {
    let h = Harness::new(
        (),
        |_, cx| {
            let p = [
                ChartPoint::new("A", 100.),
                ChartPoint::new("B", 0.),
                ChartPoint::missing("C"),
            ];
            let zero = [ChartPoint::new("Zero", 0.)];
            col()
                .child(
                    FunnelChart::new("fun", "Stages", &p)
                        .denominator(100.)
                        .build(&theme(cx)),
                )
                .child(DonutChart::new("donut", "Parts", &zero).build(&theme(cx)))
        },
        (360., 700.),
        false,
    );
    assert!(h.find("fun-point-0-1").unwrap().label.contains("0%"));
    assert!(h.find("donut-empty").is_none());
    assert_eq!(h.find("donut-total").unwrap().text, "0");
    assert!(h.find("donut-total-zero").is_some());
    assert!(h.find("donut-point-0-0").unwrap().label.contains("0"));
}
#[test]
fn sparkline_and_heatmap_keep_text_alternative() {
    let h = Harness::new(
        (),
        |_, cx| {
            col()
                .child(Sparkline::new("spark", "Trend", &points()).build(&theme(cx)))
                .child(
                    Heatmap::new(
                        "heat",
                        "Cells",
                        &["R1", "R2"],
                        &["C1", "C2"],
                        &[Some(0.), Some(5.), None],
                    )
                    .build(&theme(cx)),
                )
        },
        (360., 800.),
        false,
    );
    assert!(h.find("spark-summary").unwrap().text.contains("-5"));
    assert!(h.find("heat-cell-0-0").unwrap().label.contains("0"));
    assert!(h.find("heat-cell-1-1").unwrap().label.contains("Sem dado"));
}
#[test]
fn upload_fake_host_choose_cancel_retry() {
    let mut h = Harness::new(
        Vec::<String>::new(),
        |_, cx| {
            Upload::new(
                "upload",
                "Files",
                &[
                    UploadFile::new("1", "one.txt", Some(10), UploadStatus::Uploading)
                        .progress(Some(0.5)),
                    UploadFile::new("2", "two.txt", None, UploadStatus::Error("Offline".into())),
                ],
            )
            .on_choose(|s: &mut Vec<String>, _| s.push("choose".into()))
            .on_cancel(|s: &mut Vec<String>, id, _| s.push(format!("cancel:{id}")))
            .on_retry(|s: &mut Vec<String>, id, _| s.push(format!("retry:{id}")))
            .build(&theme(cx))
        },
        (360., 550.),
        false,
    );
    h.key(Key::Tab);
    h.key(Key::Enter);
    h.press("upload-file-1-cancel");
    h.press("upload-file-2-retry");
    assert_eq!(h.state(), &["choose", "cancel:1", "retry:2"]);
}
#[test]
fn recorder_fake_host_actions_and_invalid_level() {
    let mut h = Harness::new(
        (RecorderState::Idle, 0usize),
        |s, cx| {
            AudioRecorder::new("audio", "Recorder", &s.0)
                .on_start(|s: &mut (RecorderState, usize), _| {
                    s.1 += 1;
                    s.0 = RecorderState::Recording {
                        elapsed_ms: 1000,
                        level: Some(f64::NAN),
                    }
                })
                .on_pause(|s: &mut (RecorderState, usize), _| {
                    s.0 = RecorderState::Paused {
                        elapsed_ms: 1000,
                        level: None,
                    }
                })
                .on_resume(|s: &mut (RecorderState, usize), _| {
                    s.0 = RecorderState::Recording {
                        elapsed_ms: 1000,
                        level: Some(0.),
                    }
                })
                .on_stop(|s: &mut (RecorderState, usize), _| {
                    s.0 = RecorderState::Stopped { elapsed_ms: 1000 }
                })
                .on_cancel(|s: &mut (RecorderState, usize), _| s.0 = RecorderState::Idle)
                .reduced_motion(cx.reduced_motion)
                .build(&theme(cx))
        },
        (360., 400.),
        false,
    );
    h.key(Key::Tab);
    h.key(Key::Space);
    h.frame(0.);
    assert_eq!(h.state().1, 1);
    assert!(h.find("audio-level").unwrap().label.contains("Sem dado"));
    h.press("audio-pause");
    h.press("audio-resume");
    h.press("audio-stop");
    assert!(matches!(h.state().0, RecorderState::Stopped { .. }));
    h.press("audio-start");
    assert_eq!(h.state().1, 2);
    assert!(matches!(h.state().0, RecorderState::Recording { .. }));
    h.reduced_motion(true);
    h.frame(0.);
    assert!(h.find("audio-time-d0").is_some());
    assert!(h.find("audio-time-g0").is_none());
    h.press("audio-stop");
    h.press("audio-cancel");
    assert!(matches!(h.state().0, RecorderState::Idle));
}

#[test]
fn upload_drop_forwards_only_event_paths_without_reading() {
    let mut h = Harness::new(
        Vec::<std::path::PathBuf>::new(),
        |_, cx| {
            Upload::new("upload", "Files", &[])
                .on_drop(|s: &mut Vec<std::path::PathBuf>, paths, _| *s = paths)
                .build(&theme(cx))
        },
        (360., 220.),
        false,
    );
    let path = std::path::PathBuf::from("fictional-not-required-to-exist.txt");
    h.drop_files("upload-zone", vec![path.clone()]);
    assert_eq!(h.state(), &[path]);
}

#[test]
fn chart_selection_is_host_owned_and_keyboard_reachable() {
    let mut h = Harness::new(
        None,
        |s, cx| {
            BarChart::new("bar", "Bars", &series())
                .selected(*s)
                .on_pick(|s: &mut Option<(usize, usize)>, a, b, _| *s = Some((a, b)))
                .build(&theme(cx))
        },
        (360., 500.),
        false,
    );
    h.key(Key::Tab);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(*h.state(), Some((0, 0)));
    h.press("bar-point-0-2");
    assert_eq!(*h.state(), Some((0, 2)));
    assert!(h.inspect("bar-point-0-2").unwrap().item_selected);
}
#[test]
fn v2_75_heatmap_nonnegative_zero_domain_and_invalid_value() {
    let h = Harness::new(
        (),
        |_, cx| {
            Heatmap::new(
                "heat-domain",
                "Heat",
                &["R"],
                &["A", "B", "C", "D"],
                &[Some(-5.), Some(0.), Some(3.), Some(8.)],
            )
            .build(&theme(cx))
        },
        (360., 400.),
        false,
    );
    assert!(h.find("heat-domain-legend").unwrap().text.contains("0 a 8"));
    assert_eq!(h.a11y("heat-domain-cell-0-0").unwrap()["value"], "Sem dado");
    assert_eq!(h.a11y("heat-domain-cell-0-1").unwrap()["value"], "0");
    assert_eq!(h.a11y("heat-domain-cell-0-3").unwrap()["value"], "8");
}
#[test]
fn v2_74_donut_missing_and_overflow_have_distinct_total() {
    let h = Harness::new(
        (),
        |_, cx| {
            col()
                .child(
                    DonutChart::new("missing", "Missing", &[ChartPoint::missing("A")])
                        .build(&theme(cx)),
                )
                .child(
                    DonutChart::new(
                        "overflow",
                        "Overflow",
                        &[
                            ChartPoint::new("A", f64::MAX),
                            ChartPoint::new("B", f64::MAX),
                        ],
                    )
                    .build(&theme(cx)),
                )
        },
        (360., 700.),
        false,
    );
    assert!(h.find("missing-empty").is_some());
    assert_eq!(h.find("missing-total").unwrap().text, "Sem dado");
    assert!(h.find("overflow-total").unwrap().text.contains("limite"));
    assert!(h.find("overflow-empty").is_none());
}
#[test]
fn v2_70_71_axis_legend_and_selected_readonly_mark() {
    let h = Harness::new(
        (),
        |_, cx| {
            let s = series();
            let t = theme(cx);
            col()
                .child(
                    BarChart::new("bar-axis", "Bars", &s)
                        .selected(Some((0, 0)))
                        .build(&t),
                )
                .child(
                    LineChart::new("line-axis", "Line", &s)
                        .selected(Some((0, 3)))
                        .build(&t),
                )
        },
        (360., 900.),
        false,
    );
    for key in ["bar-axis", "line-axis"] {
        assert!(h.find(&format!("{key}-categories")).is_some());
        assert!(h.find(&format!("{key}-axis-values")).is_some());
        assert!(h.find(&format!("{key}-legend")).is_some());
        assert!(h.find(&format!("{key}-selected-mark")).is_some());
    }
    assert_eq!(
        h.a11y("bar-axis-point-0-0").unwrap()["description"],
        "Selecionado"
    );
    assert_eq!(
        h.a11y("line-axis-point-0-3").unwrap()["description"],
        "Selecionado"
    );
}
#[test]
fn v2_16_upload_prompt_and_unbroken_filename_are_honest() {
    let filename = format!("{}.txt", "sample".repeat(48));
    let h = Harness::new(
        filename.clone(),
        |s, cx| {
            let t = theme(cx);
            col()
                .child(
                    Upload::new(
                        "no-drop",
                        "Unavailable",
                        &[UploadFile::new("f", s.clone(), None, UploadStatus::Queued)],
                    )
                    .build(&t),
                )
                .child(
                    Upload::new("choose-only", "Choose", &[])
                        .on_choose(|_: &mut String, _| {})
                        .build(&t),
                )
                .child(
                    Upload::new("disabled", "Disabled", &[])
                        .disabled(true)
                        .on_drop(|_: &mut String, _, _| {})
                        .build(&t),
                )
        },
        (200., 900.),
        false,
    );
    assert!(h.find("no-drop-prompt").unwrap().text.contains("indispon"));
    assert!(
        h.find("choose-only-prompt")
            .unwrap()
            .text
            .contains("Escolha")
    );
    assert!(h.find("disabled-prompt").unwrap().text.contains("indispon"));
    let r = h.find("no-drop-file-f-name").unwrap().rect;
    assert!(r.x + r.w <= 200.5);
    assert_eq!(h.a11y("no-drop-file-f").unwrap()["name"], filename);
}
#[test]
fn v2_chart_extreme_values_and_labels_remain_readable() {
    let h = Harness::new(
        (),
        |_, cx| {
            let name = "longlabel".repeat(28);
            let s = [ChartSeries::new(
                "s",
                name.clone(),
                vec![ChartPoint::new(name.clone(), f64::MAX)],
            )];
            col()
                .child(BarChart::new("extreme", "Long", &s).build(&theme(cx)))
                .child(
                    Heatmap::new(
                        "extreme-heat",
                        "Heat",
                        &[name],
                        &["column"],
                        &[Some(f64::MAX)],
                    )
                    .build(&theme(cx)),
                )
        },
        (200., 1000.),
        false,
    );
    let spoken = h.a11y("extreme-point-0-0").unwrap()["value"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(spoken.parse::<f64>().unwrap(), f64::MAX);
    for id in ["extreme-point-0-0", "extreme-heat-cell-0-0"] {
        let r = h.find(id).unwrap().rect;
        assert!(r.x + r.w <= 200.5);
    }
}

#[test]
fn v2_71_category_geometry_aligns_line_endpoints_and_middle() {
    for n in [1usize, 2, 3] {
        for width in [360., 640.] {
            let h = Harness::new(
                n,
                |n, cx| {
                    let points = (0..*n)
                        .map(|i| {
                            ChartPoint::new(format!("Category {}", "long".repeat(i + 8)), i as f64)
                        })
                        .collect();
                    let series = [ChartSeries::new("sample", "Series", points)];
                    col()
                        .child(LineChart::new("line-geometry", "Line", &series).build(&theme(cx)))
                        .child(BarChart::new("bar-geometry", "Bar", &series).build(&theme(cx)))
                },
                (width, 800.),
                false,
            );
            let plot = h.inspect("line-geometry-plot").unwrap().rect;
            let bar_plot = h.inspect("bar-geometry-plot").unwrap().rect;
            let bar_cats = h.inspect("bar-geometry-categories").unwrap().rect;
            assert!((bar_plot[0] - bar_cats[0]).abs() < 1.5);
            assert!((bar_plot[2] - bar_cats[2]).abs() < 1.5);
            let cats = h.inspect("line-geometry-categories").unwrap().rect;
            assert!((plot[0] - cats[0]).abs() < 1.5);
            assert!((plot[2] - cats[2]).abs() < 1.5);
            for i in 0..n {
                let label = h
                    .inspect(&format!("line-geometry-category-{i}"))
                    .unwrap()
                    .rect;
                let x = if n == 1 {
                    label[0] + label[2] / 2.
                } else if i == 0 {
                    label[0]
                } else if i == n - 1 {
                    label[0] + label[2]
                } else {
                    label[0] + label[2] / 2.
                };
                let position = if n == 1 {
                    0.5
                } else {
                    i as f32 / (n - 1) as f32
                };
                let expected = plot[0] + plot[2] * ((8. + position * 304.) / 320.);
                let bar_label = h
                    .inspect(&format!("bar-geometry-category-{i}"))
                    .unwrap()
                    .rect;
                let bar_center = bar_label[0] + bar_label[2] / 2.;
                let bar_expected =
                    bar_plot[0] + bar_plot[2] * ((8. + (i as f32 + 0.5) / n as f32 * 304.) / 320.);
                assert!((bar_center - bar_expected).abs() < 1.5);
                assert!(
                    (x - expected).abs() < 1.5,
                    "n={n} i={i} width={width} x={x} expected={expected}"
                );
            }
        }
    }
}
#[test]
fn signed_heatmap_preserves_sensor_deviations_and_pick() {
    for dark in [false, true] {
        let mut h = Harness::new(
            None,
            |s, cx| {
                Heatmap::new(
                    "sensor",
                    "Sensor deviations",
                    &["A", "B", "C"],
                    &["A", "B", "C"],
                    &[
                        None,
                        Some(-1.),
                        Some(0.),
                        Some(-1.),
                        None,
                        Some(2.),
                        Some(-0.),
                        Some(2.),
                        None,
                    ],
                )
                .signed(true)
                .selected(*s)
                .on_pick(|s: &mut Option<(usize, usize)>, r, c, _| *s = Some((r, c)))
                .build(&theme(cx))
            },
            (600., 600.),
            dark,
        );
        assert!(h.find("sensor-legend").unwrap().text.contains("-2 a 0 a 2"));
        for (i, expected) in [
            "Sem dado", "-1", "0", "-1", "Sem dado", "2", "0", "2", "Sem dado",
        ]
        .iter()
        .enumerate()
        {
            let key = format!("sensor-cell-{}-{}", i / 3, i % 3);
            assert_eq!(h.a11y(&key).unwrap()["value"], *expected);
        }
        assert_eq!(h.inspect("sensor-swatch-0-1").unwrap().fill.a, 0.5);
        assert_eq!(h.inspect("sensor-swatch-1-2").unwrap().fill.a, 1.);
        h.key(Key::Tab);
        h.key(Key::Enter);
        h.frame(0.);
        assert_eq!(*h.state(), Some((0, 0)));
        h.press("sensor-cell-0-1");
        assert_eq!(*h.state(), Some((0, 1)));
        assert!(h.inspect("sensor-cell-0-1").unwrap().item_selected);
    }
}

#[test]
fn signed_heatmap_extreme_one_sided_and_missing_domains() {
    for (data, legend, first, second) in [
        ([Some(-2.), Some(-1.), None], Some("-2 a 0 a 2"), "-2", "-1"),
        ([Some(1.), Some(2.), None], Some("-2 a 0 a 2"), "1", "2"),
        ([Some(-0.), Some(0.), None], Some("0 a 0 a 0"), "0", "0"),
        (
            [Some(-f64::MAX), Some(f64::MAX), None],
            Some("-1.7976931348623157e308 a 0 a 1.7976931348623157e308"),
            "-1.7976931348623157e308",
            "1.7976931348623157e308",
        ),
        (
            [Some(f64::NAN), Some(f64::INFINITY), Some(f64::NEG_INFINITY)],
            None,
            "Sem dado",
            "Sem dado",
        ),
    ] {
        let h = Harness::new(
            data,
            |s, cx| {
                Heatmap::new(
                    "sensor",
                    "Sensor deviations",
                    &["R"],
                    &["A", "B", "C", "D"],
                    s,
                )
                .signed(true)
                .build(&theme(cx))
            },
            (600., 400.),
            false,
        );
        if let Some(legend) = legend {
            assert!(h.find("sensor-legend").unwrap().text.contains(legend));
        } else {
            assert!(h.find("sensor-empty").is_some());
        }
        assert_eq!(h.a11y("sensor-cell-0-0").unwrap()["value"], first);
        assert_eq!(h.a11y("sensor-cell-0-1").unwrap()["value"], second);
        assert_eq!(h.a11y("sensor-cell-0-2").unwrap()["value"], "Sem dado");
        assert_eq!(h.a11y("sensor-cell-0-3").unwrap()["value"], "Sem dado");
    }
}

#[test]
fn signed_heatmap_paints_diverging_sensor_scale_ignoring_extra_cells() {
    for dark in [false, true] {
        let h = Harness::new(
            (),
            |_, cx| {
                Heatmap::new(
                    "sensor",
                    "Sensor deviations",
                    &["R"],
                    &["A", "B", "C", "D"],
                    &[
                        Some(-f64::from_bits(1)),
                        Some(f64::from_bits(1)),
                        Some(0.),
                        None,
                        Some(f64::MAX),
                    ],
                )
                .signed(true)
                .build(&theme(cx))
            },
            (600., 400.),
            dark,
        );
        let t = Theme::new(dark, Accent::Blue);
        let q = t.tone();
        let swatch = |c| h.inspect(&format!("sensor-swatch-0-{c}")).unwrap().fill;
        assert_eq!(swatch(0), crate::theme::colour(q.accent));
        assert_eq!(swatch(1), crate::theme::colour(q.orange));
        assert_eq!(swatch(2).a, 0.);
        assert_eq!(swatch(3), crate::theme::colour(q.card));
        assert_eq!(h.a11y("sensor-cell-0-0").unwrap()["name"], "R / A, -5e-324");
        assert_eq!(h.a11y("sensor-cell-0-1").unwrap()["name"], "R / B, 5e-324");
        assert!(
            h.find("sensor-legend")
                .unwrap()
                .text
                .contains("-5e-324 a 0 a 5e-324")
        );
        assert!(h.find("sensor-cell-0-4").is_none());
    }
}

#[test]
fn upload_option_one_zone_and_choose_have_distinct_surfaces() {
    for dark in [false, true] {
        let h = Harness::new(
            (),
            |_, cx| {
                Upload::new("upload-style", "Files", &[])
                    .on_choose(|_: &mut (), _| {})
                    .build(&theme(cx))
            },
            (360., 300.),
            dark,
        );
        let t = Theme::new(dark, Accent::Blue);
        let zone = h.inspect("upload-style-zone").unwrap();
        let choose = h.inspect("upload-style-choose").unwrap();
        assert!(zone.rect[3] >= 130.);
        assert_eq!(
            zone.border_color,
            Some(crate::theme::colour(t.tone().text2))
        );
        assert_eq!(zone.fill, crate::theme::colour(t.tone().side));
        assert_eq!(choose.fill, crate::theme::colour(t.tone().accent));
    }
}

#[test]
fn bar_chart_vertical_values_follow_signed_endpoints() {
    for dark in [false, true] {
        for width in [360., 640.] {
            let h = Harness::new(
                (),
                |_, cx| BarChart::new("bars", "Bars", &series()).build(&theme(cx)),
                (width, 600.),
                dark,
            );
            let plot = h.inspect("bars-plot").unwrap().rect;
            for (index, value, position) in [(0, "-5", 1.), (2, "0", 2. / 3.), (3, "10", 0.)] {
                let key = format!("bars-value-0-{index}");
                let label = h.inspect(&key).expect("visible bar value");
                assert_eq!(label.text.as_deref(), Some(value));
                let center = plot[0] + plot[2] * (8. + (index as f32 + 0.5) * 76.) / 320.;
                let end = plot[1] + plot[3] * (8. + position * 144.) / 160.;
                assert!((label.rect[0] + label.rect[2] / 2. - center).abs() < 1.5);
                if index == 0 {
                    assert!(label.rect[1] >= end);
                } else {
                    assert!(label.rect[1] + label.rect[3] <= end + 1.);
                }
            }
            assert!(h.inspect("bars-value-0-1").is_none());
            assert_eq!(h.a11y("bars-point-0-1").unwrap()["value"], "Sem dado");
        }
    }
}

#[test]
fn heatmap_cells_have_top_swatches_and_distinct_missing_value() {
    for dark in [false, true] {
        let h = Harness::new(
            (),
            |_, cx| {
                Heatmap::new(
                    "heat",
                    "Values",
                    &["A"],
                    &["1", "2", "3"],
                    &[Some(0.), Some(4.), None],
                )
                .build(&theme(cx))
            },
            (360., 600.),
            dark,
        );
        let t = Theme::new(dark, Accent::Blue);
        for i in 0..3 {
            let cell = h.inspect(&format!("heat-cell-0-{i}")).unwrap();
            assert_eq!(
                cell.border_color,
                Some(crate::theme::colour(t.tone().text2))
            );
            let swatch = h
                .inspect(&format!("heat-swatch-0-{i}"))
                .expect("top swatch");
            let label = h.inspect(&format!("heat-label-0-{i}")).unwrap();
            assert!(swatch.rect[1] + swatch.rect[3] <= label.rect[1]);
        }
        assert!(h.inspect("heat-swatch-0-0").unwrap().fill.a > 0.);
        assert_eq!(
            h.inspect("heat-value-0-2").unwrap().text.as_deref(),
            Some("—")
        );
        assert_eq!(h.a11y("heat-cell-0-2").unwrap()["value"], "Sem dado");
        assert_eq!(h.a11y("heat-cell-0-0").unwrap()["value"], "0");
    }
}

#[test]
fn recorder_empty_track_distinguishes_missing_from_zero_and_primary_start() {
    for dark in [false, true] {
        for (state, known) in [
            (RecorderState::Idle, None),
            (
                RecorderState::Recording {
                    elapsed_ms: 1000,
                    level: Some(f64::NAN),
                },
                None,
            ),
            (
                RecorderState::Paused {
                    elapsed_ms: 1000,
                    level: None,
                },
                None,
            ),
            (RecorderState::Stopped { elapsed_ms: 1000 }, None),
            (
                RecorderState::Error {
                    message: "Unavailable".into(),
                },
                None,
            ),
            (
                RecorderState::Recording {
                    elapsed_ms: 1000,
                    level: Some(0.),
                },
                Some("0%"),
            ),
            (
                RecorderState::Paused {
                    elapsed_ms: 1000,
                    level: Some(0.5),
                },
                Some("50%"),
            ),
        ] {
            let h = Harness::new(
                state.clone(),
                |s, cx| AudioRecorder::new("audio", "Recorder", s).build(&theme(cx)),
                (360., 480.),
                dark,
            );
            let t = Theme::new(dark, Accent::Blue);
            let track = if let Some(value) = known {
                assert!(h.find("audio-meter-empty").is_none());
                assert_eq!(h.a11y("audio-meter").unwrap()["value"], value);
                h.inspect("audio-meter").unwrap()
            } else {
                assert!(h.a11y("audio-meter").is_none());
                assert!(h.a11y("audio-meter-empty").is_none());
                assert_eq!(h.a11y("audio-level").unwrap()["value"], "Sem dado");
                h.inspect("audio-meter-empty")
                    .expect("visible missing-level track")
            };
            assert_eq!(track.rect[3], 18.);
            assert_eq!(track.fill, crate::theme::colour(t.tone().fill2));
            if matches!(state, RecorderState::Idle | RecorderState::Stopped { .. }) {
                let start = h.inspect("audio-start").unwrap();
                assert_eq!(start.fill, crate::theme::colour(t.tone().accent));
                assert_eq!(h.a11y("audio-start").unwrap()["name"], "Iniciar");
            }
        }
    }
    let mut h = Harness::new(
        0,
        |_, cx| {
            AudioRecorder::new("audio", "Recorder", &RecorderState::Idle)
                .disabled(true)
                .on_start(|s: &mut i32, _| *s += 1)
                .build(&theme(cx))
        },
        (360., 480.),
        false,
    );
    h.press("audio-start");
    assert_eq!(*h.state(), 0);
}

#[test]
fn recorder_start_label_remains_accessible_and_host_owned() {
    let mut h = Harness::new(
        0,
        |_, cx| {
            AudioRecorder::new("audio", "Recorder", &RecorderState::Idle)
                .start_label("Iniciar simulação")
                .on_start(|s: &mut i32, _| *s += 1)
                .build(&theme(cx))
        },
        (360., 480.),
        false,
    );
    assert_eq!(h.a11y("audio-start").unwrap()["name"], "Iniciar simulação");
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("audio-start").unwrap().focused);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(*h.state(), 1);
}

#[test]
fn solid_pie_keeps_labels_totals_and_host_selection_with_default_donut() {
    for dark in [false, true] {
        let mut h = Harness::new(
            None,
            |selected, cx| {
                let t = theme(cx);
                let data = [
                    ChartPoint::new("Alpha", 3.),
                    ChartPoint::new("Beta", 2.),
                    ChartPoint::new("Zero", 0.),
                    ChartPoint::new("Negative", -1.),
                    ChartPoint::missing("Missing"),
                ];
                col()
                    .gap(10.)
                    .child(DonutChart::new("donut", "Donut", &data).build(&t))
                    .child(
                        DonutChart::new("pie", "Solid pie", &data)
                            .solid(true)
                            .selected(*selected)
                            .on_pick(|s: &mut Option<(usize, usize)>, a, b, _| *s = Some((a, b)))
                            .build(&t),
                    )
            },
            (240., 1200.),
            dark,
        );
        let ring = h.find("donut-plot").unwrap().rect;
        let ring_total = h.find("donut-total").unwrap().rect;
        assert!(ring_total.y > ring.y && ring_total.y + ring_total.h < ring.y + ring.h);
        let plot = h.find("pie-plot").unwrap().rect;
        let total = h.find("pie-total").unwrap();
        assert!(total.rect.y >= plot.y + plot.h);
        assert_eq!(total.text, "5");
        for (i, expected) in [
            "3 (60%)",
            "2 (40%)",
            "0 (0%)",
            "Sem dado (\u{2014})",
            "Sem dado (\u{2014})",
        ]
        .iter()
        .enumerate()
        {
            assert_eq!(
                h.a11y(&format!("pie-point-0-{i}")).unwrap()["value"],
                *expected
            );
        }
        h.press("pie-point-0-1");
        assert_eq!(*h.state(), Some((0, 1)));
        assert!(h.inspect("pie-point-0-1").unwrap().item_selected);
    }
}

#[test]
fn solid_pie_empty_zero_and_overflow_totals_are_distinct() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = theme(cx);
            col()
                .child(
                    DonutChart::new("empty-pie", "Empty", &[])
                        .solid(true)
                        .build(&t),
                )
                .child(
                    DonutChart::new("zero-pie", "Zero", &[ChartPoint::new("Zero", 0.)])
                        .solid(true)
                        .build(&t),
                )
                .child(
                    DonutChart::new(
                        "overflow-pie",
                        "Overflow",
                        &[
                            ChartPoint::new("A", f64::MAX),
                            ChartPoint::new("B", f64::MAX),
                        ],
                    )
                    .solid(true)
                    .build(&t),
                )
        },
        (360., 1200.),
        false,
    );
    assert_eq!(h.find("empty-pie-total").unwrap().text, "Sem dado");
    assert!(h.find("empty-pie-empty").is_some());
    assert_eq!(h.find("zero-pie-total").unwrap().text, "0");
    assert!(h.find("zero-pie-total-zero").is_some());
    assert!(
        h.find("overflow-pie-total")
            .unwrap()
            .text
            .contains("limite")
    );
    assert!(h.find("overflow-pie-empty").is_none());
}
#[test]
fn upload_attachment_previews_and_removal_are_opt_in_and_host_owned() {
    struct Host {
        files: Vec<UploadFile>,
        removed: Vec<String>,
        disabled: bool,
        accept_remove: bool,
    }
    let mut h = Harness::new(
        Host {
            files: vec![
                UploadFile::new("a", "photo.png", Some(42), UploadStatus::Uploading)
                    .progress(Some(0.)),
                UploadFile::new("b", "done.txt", None, UploadStatus::Completed),
                UploadFile::new("c", "waiting.txt", None, UploadStatus::Queued)
                    .progress(Some(f64::NAN)),
                UploadFile::new(
                    "d",
                    "error.txt",
                    None,
                    UploadStatus::Error("Simulated".into()),
                ),
                UploadFile::new("e", "cancelled.txt", None, UploadStatus::Cancelled),
                UploadFile::new("b", "duplicate.txt", None, UploadStatus::Completed),
                UploadFile::new(" ", "blank.txt", None, UploadStatus::Completed),
            ],
            removed: Vec::new(),
            disabled: false,
            accept_remove: false,
        },
        |s, cx| {
            Upload::new("attach", "Attachments", &s.files)
                .preview("a", text("Preview").key("fake-preview").h(44.))
                .preview("missing", text("Missing").key("missing-preview"))
                .disabled(s.disabled)
                .on_remove(|host: &mut Host, id, _| {
                    host.removed.push(id.clone());
                    if host.accept_remove {
                        host.files.retain(|file| file.id != id);
                    }
                })
                .build(&theme(cx))
        },
        (320., 1400.),
        false,
    );
    assert!(h.find("fake-preview").is_some());
    assert!(h.a11y("fake-preview").is_none());
    assert!(h.find("missing-preview").is_none());
    assert!(h.find("attach-file-a-progress").is_some());
    assert!(h.find("attach-file-c-progress").is_none());
    assert!(h.find("attach-remove- ").is_none());
    assert_eq!(
        h.all()
            .iter()
            .filter(|n| n.key == "attach-remove-b")
            .count(),
        1
    );
    for id in ["a", "b", "c", "d", "e"] {
        assert!(h.find(&format!("attach-remove-{id}")).is_some());
    }
    h.press("attach-remove-a");
    assert_eq!(h.state().removed, ["a"]);
    assert!(h.find("fake-preview").is_some());
    h.update(|s, _| s.disabled = true);
    h.frame(0.);
    h.press("attach-remove-b");
    assert_eq!(h.state().removed, ["a"]);
    h.update(|s, _| {
        s.disabled = false;
        s.accept_remove = true;
    });
    h.frame(0.);
    h.update(|_, tx| tx.focus("attach-remove-b"));
    h.key(Key::Space);
    h.frame(0.);
    assert_eq!(h.state().removed, ["a", "b"]);
    assert!(h.find("attach-remove-b").is_none());
    let default = Harness::new(
        (),
        |_, cx| {
            Upload::new(
                "plain",
                "Files",
                &[UploadFile::new(
                    "b",
                    "done.txt",
                    None,
                    UploadStatus::Completed,
                )],
            )
            .build(&theme(cx))
        },
        (320., 600.),
        false,
    );
    assert!(default.find("plain-remove-b").is_none());
}
#[test]
fn upload_attachment_removal_key_does_not_collide_with_other_file_ids() {
    let mut h = Harness::new(
        Vec::<String>::new(),
        |_, cx| {
            Upload::new(
                "attach",
                "Attachments",
                &[
                    UploadFile::new("a", "First", None, UploadStatus::Completed),
                    UploadFile::new("a-remove", "Second", None, UploadStatus::Completed),
                ],
            )
            .on_remove(|host: &mut Vec<String>, id, _| host.push(id))
            .build(&theme(cx))
        },
        (320., 800.),
        false,
    );
    assert_eq!(
        h.all()
            .iter()
            .filter(|n| n.key == "attach-file-a-remove")
            .count(),
        1
    );
    h.press("attach-remove-a");
    assert_eq!(h.state(), &["a"]);
    h.press("attach-remove-a-remove");
    assert_eq!(h.state(), &["a", "a-remove"]);
}

#[test]
fn funnel_negative_implicit_base_is_disclosed_as_invalid() {
    let h = Harness::new(
        (),
        |_, cx| {
            let stages = [ChartPoint::new("A", -5.), ChartPoint::new("B", 4.)];
            let zero = [ChartPoint::new("A", 0.), ChartPoint::new("B", 4.)];
            let missing = [ChartPoint::missing("A"), ChartPoint::new("B", 4.)];
            let valid = [ChartPoint::new("A", 8.), ChartPoint::new("B", 4.)];
            let t = theme(cx);
            col()
                .child(FunnelChart::new("negative", "Stages", &stages).build(&t))
                .child(FunnelChart::new("zero", "Stages", &zero).build(&t))
                .child(FunnelChart::new("missing", "Stages", &missing).build(&t))
                .child(
                    FunnelChart::new("explicit", "Stages", &valid)
                        .denominator(f64::NAN)
                        .build(&t),
                )
                .child(
                    FunnelChart::new("infinite", "Stages", &valid)
                        .denominator(f64::INFINITY)
                        .build(&t),
                )
                .child(FunnelChart::new("valid", "Stages", &valid).build(&t))
                .child(
                    FunnelChart::new("override", "Stages", &stages)
                        .denominator(8.)
                        .build(&t),
                )
        },
        (800., 1800.),
        false,
    );
    for (key, base, share) in [
        ("negative", "Base: Inv\u{e1}lida", "\u{2014}"),
        ("zero", "Base: Inv\u{e1}lida", "\u{2014}"),
        ("missing", "Base: Sem dado", "\u{2014}"),
        ("explicit", "Base: Inv\u{e1}lida", "\u{2014}"),
        ("infinite", "Base: Inv\u{e1}lida", "\u{2014}"),
        ("valid", "Base: 8", "50%"),
        ("override", "Base: 8", "50%"),
    ] {
        let prefix = h.find(key).unwrap().path;
        let elements = h.all();
        assert!(
            elements
                .iter()
                .any(|e| e.path.starts_with(&format!("{prefix}/")) && e.text == base),
            "{key}: {base}"
        );
        let point = h.find(&format!("{key}-point-0-1")).unwrap();
        assert!(
            point.label.contains(&format!("4 ({share})")),
            "{key}: {}",
            point.label
        );
        let bar = h.find(&format!("{key}-stage-1")).unwrap();
        if share == "50%" {
            assert!(bar.rect.w > 0.);
        } else {
            assert_eq!(bar.rect.w, 0.);
        }
    }
}
