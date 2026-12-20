use super::*;
use crate::testing::{Harness, Key};

fn samples() -> Vec<ScatterPoint> {
    vec![
        ScatterPoint::new("Same", -2., 5.),
        ScatterPoint::new("Same", 4., -3.),
        ScatterPoint {
            label: "Partial x".into(),
            x: Some(1000.),
            y: None,
        },
        ScatterPoint {
            label: "Partial y".into(),
            x: None,
            y: Some(1000.),
        },
        ScatterPoint::new("Invalid", f64::NAN, 8.),
    ]
}

fn scatter(selected: &Option<(usize, usize)>, cx: &Ctx) -> Node {
    ScatterChart::new("scatter", "Observations", "Distance", "Time", &samples())
        .selected(*selected)
        .on_pick(|s: &mut Option<(usize, usize)>, series, point, _| *s = Some((series, point)))
        .build(&Theme::new(cx.system_dark, Accent::Blue))
}

#[test]
fn scatter_axes_use_only_paired_finite_values_and_preserve_original_indices() {
    for dark in [false, true] {
        let mut h = Harness::new(None, scatter, (240., 850.), dark);
        assert_eq!(
            h.find("scatter-summary").unwrap().text,
            "2 de 5 pontos válidos"
        );
        assert_eq!(h.find("scatter-x-label").unwrap().text, "Distance");
        assert_eq!(h.find("scatter-y-label").unwrap().text, "Time");
        assert_eq!(h.find("scatter-x-tick-0").unwrap().text, "-2");
        assert_eq!(h.find("scatter-x-tick-2").unwrap().text, "4");
        assert_eq!(h.find("scatter-y-tick-0").unwrap().text, "5");
        assert_eq!(h.find("scatter-y-tick-2").unwrap().text, "-3");
        assert!(h.find("scatter-plot").is_some());
        for (i, value) in [
            "Distance: -2; Time: 5",
            "Distance: 4; Time: -3",
            "Distance: 1000; Time: Sem dado",
            "Distance: Sem dado; Time: 1000",
            "Distance: Sem dado; Time: 8",
        ]
        .iter()
        .enumerate()
        {
            assert_eq!(
                h.a11y(&format!("scatter-point-0-{i}")).unwrap()["value"],
                *value
            );
        }
        h.key(Key::Tab);
        h.frame(0.);
        assert!(h.find("scatter-point-0-0").unwrap().focused);
        h.key(Key::Space);
        h.frame(0.);
        assert_eq!(*h.state(), Some((0, 0)));
        assert!(h.find("scatter-selected-mark").is_some());
        h.press("scatter-point-0-1");
        assert_eq!(*h.state(), Some((0, 1)));
        h.press("scatter-point-0-2");
        assert_eq!(*h.state(), Some((0, 2)));
        assert!(h.find("scatter-selected-mark").is_none());
        for key in [
            "scatter-plot",
            "scatter-x-label",
            "scatter-y-label",
            "scatter-point-0-4",
        ] {
            let rect = h.find(key).unwrap().rect;
            assert!(rect.x >= 0. && rect.x + rect.w <= 240.5);
        }
    }
}

#[test]
fn scatter_constant_extreme_and_empty_domains_are_distinct() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = Theme::new(cx.system_dark, Accent::Blue);
            col()
                .child(
                    ScatterChart::new(
                        "constant",
                        "Constant",
                        "X",
                        "Y",
                        &[ScatterPoint::new("A", 2., 0.)],
                    )
                    .build(&t),
                )
                .child(
                    ScatterChart::new(
                        "extreme",
                        "Extreme",
                        "X",
                        "Y",
                        &[
                            ScatterPoint::new("A", -f64::MAX, f64::MAX),
                            ScatterPoint::new("B", f64::MAX, -f64::MAX),
                        ],
                    )
                    .build(&t),
                )
                .child(
                    ScatterChart::new("empty", "Empty", "X", "Y", &[ScatterPoint::missing("Gap")])
                        .build(&t),
                )
        },
        (180., 1400.),
        false,
    );
    assert_eq!(h.find("constant-x-tick-1").unwrap().text, "2");
    assert_eq!(h.find("constant-y-tick-1").unwrap().text, "0");
    assert!(h.find("extreme-plot").is_some());
    assert_eq!(h.find("extreme-x-tick-1").unwrap().text, "0");
    assert_eq!(h.find("extreme-y-tick-1").unwrap().text, "0");
    assert!(h.find("empty-empty").is_some());
    assert!(h.find("empty-plot").is_none());
    assert_eq!(
        h.a11y("empty-point-0-0").unwrap()["value"],
        "X: Sem dado; Y: Sem dado"
    );
}

#[test]
fn scatter_markers_keep_circular_bounds_in_wide_and_narrow_plots() {
    for width in [240., 1280.] {
        let mut h = Harness::new(None, scatter, (width, 850.), false);
        let plot = h.find("scatter-plot").unwrap().rect;
        let a = h.find("scatter-dot-0").unwrap().rect;
        let b = h.find("scatter-dot-1").unwrap().rect;
        assert_eq!((a.w, a.h), (9., 9.));
        assert_eq!((b.w, b.h), (9., 9.));
        assert!((a.x + 4.5 - plot.x - plot.w * 8. / 320.).abs() < 1.);
        assert!((b.x + 4.5 - plot.x - plot.w * 312. / 320.).abs() < 1.);
        assert!((a.y + 4.5 - plot.y - 8.).abs() < 1.);
        assert!((b.y + 4.5 - plot.y - 152.).abs() < 1.);
        h.press("scatter-point-0-1");
        let mark = h.find("scatter-selected-mark").unwrap().rect;
        assert_eq!((mark.w, mark.h), (13., 13.));
        assert!((mark.x + 6.5 - b.x - 4.5).abs() < 1.);
        assert!((mark.y + 6.5 - b.y - 4.5).abs() < 1.);
    }
}
