//! Catalog replay gaps: prove component-specific host callbacks and deterministic host phase.
use super::*;
use crate::testing::{Harness, Key};

fn theme(cx: &Ctx) -> Theme {
    Theme::new(cx.system_dark, Accent::Blue)
}

#[derive(Default)]
struct Members {
    expanded: bool,
    calls: u32,
}
fn members_view(s: &Members, cx: &Ctx) -> Node {
    let members = [
        AvatarMember::new("a", "Ana", AvatarKind::Person),
        AvatarMember::new("b", "Bia", AvatarKind::Person),
        AvatarMember::new("c", "Cris", AvatarKind::Person),
    ];
    AvatarGroup::new("team", &members)
        .max_visible(2)
        .expanded(s.expanded)
        .on_members(|s: &mut Members, _| {
            s.calls += 1;
            s.expanded = !s.expanded;
        })
        .build(&theme(cx))
}
#[test]
fn h_47_avatar_group_members_pointer_and_keyboard_expand_host_state() {
    let mut h = Harness::new(Members::default(), members_view, (360., 260.), false);
    let collapsed = h.a11y("team-members").unwrap();
    assert_eq!(collapsed["role"], "button");
    assert_eq!(collapsed["name"], "Ver membros");
    assert!(
        collapsed["states"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s == "collapsed")
    );
    assert_eq!(h.find("team-more").unwrap().text, "+1");
    h.press("team-members");
    assert_eq!(h.state().calls, 1);
    assert!(h.state().expanded);
    assert!(
        h.a11y("team-members").unwrap()["states"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s == "expanded")
    );
    assert!(h.all().iter().any(|e| e.text == "Cris"));
    let mut keyboard = Harness::new(Members::default(), members_view, (360., 260.), true);
    keyboard.key(Key::Tab);
    keyboard.frame(0.);
    assert!(keyboard.find("team-members").unwrap().focused);
    keyboard.key(Key::Enter);
    keyboard.frame(0.);
    assert_eq!(keyboard.state().calls, 1);
    assert!(keyboard.state().expanded);
    keyboard.key(Key::Space);
    keyboard.frame(0.);
    assert_eq!(keyboard.state().calls, 2);
    assert!(!keyboard.state().expanded);
}

struct EmptyAction {
    show: bool,
    calls: u32,
}
fn empty_action_view(s: &EmptyAction, cx: &Ctx) -> Node {
    let t = theme(cx);
    let mut empty = EmptyState::new("empty", "Sem resultados").description("Tente novamente");
    if s.show {
        empty = empty.action(
            Button::row("retry", "Tentar novamente")
                .on_press(|s: &mut EmptyAction, _| s.calls += 1)
                .build(&t),
        );
    }
    empty.build(&t)
}
#[test]
fn h_49_empty_state_supplied_action_keeps_identity_and_callback() {
    let mut h = Harness::new(
        EmptyAction {
            show: true,
            calls: 0,
        },
        empty_action_view,
        (360., 260.),
        false,
    );
    assert_eq!(h.a11y("empty").unwrap()["role"], "status");
    let action = h.a11y("retry").unwrap();
    assert_eq!(action["role"], "button");
    assert_eq!(action["name"], "Tentar novamente");
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("retry").unwrap().focused);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().calls, 1);
    h.press("retry");
    assert_eq!(h.state().calls, 2);
    h.update(|s, _| s.show = false);
    h.frame(0.);
    h.frame(1.);
    assert!(h.find("retry").is_none());
    assert!(h.a11y("retry").is_none());
    assert_eq!(h.state().calls, 2);
}

