use super::chart::*;
#[test]
fn scale_handles_zero_constant_negative_and_extreme() {
    assert!(Scale::new([None, Some(f64::NAN)], true).is_none());
    let a = Scale::new([Some(-10.), Some(0.), Some(10.)], true).unwrap();
    assert_eq!(a.position(-10.), Some(0.));
    assert_eq!(a.position(0.), Some(0.5));
    assert_eq!(a.position(10.), Some(1.));
    let zero = Scale::new([Some(0.)], true).unwrap();
    assert_eq!(zero.position(0.), Some(0.5));
    let huge = Scale::new([Some(-f64::MAX), Some(f64::MAX)], true).unwrap();
    assert_eq!(huge.position(0.), Some(0.5));
    assert!(huge.position(f64::INFINITY).is_none());
}
#[test]
fn line_runs_preserve_gaps_and_single_sample() {
    let values = [Some(-1.), None, Some(0.), Some(1.)];
    let scale = Scale::new(values, true).unwrap();
    let runs = line_runs(&values, scale);
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0], vec![[0., 1.]]);
    assert_eq!(runs[1][1], [1., 0.]);
    assert_eq!(
        line_runs(&[Some(0.)], Scale::new([Some(0.)], true).unwrap()),
        vec![vec![[0.5, 0.5]]]
    );
}
#[test]
fn pie_and_funnel_zero_missing_and_overflow() {
    assert_eq!(shares(&[Some(0.), None, Some(-1.)]), vec![None, None, None]);
    let p = shares(&[Some(f64::MAX), Some(f64::MAX), Some(0.), None]);
    assert_eq!(p, vec![Some(0.5), Some(0.5), Some(0.), None]);
    assert_eq!(fraction(Some(60.), 100.), Some(0.6));
    assert_eq!(fraction(Some(0.), 100.), Some(0.));
    assert_eq!(fraction(Some(0.), 0.), None);
    assert_eq!(fraction(Some(-1.), 100.), None);
}
#[test]
fn heatmap_mismatch_and_progress_are_finite() {
    let values = [Some(0.), Some(f64::NAN), Some(8.)];
    assert_eq!(cell(&values, 2, 0, 0), Some(0.));
    assert_eq!(cell(&values, 2, 0, 1), None);
    assert_eq!(cell(&values, 2, 1, 1), None);
    assert_eq!(cell(&values, usize::MAX, usize::MAX, 1), None);
    assert_eq!(unit(Some(1.5)), Some(1.));
    assert_eq!(unit(Some(-0.1)), Some(0.));
    assert_eq!(unit(Some(f64::NAN)), None);
}
#[test]
fn nonnegative_heat_domain_rejects_negative_is_monotonic_and_includes_zero() {
    let h = HeatDomain::new([Some(-9.), Some(0.), Some(2.), Some(8.), None]).unwrap();
    assert_eq!(h.max(), 8.);
    assert_eq!(h.position(Some(-1.)), None);
    assert_eq!(h.position(None), None);
    assert_eq!(h.position(Some(0.)), Some(0.));
    assert_eq!(h.position(Some(2.)), Some(0.25));
    assert_eq!(h.position(Some(8.)), Some(1.));
    assert!(HeatDomain::new([Some(-2.), None]).is_none());
    assert_eq!(
        HeatDomain::new([Some(0.)]).unwrap().position(Some(0.)),
        Some(0.)
    );
}
#[test]
fn donut_total_distinguishes_zero_missing_and_overflow_and_ticks_stay_finite() {
    assert_eq!(nonnegative_total([None, Some(-2.)]), Total::Missing);
    assert_eq!(nonnegative_total([Some(0.), None]), Total::Finite(0.));
    assert_eq!(nonnegative_total([Some(2.), Some(3.)]), Total::Finite(5.));
    assert_eq!(
        nonnegative_total([Some(f64::MAX), Some(f64::MAX)]),
        Total::Overflow
    );
    let s = Scale::new([Some(-f64::MAX), Some(f64::MAX)], true).unwrap();
    assert_eq!(s.ticks(), [-f64::MAX, 0., f64::MAX]);
    let s = Scale::new([Some(2.), Some(8.)], true).unwrap();
    assert_eq!(s.ticks(), [0., 4., 8.]);
}

