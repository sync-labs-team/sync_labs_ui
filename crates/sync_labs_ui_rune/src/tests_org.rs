use super::*;
use crate::testing::Harness;
use crate::theme::colour;

fn eq(a: f32, b: f32) {
    assert!((a - b).abs() < 0.01, "{a} != {b}");
}

fn strokes(s: &rune::Shape) -> Vec<(Vec<[f32; 2]>, f32, rune::Color)> {
    s.ops
        .iter()
        .filter_map(|op| match op {
            rune::shape::Op::Stroke {
                points,
                width,
                color,
                ..
            } => Some((points.clone(), *width, *color)),
            _ => None,
        })
        .collect()
}

// ---- OrgConnector ----

struct Org {
    alfa: bool,
    beta: bool,
}
fn org_view(s: &Org, cx: &Ctx) -> Node {
    let t = Theme::new(cx.system_dark, Accent::Blue);
    let a = avatar_color(&t, "alfa");
    let from = [640., 90.];
    layers()
        .key("area")
        .w(1280.)
        .h(300.)
        .child(OrgConnector::new("ln-alfa", from, [168., 200.], s.alfa.then_some(a)).build(&t))
        .child(OrgConnector::new("ln-beta", from, [640., 200.], s.beta.then_some(a)).build(&t))
}
fn org(alfa: bool, beta: bool) -> Harness<Org> {
    Harness::new(Org { alfa, beta }, org_view, (1280., 300.), false)
}

#[test]
fn org_connector_loops_only_while_working() {
    let mut h = org(true, false);
    h.frame(0.1);
    assert!(h.find("ln-alfa-0").is_some() && h.find("ln-alfa-13").is_some());
    assert!(
        (0..14).any(|k| h.find(&format!("ln-alfa-{k}")).unwrap().moving),
        "the dashes run"
    );
    assert!(h.find("ln-beta-line").is_some() && h.find("ln-beta-0").is_none());
    assert!(!h.find("ln-beta-line").unwrap().moving);
    // One copy lit at a time, a later one a moment on.
    let lit = |h: &Harness<Org>| {
        (0..14)
            .filter(|k| h.find(&format!("ln-alfa-{k}")).unwrap().opacity > 0.5)
            .collect::<Vec<_>>()
    };
    let a = lit(&h);
    assert_eq!(a.len(), 1, "{a:?}");
    h.frame(0.3);
    let b = lit(&h);
    assert_eq!(b.len(), 1);
    assert_ne!(a, b, "the lit copy moves on");
    // Stops working: the line is solid again, nothing runs.
    h.update(|s, _| s.alfa = false);
    h.frame(0.);
    assert!(h.find("ln-alfa-0").is_none() && h.find("ln-alfa-line").is_some());
    assert!(!h.find("ln-alfa-line").unwrap().moving);
}

#[test]
fn org_connector_still_under_reduced_motion() {
    let mut h = org(true, true);
    h.reduced_motion(true);
    h.frame(0.);
    h.frame(0.7);
    for k in 0..14 {
        let c = h.find(&format!("ln-beta-{k}")).unwrap();
        assert!(!c.moving, "copy {k} still");
        assert!(
            (c.opacity - if k == 0 { 1. } else { 0. }).abs() < 0.01,
            "copy {k}"
        );
    }
}

#[test]
fn org_connector_shape_ends_and_colours() {
    let h = org(false, false);
    let from: [f32; 2] = [640., 90.];
    for (key, to) in [("ln-alfa", [168f32, 200.]), ("ln-beta", [640., 200.])] {
        let r = h.find(key).unwrap().rect;
        // The canvas covers both ends, 2 out.
        assert!(
            r.x <= to[0].min(from[0]) - 1. && r.x + r.w >= to[0].max(from[0]) + 1.,
            "{key}: {r:?}"
        );
        eq(r.y, from[1] - 2.);
        eq(r.y + r.h, to[1] + 2.);
    }
    let t = Theme::new(false, Accent::Blue);
    let q = t.tone();
    let local = sync_labs_ui_core::connector::path([10., 2.], [300., 112.]);
    let still = crate::org_connector::shapes(&local, None, q.sep);
    let s = strokes(&still[0]);
    assert_eq!((still.len(), s.len()), (1, 1));
    assert_eq!((s[0].1, s[0].2), (2., colour(q.sep)));
    assert_eq!(s[0].0, local, "solid, end to end");
    let agent = avatar_color(&t, "alfa");
    let busy = crate::org_connector::shapes(&local, Some(agent), q.sep);
    assert_eq!(busy.len(), 14);
    for (k, sh) in busy.iter().enumerate() {
        let d = strokes(sh);
        assert!(d.len() > 10 && d.iter().all(|(_, w, c)| *w == 2. && *c == colour(agent)));
        let want = sync_labs_ui_core::connector::dashes(&local, 6., 8., k as f32);
        assert_eq!(
            d.iter().map(|x| x.0.clone()).collect::<Vec<_>>(),
            want,
            "copy {k} is {k} pt on"
        );
    }
}

#[test]
fn org_connector_malformed_geometry_is_inert_and_finite() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = Theme::new(cx.system_dark, Accent::Blue);
            layers()
                .w(360.)
                .h(220.)
                .child(OrgConnector::new("bad-diagonal", [0., 0.], [f32::NAN, 20.], None).build(&t))
                .child(
                    OrgConnector::new(
                        "bad-aligned",
                        [20., 0.],
                        [20., f32::INFINITY],
                        Some(t.tone().accent),
                    )
                    .build(&t),
                )
                .child(
                    OrgConnector::new("bad-overflow", [25., -f32::MAX], [25., f32::MAX], None)
                        .build(&t),
                )
                .child(
                    OrgConnector::new("bad-budget", [0., 0.], [1e30, 10.], Some(t.tone().accent))
                        .build(&t),
                )
                .child(OrgConnector::new("zero", [50., 50.], [50., 50.], None).build(&t))
        },
        (360., 220.),
        false,
    );
    for id in ["bad-diagonal", "bad-aligned", "bad-overflow", "bad-budget"] {
        let r = h.find(id).unwrap().rect;
        assert!([r.x, r.y, r.w, r.h].iter().all(|v| v.is_finite()));
        assert_eq!((r.w, r.h), (0., 0.));
        assert!(h.find(&format!("{id}-line")).is_none());
        assert!(h.find(&format!("{id}-0")).is_none());
        assert!(h.a11y(id).is_none());
    }
    assert!(h.find("zero-line").is_some());
    assert!(h.a11y("zero-line").is_none());
}
