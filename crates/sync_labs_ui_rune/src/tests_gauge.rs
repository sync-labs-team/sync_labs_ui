use super::*;
use crate::testing::{Harness, Key};

fn gauge(state: &(f64, f64, Option<f64>), cx: &Ctx) -> Node {
    Gauge::new("g", "Pressure", state.0, state.1, state.2)
        .build(&Theme::new(cx.system_dark, Accent::Blue))
}

#[test]
fn gauge_passive_actual_value_range_and_needle() {
    for dark in [false, true] {
        let mut h = Harness::new((-20., 80., Some(0.)), gauge, (180., 400.), dark);
        let root = h.a11y("g").unwrap();
        assert_eq!(root["role"], "group");
        assert_eq!(root["name"], "Pressure");
        assert_eq!(root["value"], "0");
        assert_eq!(root["range"], serde_json::json!([0., -20., 80., null]));
        assert_eq!(h.find("g-min").unwrap().text, "-20");
        assert_eq!(h.find("g-max").unwrap().text, "80");
        assert_eq!(h.find("g-value").unwrap().text, "0");
        assert!(h.find("g-needle").is_some());
        assert!(h.find("g-status").is_none());
        assert!(h.a11y("g-needle").is_none());
        for key in ["g-plot", "g-min", "g-max", "g-value"] {
            let r = h.find(key).unwrap().rect;
            assert!(r.x >= 0. && r.x + r.w <= 180.5);
        }
        h.key(Key::Tab);
        h.frame(0.);
        assert!(!h.find("g").unwrap().focused);
    }
}

#[test]
fn gauge_missing_out_of_range_and_invalid_bounds_have_no_needle_or_fake_numeric_range() {
    for (min, max, value, text, status) in [
        (0., 100., None, "Sem dado", None),
        (0., 100., Some(f64::NAN), "Sem dado", None),
        (0., 100., Some(f64::INFINITY), "Sem dado", None),
        (0., 100., Some(-1.), "-1", Some("Fora do intervalo")),
        (0., 100., Some(101.), "101", Some("Fora do intervalo")),
        (100., 0., Some(50.), "50", Some("Intervalo inválido")),
        (0., 0., Some(0.), "0", Some("Intervalo inválido")),
        (f64::NAN, 100., Some(50.), "50", Some("Intervalo inválido")),
        (
            0.,
            f64::INFINITY,
            Some(50.),
            "50",
            Some("Intervalo inválido"),
        ),
    ] {
        let h = Harness::new((min, max, value), gauge, (180., 400.), false);
        assert_eq!(h.find("g-value").unwrap().text, text);
        assert!(h.find("g-needle").is_none());
        let ax = h.a11y("g").unwrap();
        assert!(ax["range"].is_null());
        assert!(ax["value"].as_str().unwrap().contains(text));
        if let Some(status) = status {
            assert_eq!(h.find("g-status").unwrap().text, status);
            assert!(ax["value"].as_str().unwrap().contains(status));
        } else {
            assert!(h.find("g-status").is_none());
        }
    }
}

#[test]
fn gauge_extreme_signed_bounds_and_endpoints_remain_finite() {
    for value in [-f64::MAX, 0., f64::MAX] {
        let h = Harness::new(
            (-f64::MAX, f64::MAX, Some(value)),
            gauge,
            (180., 500.),
            true,
        );
        assert!(h.find("g-needle").is_some());
        assert!(h.find("g-status").is_none());
        assert_eq!(
            h.a11y("g").unwrap()["range"],
            serde_json::json!([value, -f64::MAX, f64::MAX, null])
        );
        for key in ["g-min", "g-max", "g-value"] {
            let rect = h.find(key).unwrap().rect;
            assert!(rect.x >= 0. && rect.x + rect.w <= 180.5);
        }
    }
}
