//! The org chart's line: from the middle of a box's bottom edge to the middle of its child's top
//! edge, as an S curve (org-connector 1), and the dashes a working line runs.

// A connector is drawn in logical UI points. This bound covers the 8192-point
// span of the graph viewport's accepted coordinates with room for curvature,
// while keeping generated paths/dashes bounded before allocation.
const MAX_REACH: f32 = 16_384.;
const MAX_POINTS: usize = 4_097;
const MAX_DASHES: usize = 4_096;
/// The cubic Bézier of the S curve, `[from, c1, c2, to]`: both control points at the height
/// halfway down, over their own end (the accepted `C x1 ym, x2 ym`).
pub fn s_curve(from: [f32; 2], to: [f32; 2]) -> [[f32; 2]; 4] {
    let ym = (from[1] + to[1]) / 2.;
    [from, [from[0], ym], [to[0], ym], to]
}

/// The line as a polyline: a straight segment when the ends are within 1 point across,
/// the S curve sampled every few points otherwise. Starts at `from` and ends at `to`.
/// Unsupported geometry above 16,384 logical points of reach yields an empty path.
pub fn path(from: [f32; 2], to: [f32; 2]) -> Vec<[f32; 2]> {
    if from.into_iter().chain(to).any(|v| !v.is_finite()) {
        return Vec::new();
    }
    let direct = dist(from, to);
    if !direct.is_finite() || direct > MAX_REACH {
        return Vec::new();
    }
    if (to[0] - from[0]).abs() < 1. {
        return vec![from, to];
    }
    let [a, b, c, d] = s_curve(from, to);
    // About one sample every 4 points of the control polygon: smooth at 2x, few points.
    let reach = dist(a, b) + dist(b, c) + dist(c, d);
    // Infinite or NaN reach (also from finite extremes that overflow f32): `n` would saturate at
    // usize::MAX and the collect below would try to allocate it.
    if !reach.is_finite() || reach > MAX_REACH {
        return Vec::new();
    }
    let n = ((reach / 4.).ceil() as usize).max(8);
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let u = 1. - t;
            let (k0, k1, k2, k3) = (u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t);
            [
                k0 * a[0] + k1 * b[0] + k2 * c[0] + k3 * d[0],
                k0 * a[1] + k1 * b[1] + k2 * c[1] + k3 * d[1],
            ]
        })
        .collect()
}