#[derive(Clone, Copy)]
enum ChartKind {
    Line,
    Area,
    Funnel,
    Sparkline,
    Donut,
}
struct ChartSelection {
    kind: ChartKind,
    selected: Option<(usize, usize)>,
    calls: Vec<(usize, usize)>,
}
fn record_pick(s: &mut ChartSelection, series: usize, point: usize, _: &mut Tx<'_>) {
    s.calls.push((series, point));
    s.selected = Some((series, point));
}
fn chart_view(s: &ChartSelection, cx: &Ctx) -> Node {
    let t = theme(cx);
    let points = [
        ChartPoint::new("A", 10.),
        ChartPoint::missing("B"),
        ChartPoint::new("C", 0.),
    ];
    let series = [ChartSeries::new("series", "Observações", points.to_vec())];
    match s.kind {
        ChartKind::Line | ChartKind::Area => LineChart::new("chart", "Sample", &series)
            .area(matches!(s.kind, ChartKind::Area))
            .selected(s.selected)
            .on_pick(record_pick)
            .build(&t),
        ChartKind::Funnel => FunnelChart::new("chart", "Sample", &points)
            .denominator(10.)
            .selected(s.selected)
            .on_pick(record_pick)
            .build(&t),
        ChartKind::Sparkline => Sparkline::new("chart", "Sample", &points)
            .selected(s.selected)
            .on_pick(record_pick)
            .build(&t),
        ChartKind::Donut => DonutChart::new("chart", "Sample", &points)
            .selected(s.selected)
            .on_pick(record_pick)
            .build(&t),
    }
}
fn chart_harness(kind: ChartKind) -> Harness<ChartSelection> {
    Harness::new(
        ChartSelection {
            kind,
            selected: None,
            calls: vec![],
        },
        chart_view,
        (400., 760.),
        false,
    )
}
fn assert_chart_own_pick(kind: ChartKind) {
    let mut h = chart_harness(kind);
    let first = "chart-point-0-0";
    let zero = "chart-point-0-2";
    assert_eq!(h.a11y(first).unwrap()["role"], "button");
    assert!(h.find(first).unwrap().label.contains('A'));
    assert_eq!(h.a11y(zero).unwrap()["role"], "button");
    assert!(h.find(zero).unwrap().label.contains('C'));
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find(first).unwrap().focused);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().calls, [(0, 0)]);
    assert_eq!(h.state().selected, Some((0, 0)));
    assert!(h.inspect(first).unwrap().item_selected);
    h.press(zero);
    assert_eq!(h.state().calls, [(0, 0), (0, 2)]);
    assert_eq!(h.state().selected, Some((0, 2)));
    assert!(h.inspect(zero).unwrap().item_selected);
    assert!(!h.inspect(first).unwrap().item_selected);
    let mut space = chart_harness(kind);
    space.key(Key::Tab);
    space.frame(0.);
    assert!(space.find(first).unwrap().focused);
    space.key(Key::Space);
    space.frame(0.);
    assert_eq!(space.state().calls, [(0, 0)]);
}
#[test]
fn h_71_line_and_area_own_pick() {
    assert_chart_own_pick(ChartKind::Line);
    assert_chart_own_pick(ChartKind::Area);
}
#[test]
fn h_72_funnel_own_pick() {
    assert_chart_own_pick(ChartKind::Funnel);
}
#[test]
fn h_73_sparkline_own_pick() {
    assert_chart_own_pick(ChartKind::Sparkline);
}
#[test]
fn h_74_donut_own_pick() {
    assert_chart_own_pick(ChartKind::Donut);
}

fn skeleton_view(phase: &f32, cx: &Ctx) -> Node {
    Skeleton::new("skeleton", "Carregando")
        .size(160., 16.)
        .phase(*phase)
        .reduced_motion(cx.reduced_motion)
        .build(&theme(cx))
}
fn highlight_x(h: &Harness<f32>) -> Option<f32> {
    let shape = h.find("skeleton-shape").unwrap();
    h.all()
        .into_iter()
        .find(|e| {
            e.path != shape.path
                && e.path.starts_with(&shape.path)
                && (e.rect.w - 64.).abs() < 0.5
                && (e.rect.h - 16.).abs() < 0.5
        })
        .map(|e| e.rect.x)
}
#[test]
fn h_50_skeleton_host_phase_changes_geometry_reduced_removes_highlight() {
    let mut h = Harness::new(0.25, skeleton_view, (360., 200.), false);
    let a = highlight_x(&h).expect("decorative moving highlight");
    h.update(|s, _| *s = 0.75);
    // The runtime interpolates geometry; settle before inspecting the new pose.
    h.frame(1.);
    let b = highlight_x(&h).expect("decorative moved highlight");
    assert!(
        ((b - a) - 112.).abs() < 1.,
        "expected 0.5 × (160+64): {a}→{b}"
    );
    let status = h.a11y("skeleton").unwrap();
    assert_eq!(status["role"], "status");
    assert!(status["range"].is_null());
    h.reduced_motion(true);
    // Harness::all includes exiting nodes, so inspect after removal settles.
    h.frame(1.);
    assert!(highlight_x(&h).is_none());
    h.update(|s, _| *s = 0.5);
    h.frame(1.);
    assert!(highlight_x(&h).is_none());
    assert_eq!(h.a11y("skeleton").unwrap()["role"], "status");
}
