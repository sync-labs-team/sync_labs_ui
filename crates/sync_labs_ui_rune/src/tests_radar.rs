use super::*;
use crate::testing::{Harness, Key};

fn series() -> Vec<ChartSeries> {
    vec![
        ChartSeries::new(
            "complete",
            "First",
            vec![
                ChartPoint::new("ignored", -10.),
                ChartPoint::new("ignored", 0.),
                ChartPoint::new("ignored", 10.),
                ChartPoint::new("ignored", 5.),
            ],
        ),
        ChartSeries::new(
            "partial",
            "Second",
            vec![
                ChartPoint::new("ignored", 10.),
                ChartPoint::missing("ignored"),
                ChartPoint::new("ignored", 20.),
            ],
        ),
    ]
}

fn radar(selected: &Option<(usize, usize)>, cx: &Ctx) -> Node {
    RadarChart::new(
        "radar",
        "Comparison",
        &["Speed", "Quality", "Speed", "Cost"],
        [-10., 10.],
        &series(),
    )
    .selected(*selected)
    .on_pick(|s: &mut Option<(usize, usize)>, series, point, _| *s = Some((series, point)))
    .build(&Theme::new(cx.system_dark, Accent::Blue))
}

#[test]
fn radar_preserves_host_axes_series_indices_and_missing_observations() {
    for dark in [false, true] {
        let mut h = Harness::new(None, radar, (240., 1200.), dark);
        assert!(h.find("radar-plot").is_some());
        assert_eq!(h.find("radar-axis-0").unwrap().text, "Speed");
        assert_eq!(h.find("radar-axis-2").unwrap().text, "Speed");
        assert_eq!(h.a11y("radar-point-0-1").unwrap()["value"], "0");
        assert_eq!(h.a11y("radar-point-1-1").unwrap()["value"], "Sem dado");
        let outside = h.a11y("radar-point-1-2").unwrap()["value"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(outside.contains("20") && outside.contains("Fora"));
        assert_eq!(h.a11y("radar-point-1-3").unwrap()["value"], "Sem dado");
        h.key(Key::Tab);
        h.frame(0.);
        assert!(h.find("radar-point-0-0").unwrap().focused);
        h.key(Key::Space);
        h.frame(0.);
        assert_eq!(*h.state(), Some((0, 0)));
        assert!(h.find("radar-selected-mark").is_some());
        h.press("radar-point-1-2");
        assert_eq!(*h.state(), Some((1, 2)));
        assert!(h.find("radar-selected-mark").is_none());
        let plot = h.find("radar-plot").unwrap().rect;
        assert!(plot.x >= 0. && plot.x + plot.w <= 240.5);
        assert!((plot.w - plot.h).abs() <= 1.);
    }
}

#[test]
fn radar_rejects_invalid_ranges_and_insufficient_axes_without_false_plot() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = Theme::new(cx.system_dark, Accent::Blue);
            col()
                .child(
                    RadarChart::new("range", "Range", &["A", "B", "C"], [1., 1.], &series())
                        .build(&t),
                )
                .child(RadarChart::new("axes", "Axes", &["A", "B"], [0., 10.], &series()).build(&t))
                .child(
                    RadarChart::new("empty", "Empty", &["A", "B", "C"], [0., 10.], &[]).build(&t),
                )
        },
        (320., 1800.),
        false,
    );
    for key in ["range", "axes", "empty"] {
        assert!(h.find(&format!("{key}-plot")).is_none());
        assert!(h.find(&format!("{key}-status")).is_some());
    }
    assert_eq!(h.a11y("range-point-0-1").unwrap()["value"], "0");
}

#[test]
fn radar_unmapped_extra_and_synthetic_missing_rows_are_passive() {
    let mut h = Harness::new(
        None,
        |selected, cx| {
            let data = [
                ChartSeries::new(
                    "a",
                    "A",
                    vec![
                        ChartPoint::new("one", 2.),
                        ChartPoint::new("two", 3.),
                        ChartPoint::new("three", 4.),
                        ChartPoint::new("extra", 5.),
                    ],
                ),
                ChartSeries::new("b", "B", vec![ChartPoint::new("one", 4.)]),
            ];
            RadarChart::new("r", "Radar", &["One", "Two", "Three"], [0., 10.], &data)
                .selected(*selected)
                .on_pick(|s: &mut Option<(usize, usize)>, a, b, _| *s = Some((a, b)))
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (320., 1000.),
        false,
    );
    for key in ["r-point-0-3", "r-point-1-1", "r-point-1-2"] {
        assert_eq!(h.a11y(key).unwrap()["role"], "list-item");
        h.press(key);
        assert_eq!(*h.state(), None);
    }
    // The list roves across the four actual mapped host observations only.
    for (i, key) in ["r-point-0-0", "r-point-0-1", "r-point-0-2", "r-point-1-0"]
        .into_iter()
        .enumerate()
    {
        h.key(if i == 0 { Key::Tab } else { Key::Down });
        h.frame(0.);
        assert!(h.find(key).unwrap().focused, "{key}");
    }
    h.key(Key::Space);
    h.frame(0.);
    assert_eq!(*h.state(), Some((1, 0)));
}
