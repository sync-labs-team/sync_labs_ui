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

// D02 native primitive feasibility after Rune's horizontal windowing landed.
// Independent header/body virtual sources share a single physical X viewport.
#[derive(Default)]
struct NativeProbe {
    views: Cell<usize>,
}
const NATIVE_ROWS: usize = 4;
const NATIVE_ROW_HEIGHT: f32 = 32.;

fn native_columns(s: &NativeProbe, _: &mut r::Cx<NativeProbe>) -> r::El {
    s.views.set(s.views.get() + 1);
    let mut table = r::col()
        .key("native-content")
        .w(COUNT as f32 * WIDTH)
        .gap(0.);
    for row in 0..NATIVE_ROWS {
        table = table.child(
            r::row()
                .key(format!("native-row-{row}"))
                .w(COUNT as f32 * WIDTH)
                .h(NATIVE_ROW_HEIGHT)
                .gap(0.)
                .virtual_cols(
                    COUNT,
                    WIDTH,
                    move |_: &NativeProbe, col| format!("native-cell-{row}-{col:04}").into(),
                    move |_: &NativeProbe, col| {
                        r::el()
                            .size(WIDTH, NATIVE_ROW_HEIGHT)
                            .child(r::text(format!("{row}:{col}")))
                    },
                ),
        );
    }
    r::row()
        .key("native-x")
        .w_full()
        .h(NATIVE_ROWS as f32 * NATIVE_ROW_HEIGHT)
        .scroll_x()
        .child(table)
}

fn native_coverage(rt: &r::Runtime<NativeProbe>, phase: &str) -> usize {
    let all = rt.elements();
    let viewport = all
        .iter()
        .find(|e| e.key.as_deref() == Some("native-x"))
        .unwrap()
        .rect;
    let mut header = Vec::new();
    for row in 0..NATIVE_ROWS {
        let prefix = format!("native-cell-{row}-");
        let mut cells = all
            .iter()
            .filter_map(|e| {
                let col = e
                    .key
                    .as_deref()?
                    .strip_prefix(&prefix)?
                    .parse::<usize>()
                    .ok()?;
                (!e.exiting).then_some((col, e.rect))
            })
            .collect::<Vec<_>>();
        cells.sort_by_key(|(col, _)| *col);
        assert!(
            !cells.is_empty() && cells.len() < 40,
            "{phase} row {row}: {} mounts",
            cells.len()
        );
        if row == 0 {
            header = cells.clone();
        } else {
            assert_eq!(cells.len(), header.len(), "{phase}: windows differ");
            for ((col, cell), (head_col, head)) in cells.iter().zip(&header) {
                assert_eq!(col, head_col, "{phase}: column identity mismatch");
                assert!(
                    (cell[0] - head[0]).abs() < 0.25 && (cell[2] - head[2]).abs() < 0.25,
                    "{phase}: row {row} col {col} misaligned {cell:?} vs {head:?}"
                );
            }
        }
        let mut cursor = viewport[0];
        for (_, rect) in cells {
            let a = rect[0].max(viewport[0]);
            let b = (rect[0] + rect[2]).min(viewport[0] + viewport[2]);
            if b > a {
                assert!(
                    a - cursor <= 0.25,
                    "{phase}: blank row {row}, {}pt",
                    a - cursor
                );
                cursor = cursor.max(b);
            }
        }
        assert!(
            viewport[0] + viewport[2] - cursor <= 0.25,
            "{phase}: blank tail row {row}"
        );
    }
    header.len()
}

#[test]
fn rune_native_column_windows_keep_header_and_rows_aligned_every_frame() {
    let mut rt = r::Runtime::new(
        NativeProbe::default(),
        native_columns,
        (320., 180.),
        r::Env::new(false, 1.),
    );
    rt.frame(0.);
    let initial = native_coverage(&rt, "initial");
    let initial_views = rt.state.views.get();
    rt.wheel_xy(100., 50., -WIDTH * 800., 0.);
    let mut maximum = native_coverage(&rt, "wheel returned");
    for frame in 0..80 {
        rt.frame(1. / 60.);
        maximum = maximum.max(native_coverage(&rt, &format!("wheel frame {frame}")));
    }
    assert!(rt.find("native-cell-0-0800").is_some());
    assert!(rt.find("native-cell-0-0000").is_none());
    assert_eq!(
        rt.state.views.get(),
        initial_views,
        "wheel should remount without view"
    );
    rt.update(|_, tx| tx.scroll_to_instant("native-x", WIDTH * 250., 0.));
    rt.frame(0.);
    maximum = maximum.max(native_coverage(&rt, "jump frame 0"));
    assert!(rt.find("native-cell-0-0250").is_some());
    rt.set_viewport((520., 180.), 1.);
    rt.frame(0.);
    maximum = maximum.max(native_coverage(&rt, "resize frame 0"));
    for frame in 0..20 {
        rt.frame(1. / 60.);
        maximum = maximum.max(native_coverage(&rt, &format!("resize frame {frame}")));
    }
    rt.update(|_, tx| tx.scroll_to_instant("native-x", 0., 0.));
    rt.frame(0.);
    native_coverage(&rt, "home frame 0");
    assert!(rt.find("native-cell-0-0000").is_some());
    eprintln!(
        "1000 cols, 1 header + 3 independent rows, initial={initial}, max={maximum} mounts per row, zero coverage gaps"
    );
}

