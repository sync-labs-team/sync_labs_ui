//! Feasibility gate for horizontal column windowing with the actual pinned Rune layout hook.
//! This fixture uses no DataTable API or production engine changes.
use crate::testing::Harness;
use crate::{Ctx, Node, bridge};
use rune as r;
use std::cell::Cell;
const COUNT: usize = 1000;
const WIDTH: f32 = 80.;
struct Probe {
    width: f32,
    viewport: Option<[f32; 4]>,
    content: Option<[f32; 4]>,
    offset: f32,
    first: usize,
    end: usize,
    layout_reports: usize,
    view_calls: Cell<usize>,
}
impl Probe {
    fn new() -> Self {
        Self {
            width: 320.,
            viewport: None,
            content: None,
            offset: 0.,
            first: 0,
            end: 8,
            layout_reports: 0,
            view_calls: Cell::new(0),
        }
    }
    fn report(&mut self, viewport: bool, rect: [f32; 4]) -> bool {
        self.layout_reports += 1;
        if viewport {
            self.viewport = Some(rect);
        } else {
            self.content = Some(rect);
        }
        let (Some(v), Some(c)) = (self.viewport, self.content) else {
            return false;
        };
        assert!(v[2].is_finite() && v[2] > 0. && c[0].is_finite());
        let width = v[2];
        self.offset = (v[0] - c[0]).clamp(0., (COUNT as f32 * WIDTH - width).max(0.));
        let first = ((self.offset - width).max(0.) / WIDTH).floor() as usize;
        let end = (((self.offset + width * 2.) / WIDTH).ceil() as usize).min(COUNT);
        let changed = first != self.first || end != self.end;
        self.first = first;
        self.end = end;
        changed
    }
}
fn view(s: &Probe, _: &Ctx) -> Node {
    s.view_calls.set(s.view_calls.get() + 1);
    let mut content = r::row()
        .key("probe-content")
        .w(COUNT as f32 * WIDTH)
        .h(36.)
        .gap(0.)
        .on_layout_tx(|s: &mut Probe, rect, tx| {
            if !s.report(false, rect) {
                tx.live_only();
            }
        });
    if s.first > 0 {
        content = content.child(
            r::el()
                .key("probe-leading")
                .w(s.first as f32 * WIDTH)
                .h(36.)
                .a11y_hidden(),
        );
    }
    for i in s.first..s.end {
        content = content.child(
            r::row()
                .key(format!("probe-col-{i:04}"))
                .w(WIDTH)
                .h(36.)
                .center_y()
                .child(r::text(format!("C{i:04}"))),
        );
    }
    if s.end < COUNT {
        content = content.child(
            r::el()
                .key("probe-trailing")
                .w((COUNT - s.end) as f32 * WIDTH)
                .h(36.)
                .a11y_hidden(),
        );
    }
    bridge::node(
        r::col().key("probe-root").w_full().child(
            r::row()
                .key("probe-viewport")
                .w(s.width)
                .h(52.)
                .scroll_x()
                .on_layout_tx(|s: &mut Probe, rect, tx| {
                    if !s.report(true, rect) {
                        tx.live_only();
                    }
                })
                .child(content),
        ),
    )
}
fn settle(h: &mut Harness<Probe>) {
    for _ in 0..80 {
        h.frame(1. / 60.);
    }
}
fn mounted(h: &Harness<Probe>) -> Vec<String> {
    h.all()
        .iter()
        .filter(|e| e.key.starts_with("probe-col-"))
        .map(|e| e.key.clone())
        .collect()
}
fn uncovered(h: &Harness<Probe>) -> f32 {
    let vp = h.find("probe-viewport").unwrap().rect;
    let mut intervals = h
        .all()
        .into_iter()
        .filter(|e| e.key.starts_with("probe-col-"))
        .filter_map(|e| {
            let a = e.rect.x.max(vp.x);
            let b = (e.rect.x + e.rect.w).min(vp.x + vp.w);
            (b > a).then_some((a, b))
        })
        .collect::<Vec<_>>();
    intervals.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut cursor = vp.x;
    let mut gap = 0.;
    for (a, b) in intervals {
        gap += (a - cursor).max(0.);
        cursor = cursor.max(b);
    }
    gap + (vp.x + vp.w - cursor).max(0.)
}
fn settle_with_coverage(h: &mut Harness<Probe>, label: &str) {
    let mut worst = uncovered(h);
    let mut first = vec![worst];
    for f in 0..80 {
        h.frame(1. / 60.);
        let gap = uncovered(h);
        worst = worst.max(gap);
        if f < 8 {
            first.push(gap);
        }
    }
    eprintln!(
        "{label} first/next frame gaps={first:?}, worst={worst}, settled={}",
        uncovered(h)
    );
    assert!(uncovered(h) <= 1., "{label}: blank settled viewport");
    assert!(
        worst <= 1.,
        "{label}: transient uncovered viewport {worst}pt; cannot claim real continuous windowing"
    );
}
fn assert_idle(h: &mut Harness<Probe>, label: &str) {
    let calls = h.state().view_calls.get();
    for _ in 0..30 {
        h.frame(1. / 60.);
    }
    assert_eq!(
        h.state().view_calls.get(),
        calls,
        "{label}: idle commit loop"
    );
}
#[test]
#[ignore = "Rune gap 34 (docs/rune.md): one blank frame after a large X wheel at the pinned rev"]
fn rune_horizontal_layout_hook_rebuilds_column_window_through_actual_wheel() {
    let mut h = Harness::new(Probe::new(), view, (600., 120.), false);
    settle(&mut h);
    assert!(uncovered(&h) <= 1.);
    let initial = mounted(&h);
    assert!(!initial.is_empty() && initial.len() < 40);
    assert_eq!(h.state().offset, 0.);
    let before_calls = h.state().view_calls.get();
    let before_reports = h.state().layout_reports;
    let vp = h.find("probe-viewport").unwrap().rect;
    h.wheel_at(vp.x + 100., vp.y + 20., -WIDTH * 800., 0.);
    settle_with_coverage(&mut h, "large X wheel");
    let observed = mounted(&h);
    eprintln!(
        "probe actual horizontal offset={}, window={}..{}, initial={}, remount={}, reports {}→{}, views {}→{}",
        h.state().offset,
        h.state().first,
        h.state().end,
        initial.len(),
        observed.len(),
        before_reports,
        h.state().layout_reports,
        before_calls,
        h.state().view_calls.get()
    );
    assert!(
        h.state().offset > WIDTH * 400.,
        "horizontal layout position did not report actual scroll"
    );
    assert!(!observed.is_empty() && observed.len() < 40);
    assert!(!observed.contains(&initial[0]));
    let visible = h
        .all()
        .iter()
        .filter(|e| {
            e.key.starts_with("probe-col-")
                && e.rect.x >= vp.x
                && e.rect.x + e.rect.w <= vp.x + vp.w + 0.5
        })
        .count();
    assert!(visible >= 2, "viewport became blank despite bounded mount");
    assert!(h.state().layout_reports > before_reports);
    assert!(h.state().view_calls.get() > before_calls);
    assert!((h.find("probe-content").unwrap().rect.w - COUNT as f32 * WIDTH).abs() < 1.);
    let settled_calls = h.state().view_calls.get();
    for _ in 0..30 {
        h.frame(1. / 60.);
    }
    assert_eq!(
        h.state().view_calls.get(),
        settled_calls,
        "idle commits looped after scroll"
    );
    h.update(|s, _| s.width = 520.);
    settle_with_coverage(&mut h, "resize");
    assert_idle(&mut h, "resize");
    assert!((h.state().viewport.unwrap()[2] - 520.).abs() < 1.);
    assert!(mounted(&h).len() > observed.len());
    let vp = h.find("probe-viewport").unwrap().rect;
    h.wheel_at(vp.x + 100., vp.y + 20., WIDTH * 2000., 0.);
    settle_with_coverage(&mut h, "return Home");
    assert_idle(&mut h, "return Home");
    assert!(h.state().offset.abs() < 1.);
    assert!(mounted(&h).contains(&"probe-col-0000".to_owned()));
}
