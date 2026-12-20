use super::*;
use crate::testing::Harness;

fn series() -> Vec<ChartSeries> {
    vec![
        ChartSeries::new(
            "first",
            "Series A",
            vec![
                ChartPoint::new("ignored", -10.),
                ChartPoint::missing("ignored"),
                ChartPoint::new("ignored", 0.),
                ChartPoint::new("ignored", 10.),
                ChartPoint::new("extra", 42.),
            ],
        ),
        ChartSeries::new("second", "Series B", vec![ChartPoint::new("ignored", 5.)]),
    ]
}

#[test]
fn radial_modes_expose_original_values_without_synthesizing_gaps() {
    for mode in [RadialMode::Line, RadialMode::Bar] {
        for dark in [false, true] {
            let h = Harness::new(
                mode,
                |mode, cx| {
                    RadialChart::new(
                        "radial",
                        "Observations",
                        &["A", "B", "A", "C"],
                        [-10., 10.],
                        &series(),
                    )
                    .mode(*mode)
                    .build(&Theme::new(cx.system_dark, Accent::Blue))
                },
                (240., 1300.),
                dark,
            );
            assert_eq!(h.a11y("radial").unwrap()["name"], "Observations");
            let mode_label = if mode == RadialMode::Line {
                "Linha radial"
            } else {
                "Barras radiais"
            };
            assert_eq!(h.find("radial-mode-label").unwrap().text, mode_label);
            assert!(
                h.a11y("radial").unwrap()["description"]
                    .as_str()
                    .unwrap()
                    .contains(mode_label)
            );
            assert_eq!(h.find("radial-axis-0").unwrap().text, "A");
            assert_eq!(h.find("radial-axis-2").unwrap().text, "A");
            assert_eq!(h.a11y("radial-point-0-0").unwrap()["value"], "-10");
            assert_eq!(h.a11y("radial-point-0-1").unwrap()["value"], "Sem dado");
            assert_eq!(h.a11y("radial-point-0-2").unwrap()["value"], "0");
            assert!(
                h.a11y("radial-point-0-4").unwrap()["value"]
                    .as_str()
                    .unwrap()
                    .contains("42")
            );
            assert_eq!(h.a11y("radial-point-1-3").unwrap()["value"], "Sem dado");
            assert_eq!(h.a11y("radial-point-0-0").unwrap()["role"], "list-item");
            let plot = h.find("radial-plot").unwrap().rect;
            assert!(plot.x >= 0. && plot.x + plot.w <= 240.5);
            assert!((plot.w - plot.h).abs() <= 1.);
        }
    }
}

#[test]
fn radial_outside_and_invalid_domains_preserve_values_without_false_plot() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = Theme::new(cx.system_dark, Accent::Blue);
            let data = [ChartSeries::new("a", "A", vec![ChartPoint::new("x", 20.)])];
            col()
                .child(RadialChart::new("outside", "Outside", &["A"], [0., 10.], &data).build(&t))
                .child(
                    RadialChart::new("invalid", "Invalid", &["A"], [1., 1.], &data)
                        .mode(RadialMode::Bar)
                        .build(&t),
                )
                .child(RadialChart::new("empty", "Empty", &[] as &[&str], [0., 10.], &[]).build(&t))
        },
        (320., 1100.),
        false,
    );
    for key in ["outside", "invalid", "empty"] {
        assert!(h.find(&format!("{key}-plot")).is_none());
        assert!(h.find(&format!("{key}-status")).is_some());
    }
    assert!(
        h.a11y("outside-point-0-0").unwrap()["value"]
            .as_str()
            .unwrap()
            .contains("Fora")
    );
}

#[test]
fn radial_blank_axis_label_falls_back_to_numbered_axis() {
    let h = Harness::new(
        (),
        |_, cx| {
            RadialChart::new("radial", "Chart", &[" ", "B"], [0., 10.], &series())
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 1000.),
        false,
    );
    assert_eq!(h.find("radial-axis-0").unwrap().text, "Eixo 1");
    assert!(
        h.a11y("radial-point-0-0").unwrap()["name"]
            .as_str()
            .unwrap()
            .contains("Eixo 1")
    );
}