fn dist(a: [f32; 2], b: [f32; 2]) -> f32 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// The pieces of `points` a dash pattern draws: `on` long, `off` apart, starting `phase` points
/// along (a larger phase moves the dashes forward, from the first point to the last).
/// Input paths over 4,097 points or 16,384 logical points of length, and patterns
/// requiring more than 4,096 base dash intervals, yield no dashes. One partial piece at
/// the edge can produce at most 4,097 pieces. Gaps must be nonnegative.
pub fn dashes(points: &[[f32; 2]], on: f32, off: f32, phase: f32) -> Vec<Vec<[f32; 2]>> {
    let period = on + off;
    if points.len() < 2
        || points.len() > MAX_POINTS
        || !on.is_finite()
        || !off.is_finite()
        || !phase.is_finite()
        || !period.is_finite()
        || off < 0.
        || on <= 0.
        || period <= 0.
        || points.iter().flatten().any(|v| !v.is_finite())
    {
        return Vec::new();
    }
    let at = |s: f32| -> [f32; 2] {
        let mut left = s;
        for w in points.windows(2) {
            let l = dist(w[0], w[1]);
            if left <= l {
                let lerp = |a: f32, b: f32| {
                    if l > 0. {
                        (f64::from(a)
                            + (f64::from(b) - f64::from(a)) * (f64::from(left) / f64::from(l)))
                            as f32
                    } else {
                        a
                    }
                };
                return [lerp(w[0][0], w[1][0]), lerp(w[0][1], w[1][1])];
            }
            left -= l;
        }
        points[points.len() - 1]
    };
    // Cumulative length at each point, to keep the bends inside a dash.
    let mut acc = vec![0.];
    for w in points.windows(2) {
        acc.push(acc[acc.len() - 1] + dist(w[0], w[1]));
    }
    let total = acc[acc.len() - 1];
    if !total.is_finite() || total > MAX_REACH {
        return Vec::new();
    }
    let intervals = (total / period).ceil();
    if !intervals.is_finite() || intervals > MAX_DASHES as f32 {
        return Vec::new();
    }
    let mut out = Vec::new();
    // The dash that starts `phase` along; the one before may still show its tail at the start.
    let first = phase.rem_euclid(period) - period;
    // Multiplied, not summed, so long lines keep whole-point dash ends.
    for start in (0..=intervals as usize + 1)
        .map(|k| first + k as f32 * period)
        .take_while(|&s| s < total)
    {
        let (a, b) = (start.max(0.), (start + on).min(total));
        if b > a {
            let mut piece = vec![at(a)];
            piece.extend(
                acc.iter()
                    .zip(points)
                    .filter(|&(&s, _)| s > a && s < b)
                    .map(|(_, &p)| p),
            );
            piece.push(at(b));
            out.push(piece);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{MAX_DASHES, MAX_POINTS, dashes, path, s_curve};

    fn len(p: &[[f32; 2]]) -> f32 {
        p.windows(2)
            .map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]))
            .sum()
    }
    fn near(a: [f32; 2], b: [f32; 2]) -> bool {
        (a[0] - b[0]).abs() <= 1. && (a[1] - b[1]).abs() <= 1.
    }

    /// The accepted layout (org-connector 1): useful width less 2·8, box 25% (at least 168),
    /// parent centred at 30, children at 200, three across.
    fn boxes(width: f32) -> ([f32; 2], Vec<[f32; 2]>) {
        let u = width - 16.;
        let b = (u * 0.25).max(168.).round();
        let lefts = [8., 8. + ((u - b) / 2.).round(), 8. + u - b];
        let h = 60.;
        let parent = [lefts[1] + b / 2., 30. + h];
        (parent, lefts.iter().map(|l| [l + b / 2., 200.]).collect())
    }

    #[test]
    fn connector_ends_at_box_midpoints() {
        for width in [1280., 1920.] {
            let (from, kids) = boxes(width);
            for to in kids {
                let p = path(from, to);
                assert!(p.len() >= 2, "{width}: {p:?}");
                assert!(
                    near(p[0], from) && near(*p.last().unwrap(), to),
                    "{width}: {p:?}"
                );
                let [a, c1, c2, z] = s_curve(from, to);
                let ym = (from[1] + to[1]) / 2.;
                assert_eq!((a, z), (from, to));
                assert_eq!((c1, c2), ([from[0], ym], [to[0], ym]));
                // A curve crosses the middle height half way along (the middle child is straight).
                if p.len() > 2 {
                    let mid = p[p.len() / 2];
                    assert!((mid[1] - ym).abs() < 12., "{mid:?}");
                }
                assert!(
                    p.windows(2).all(|w| w[1][1] >= w[0][1] - 0.01),
                    "always down"
                );
            }
        }
    }

    #[test]
    fn connector_is_straight_when_aligned() {
        let p = path([100., 90.], [100.5, 200.]);
        assert_eq!(p, vec![[100., 90.], [100.5, 200.]]);
    }

    #[test]
    fn dashes_6_8_shift_with_phase() {
        let line = [[0., 0.], [0., 100.]];
        let d = dashes(&line, 6., 8., 0.);
        assert_eq!(d.len(), 8, "{d:?}"); // 0-6, 14-20, …, 98-100
        assert_eq!(d[0], vec![[0., 0.], [0., 6.]]);
        assert_eq!(d[1], vec![[0., 14.], [0., 20.]]);
        assert!(d.iter().take(7).all(|s| (len(s) - 6.).abs() < 1e-3));
        // One point of phase moves every dash one point on, toward the last point.
        let e = dashes(&line, 6., 8., 1.);
        assert_eq!(e[0], vec![[0., 1.], [0., 7.]]);
        assert_eq!(e[1], vec![[0., 15.], [0., 21.]]);
        // The dash before shows its tail at the start.
        assert_eq!(dashes(&line, 6., 8., 10.)[0], vec![[0., 0.], [0., 2.]]);
        // A full period of phase is the same pattern; dashes follow the bends of a polyline.
        assert_eq!(dashes(&line, 6., 8., 14.), d);
        let bent = dashes(&[[0., 0.], [0., 4.], [4., 4.]], 6., 8., 0.);
        assert_eq!(bent[0], vec![[0., 0.], [0., 4.], [2., 4.]]);
    }

    #[test]
    fn path_ends_are_exact_and_samples_are_dense() {
        for (from, to) in [([10., 5.], [300., 112.]), ([300., 5.], [10., 112.])] {
            let p = path(from, to);
            assert_eq!((p[0], *p.last().unwrap()), (from, to), "exact ends");
            assert!(p.len() >= 9, "at least 8 steps: {}", p.len());
            // Smooth enough at 2x: no step longer than the 4 point sampling aim plus slack.
            assert!(p.windows(2).all(|w| len(w) < 8.), "{p:?}");
        }
    }

    #[test]
    fn path_of_non_finite_input_is_empty() {
        for bad in [f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
            assert!(path([0., 0.], [bad, 10.]).is_empty());
            assert!(path([0., bad], [300., 10.]).is_empty());
        }
        // Finite ends whose control polygon overflows f32.
        assert!(path([-3e38, 0.], [3e38, 10.]).is_empty());
    }

    #[test]
    fn s_curve_is_point_symmetric_about_its_middle() {
        let (from, to) = ([10., 20.], [90., 140.]);
        let [a, b, c, d] = s_curve(from, to);
        // Bezier at t = 1/2.
        let mid = |i: usize| (a[i] + 3. * b[i] + 3. * c[i] + d[i]) / 8.;
        assert_eq!([mid(0), mid(1)], [50., 80.]);
        // Dropping the other way mirrors the controls.
        let [_, b2, c2, _] = s_curve(to, from);
        assert_eq!((b2, c2), ([90., 80.], [10., 80.]));
    }

    #[test]
    fn dashes_ignores_degenerate_input_and_keeps_the_covered_length() {
        let line = [[0., 0.], [0., 100.]];
        assert!(dashes(&[], 6., 8., 0.).is_empty());
        assert!(dashes(&line[..1], 6., 8., 0.).is_empty());
        assert!(dashes(&line, 0., 8., 0.).is_empty(), "no dash, no drawing");
        assert!(dashes(&line, 0., 0., 0.).is_empty(), "no period");
        // Seven whole dashes of 6 and a tail of 2: 44 of the 100 points.
        let covered: f32 = dashes(&line, 6., 8., 0.).iter().map(|d| len(d)).sum();
        assert!((covered - 44.).abs() < 1e-3, "{covered}");
        // A negative phase wraps: -4 is 10 modulo the 14 period.
        assert_eq!(dashes(&line, 6., 8., -4.), dashes(&line, 6., 8., 10.));
        // A zero-length segment gives no NaN.
        let flat = dashes(&[[3., 3.], [3., 3.], [3., 13.]], 6., 8., 0.);
        assert!(
            flat.iter().flatten().flatten().all(|v| v.is_finite()),
            "{flat:?}"
        );
    }

    #[test]
    fn aligned_connector_rejects_nonfinite_endpoints_before_fast_path() {
        for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(path([5., value], [5., 30.]).is_empty());
            assert!(path([5., 30.], [5., value]).is_empty());
        }
        assert_eq!(path([5., 5.], [5., 5.]), vec![[5., 5.], [5., 5.]]);
        assert!(path([5., -f32::MAX], [5., f32::MAX]).is_empty());
    }

    #[test]
    fn dashes_reject_nonfinite_parameters_coordinates_and_total() {
        let line = [[0., 0.], [0., 100.]];
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(dashes(&line, bad, 8., 0.).is_empty());
            assert!(dashes(&line, 6., bad, 0.).is_empty());
            assert!(dashes(&line, 6., 8., bad).is_empty());
            assert!(dashes(&[[0., 0.], [0., bad]], 6., 8., 0.).is_empty());
        }
        assert!(dashes(&[[-f32::MAX, 0.], [f32::MAX, 0.]], 6., 8., 0.).is_empty());
        assert!(dashes(&line, f32::MAX, f32::MAX, 0.).is_empty());
    }

    #[test]
    fn unsupported_astronomical_connector_paths_fail_closed() {
        assert!(path([0., 0.], [1e30, 10.]).is_empty());
        assert!(path([0., 0.], [0., 1e30]).is_empty());
    }

    #[test]
    fn unsupported_astronomical_dash_geometry_fails_closed() {
        let large = [[0., 0.], [1e20, 1e20]];
        assert!(dashes(&large, 8e19, 8e19, 0.).is_empty());
    }

    #[test]
    fn pathological_dash_count_is_rejected_and_supported_limits_still_draw() {
        let short = [[0., 0.], [0., 100.]];
        assert!(dashes(&short, 1e-30, 1e-30, 0.).is_empty());
        assert!(dashes(&short, 8., -1., 0.).is_empty());
        let normal = path([0., 0.], [4096., 4096.]);
        assert!(normal.len() >= 1024 && normal.len() <= MAX_POINTS);
        let pieces = dashes(&normal, 6., 8., 0.);
        assert!(!pieces.is_empty() && pieces.len() <= MAX_DASHES);
        assert!(pieces.iter().flatten().flatten().all(|v| v.is_finite()));
    }
}