#[test]
fn rune_native_grid_fixed_columns_windows_rows_but_not_both_axes() {
    let mut rt = r::Runtime::new(
        (),
        |_, _| {
            r::col()
                .key("grid-scroll")
                .w_full()
                .h_full()
                .scroll_xy()
                .child(
                    r::col()
                        .key("grid-content")
                        .w(COUNT as f32 * WIDTH)
                        .gap(0.)
                        .virtual_grid(
                            20 * COUNT,
                            (WIDTH, NATIVE_ROW_HEIGHT),
                            |_: &(), i| format!("grid-cell-{i:05}").into(),
                            |_: &(), _| r::el().size(WIDTH, NATIVE_ROW_HEIGHT),
                        )
                        .virtual_grid_cols(COUNT),
                )
        },
        (320., 96.),
        r::Env::new(false, 1.),
    );
    rt.frame(0.);
    let mounted = |rt: &r::Runtime<()>| {
        rt.elements()
            .iter()
            .filter(|e| {
                e.key
                    .as_deref()
                    .is_some_and(|k| k.starts_with("grid-cell-"))
                    && !e.exiting
            })
            .count()
    };
    let initial = mounted(&rt);
    assert!(
        initial >= COUNT,
        "fixed grid row should mount all its columns: {initial}"
    );
    rt.update(|_, tx| tx.scroll_to_instant("grid-scroll", WIDTH * 800., 10. * NATIVE_ROW_HEIGHT));
    rt.frame(0.);
    let after = mounted(&rt);
    assert!(
        after >= COUNT,
        "fixed grid still mounts complete rows: {after}"
    );
    eprintln!(
        "1000 fixed cols × 20 rows: native grid mounts {initial} initially; {after} after XY jump"
    );
}

const NESTED_COUNT: usize = 1000;

fn nested_row(row: Option<usize>) -> r::El {
    let prefix = row.map_or_else(|| "nested-h".into(), |i| format!("nested-r{i:04}"));
    let key = prefix.clone();
    let build_prefix = prefix.clone();
    let mut el = r::row()
        .key(if row.is_none() {
            prefix
        } else {
            format!("{prefix}-strip")
        })
        .w(COUNT as f32 * WIDTH)
        .h(NATIVE_ROW_HEIGHT)
        .gap(0.)
        .virtual_cols(
            COUNT,
            WIDTH,
            move |_: &(), col| format!("{key}-c{col:04}").into(),
            move |_: &(), col| {
                r::el()
                    .size(WIDTH, NATIVE_ROW_HEIGHT)
                    .focusable(true)
                    .label(format!("{build_prefix}-c{col:04}"))
                    .child(r::text(format!("{col}")))
            },
        );
    if row.is_none() {
        el = el.sticky_top(0.);
    }
    el
}

fn nested_columns(_: &(), _: &mut r::Cx<()>) -> r::El {
    r::col()
        .key("nested-xy")
        .w_full()
        .h_full()
        .scroll_xy()
        .child(
            r::col()
                .key("nested-content")
                .w(COUNT as f32 * WIDTH)
                .gap(0.)
                .child(nested_row(None))
                .child(
                    r::col()
                        .key("nested-body")
                        .w(COUNT as f32 * WIDTH)
                        .gap(0.)
                        .growth(r::GrowthSpec::default())
                        .virtual_rows(
                            NESTED_COUNT,
                            NATIVE_ROW_HEIGHT,
                            |_: &(), row| format!("nested-r{row:04}").into(),
                            |_: &(), row| {
                                r::col()
                                    .w(COUNT as f32 * WIDTH)
                                    .h(NATIVE_ROW_HEIGHT)
                                    .child(nested_row(Some(row)))
                            },
                        ),
                ),
        )
}