#[test]
fn line_positions_match_runs_for_one_two_and_three_categories() {
    for n in 1..=3 {
        let values = vec![Some(1.); n];
        let scale = Scale::new(values.iter().copied(), true).unwrap();
        let runs = line_runs(&values, scale);
        let positions: Vec<_> = (0..n).map(|i| line_position(i, n)).collect();
        assert_eq!(positions, runs[0].iter().map(|p| p[0]).collect::<Vec<_>>());
        match n {
            1 => assert_eq!(positions, [0.5]),
            2 => assert_eq!(positions, [0., 1.]),
            3 => assert_eq!(positions, [0., 0.5, 1.]),
            _ => unreachable!(),
        }
    }
}

#[test]
fn logarithmic_scale_preserves_units_and_equal_ratios() {
    let values = [Some(1.), Some(10.), Some(100.)];
    let s = Scale::logarithmic(values).unwrap();
    assert_eq!(s.position(1.), Some(0.));
    assert!((s.position(10.).unwrap() - 0.5).abs() < 1e-12);
    assert_eq!(s.position(100.), Some(1.));
    assert_eq!(s.ticks()[0], 1.);
    assert!((s.ticks()[1] - 10.).abs() < 1e-12);
    assert_eq!(s.ticks()[2], 100.);
    assert!((Scale::new(values, false).unwrap().position(10.).unwrap() - 9. / 99.).abs() < 1e-12);
}

#[test]
fn logarithmic_scale_preserves_invalid_gaps_and_extremes() {
    let invalid = [
        None,
        Some(0.),
        Some(-1.),
        Some(f64::NAN),
        Some(f64::INFINITY),
    ];
    assert!(Scale::logarithmic(invalid).is_none());
    let values = [Some(1.), Some(0.), Some(100.)];
    let s = Scale::logarithmic(values).unwrap();
    assert_eq!(line_runs(&values, s), vec![vec![[0., 1.]], vec![[1., 0.]]]);
    for v in invalid.into_iter().flatten() {
        assert_eq!(s.position(v), None);
    }
    assert_eq!(s.position(0.1), Some(0.));
    assert_eq!(s.position(1000.), Some(1.));
    let tiny = f64::from_bits(1);
    let s = Scale::logarithmic([Some(tiny), Some(f64::MAX)]).unwrap();
    let [lo, mid, hi] = s.ticks();
    assert_eq!(lo, tiny);
    assert_eq!(hi, f64::MAX);
    assert!(mid.is_finite() && lo < mid && mid < hi);
    assert!((s.position(mid).unwrap() - 0.5).abs() < 1e-12);
    assert_eq!(
        Scale::logarithmic([Some(10.)]).unwrap().position(10.),
        Some(0.5)
    );
}

#[test]
fn narrow_logarithmic_domains_keep_midpoint_and_order() {
    for lo in [1e-300_f64, 1., 1e300] {
        for factor in [1. + 1e-13, 2. - 1e-12, 2., 2. + 1e-12] {
            let hi = lo * factor;
            let geometric_mid = lo + (hi - lo) / ((hi / lo).sqrt() + 1.);
            let s = Scale::logarithmic([Some(lo), Some(hi)]).unwrap();
            assert_eq!(s.position(lo), Some(0.));
            assert_eq!(s.position(hi), Some(1.));
            assert!(
                (s.position(geometric_mid).unwrap() - 0.5).abs() < 0.01,
                "lo={lo} hi={hi}"
            );
            assert!((s.position(s.ticks()[1]).unwrap() - 0.5).abs() < 0.01);
            assert!((s.ticks()[1] - geometric_mid).abs() / (hi - lo) < 0.01);
            assert!(s.position(lo + (hi - lo) * 0.25) < s.position(geometric_mid));
            assert!(s.position(lo + (hi - lo) * 0.75) > s.position(geometric_mid));
        }
    }
    let lo = f64::from_bits(1);
    let hi = f64::from_bits(2);
    let s = Scale::logarithmic([Some(lo), Some(hi)]).unwrap();
    assert_eq!(s.position(lo), Some(0.));
    assert_eq!(s.position(hi), Some(1.));
    assert!((lo..=hi).contains(&s.ticks()[1]));
}