fn nested_geometry(rt: &r::Runtime<()>, phase: &str) -> (usize, usize) {
    let all = rt.elements();
    let viewport = all
        .iter()
        .find(|e| e.key.as_deref() == Some("nested-xy"))
        .unwrap()
        .rect;
    let header = all
        .iter()
        .find(|e| e.key.as_deref() == Some("nested-h"))
        .unwrap()
        .rect;
    assert!(
        (header[1] - viewport[1]).abs() <= 0.25,
        "{phase}: header not sticky {header:?}"
    );
    let mut rows = std::collections::BTreeMap::<String, Vec<(usize, [f32; 4])>>::new();
    for e in all.iter().filter(|e| !e.exiting) {
        let Some(key) = e.key.as_deref() else {
            continue;
        };
        let Some((row, col)) = key.rsplit_once("-c") else {
            continue;
        };
        if !row.starts_with("nested-") {
            continue;
        }
        let Ok(col) = col.parse::<usize>() else {
            continue;
        };
        rows.entry(row.into()).or_default().push((col, e.rect));
    }
    assert!(
        rows.len() > 1 && rows.len() < 40,
        "{phase}: vertical mounted rows {}",
        rows.len()
    );
    let max_cols = rows.values().map(Vec::len).max().unwrap();
    assert!(
        max_cols < 40,
        "{phase}: horizontal mounted cells {max_cols}"
    );
    for cells in rows.values_mut() {
        cells.sort_by_key(|(col, _)| *col);
    }
    let heads = rows.get("nested-h").unwrap();
    let mut vertical_coverage = Vec::new();
    for (name, cells) in &rows {
        let mut cursor = viewport[0];
        for (col, rect) in cells {
            let a = rect[0].max(viewport[0]);
            let b = (rect[0] + rect[2]).min(viewport[0] + viewport[2]);
            if b <= a {
                continue;
            }
            assert!(a - cursor <= 0.25, "{phase}: blank X in {name}");
            cursor = cursor.max(b);
            let h = heads
                .iter()
                .find(|(i, _)| i == col)
                .unwrap_or_else(|| panic!("{phase}: no header col {col}"));
            assert!(
                (h.1[0] - rect[0]).abs() <= 0.25,
                "{phase}: header X mismatch {name}/{col}"
            );
        }
        assert!(
            viewport[0] + viewport[2] - cursor <= 0.25,
            "{phase}: blank X tail in {name}"
        );
        if name != "nested-h" {
            let rect = cells[0].1;
            let y1 = rect[1].max(header[1] + header[3]);
            let y2 = (rect[1] + rect[3]).min(viewport[1] + viewport[3]);
            if y2 > y1 {
                vertical_coverage.push((y1, y2));
            }
        }
    }
    vertical_coverage.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut y = header[1] + header[3];
    for (a, b) in vertical_coverage {
        assert!(a - y <= 0.25, "{phase}: blank Y at {y}");
        y = y.max(b);
    }
    assert!(
        viewport[1] + viewport[3] - y <= 0.25,
        "{phase}: blank Y tail at {y}"
    );
    (rows.len(), max_cols)
}

#[test]
fn rune_native_nested_axes_probe() {
    let mut rt = r::Runtime::new((), nested_columns, (320., 160.), r::Env::new(false, 1.));
    rt.frame(0.);
    let start = nested_geometry(&rt, "initial");
    rt.wheel_xy(100., 80., -WIDTH * 800., 0.);
    let mut max = start;
    for frame in 0..80 {
        rt.frame(if frame == 0 { 0. } else { 1. / 60. });
        let n = nested_geometry(&rt, &format!("wheel {frame}"));
        max = (max.0.max(n.0), max.1.max(n.1));
    }
    assert!(rt.find("nested-h-c0800").is_some());
    rt.wheel_xy(100., 80., 0., -NATIVE_ROW_HEIGHT * 600.);
    for frame in 0..80 {
        rt.frame(if frame == 0 { 0. } else { 1. / 60. });
        let n = nested_geometry(&rt, &format!("vertical wheel {frame}"));
        max = (max.0.max(n.0), max.1.max(n.1));
    }
    assert!(rt.find("nested-r0600-c0800").is_some());
    assert!(rt.find("nested-r0000-c0000").is_none());
    rt.update(|_, tx| tx.scroll_to_instant("nested-xy", WIDTH * 250., 400. * NATIVE_ROW_HEIGHT));
    rt.frame(0.);
    nested_geometry(&rt, "jump first frame");
    let key = "nested-r0400-c0251";
    assert!(rt.find(key).is_some());
    rt.update(|_, tx| tx.focus(key, true));
    rt.frame(0.);
    assert!(
        rt.elements()
            .iter()
            .any(|e| e.key.as_deref() == Some(key) && e.focused)
    );
    rt.set_viewport((520., 224.), 1.);
    rt.frame(0.);
    nested_geometry(&rt, "resize first frame");
    assert!(
        rt.elements()
            .iter()
            .any(|e| e.key.as_deref() == Some(key) && e.focused)
    );
    rt.update(|_, tx| tx.scroll_to_instant("nested-xy", 0., 0.));
    rt.frame(0.);
    nested_geometry(&rt, "home first frame");
    assert!(rt.find("nested-r0000-c0000").is_some());
    eprintln!(
        "nested 1000×1000: initial {start:?}, max {max:?} row/col mount windows, header sticky and aligned"
    );
}
