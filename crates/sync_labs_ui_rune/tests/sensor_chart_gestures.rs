use sync_labs_ui_rune::{
    testing::{Harness, Key},
    *,
};

struct Sensor {
    gesture: PlotGestureState,
    events: Vec<PlotGesture>,
    window: ChartWindow,
    crosshair: Option<String>,
    width: f32,
    plot_height: f32,
    cancel_disables: bool,
    offset: f32,
    shown: bool,
}
fn state() -> Sensor {
    Sensor {
        gesture: PlotGestureState::default(),
        events: vec![],
        window: ChartWindow { start: 2, end: 6 },
        crosshair: None,
        width: 400.,
        plot_height: 180.,
        cancel_disables: false,
        offset: 0.,
        shown: true,
    }
}
fn samples() -> ChartData {
    ChartData {
        series: (0..12)
            .map(|i| SeriesPoint {
                id: i.to_string(),
                time_label: format!("Sample {i}"),
                value: Some(i as f64),
            })
            .collect(),
        ..Default::default()
    }
}
fn view(s: &Sensor, _: &Ctx) -> Node {
    col()
        .w_full()
        .pad_sides(s.offset, 0., 0., s.offset)
        .children(s.shown.then(|| {
            col().w(s.width).child(
                InteractiveSeriesChart::new("sensor", "Temperature", &samples())
                    .mode(SupportedView::Line)
                    .viewport(s.window)
                    .crosshair(s.crosshair.as_deref())
                    .on_crosshair(|s: &mut Sensor, id, _| s.crosshair = Some(id))
                    .on_viewport(|s: &mut Sensor, w, _| s.window = w)
                    .on_plot_gesture(
                        &s.gesture,
                        |s: &mut Sensor| &mut s.gesture,
                        |s, event, _| {
                            s.events.push(event);
                            if matches!(event, PlotGesture::Cancel) && s.cancel_disables {
                                s.gesture.set_enabled(false);
                            }
                        },
                    )
                    .plot_height(s.plot_height)
                    .build(&Theme::new(false, Accent::Blue)),
            )
        }))
}
fn harness() -> Harness<Sensor> {
    Harness::new(state(), view, (800., 900.), false)
}
fn point(h: &Harness<Sensor>, key: &str, u: f32, v: f32) -> (f32, f32) {
    let r = h.find(key).unwrap().rect;
    (
        r.x + r.w * (0.02 + u * 0.96),
        r.y + r.h * (8. / r.h + v * (1. - 16. / r.h)),
    )
}
fn annotation(h: &mut Harness<Sensor>) {
    h.update(|s, _| s.gesture.set_enabled(true));
    h.frame(0.);
}
fn begin(h: &mut Harness<Sensor>) -> (f32, f32) {
    let p = point(h, "sensor-plot-gesture", 0.25, 0.25);
    h.pointer_down(p.0, p.1);
    h.frame(0.);
    p
}
fn settle(h: &mut Harness<Sensor>) {
    for _ in 0..5 {
        h.frame(0.);
    }
}
#[test]
fn annotation_is_normalized_and_completes_once_without_pan() {
    let mut h = harness();
    annotation(&mut h);
    let p = begin(&mut h);
    let q = point(&h, "sensor-plot-gesture", 0.75, 0.75);
    h.pointer_move(q.0, q.1);
    h.frame(0.);
    h.pointer_up(q.0, q.1);
    h.frame(0.);
    settle(&mut h);
    assert_eq!(h.state().window, ChartWindow { start: 2, end: 6 });
    assert!(
        matches!(h.state().events.as_slice(), [PlotGesture::Begin(a),PlotGesture::Update(_),PlotGesture::End(b)] if (a[0]-0.25).abs()<0.01 && (a[1]-0.25).abs()<0.01 && (b[0]-0.75).abs()<0.01 && (b[1]-0.75).abs()<0.01),
        "{p:?} {:?}",
        h.state().events
    );
}
#[test]
fn same_frame_resize_release_never_commits() {
    let mut h = harness();
    annotation(&mut h);
    let p = begin(&mut h);
    let old_width = h.find("sensor-plot-gesture").unwrap().rect.w;
    h.update(|s, _| s.width = 600.);
    h.pointer_up(p.0 + 20., p.1 + 20.);
    settle(&mut h);
    assert_ne!(h.find("sensor-plot-gesture").unwrap().rect.w, old_width);
    assert!(matches!(h.state().events.last(), Some(PlotGesture::Cancel)));
    assert!(
        !h.state()
            .events
            .iter()
            .any(|e| matches!(e, PlotGesture::End(_)))
    );
}
#[test]
fn mode_switch_after_up_cancels_pending_completion() {
    let mut h = harness();
    annotation(&mut h);
    let p = begin(&mut h);
    h.pointer_up(p.0 + 20., p.1 + 20.);
    h.frame(0.);
    h.update(|s, _| s.gesture.set_enabled(false));
    settle(&mut h);
    assert!(matches!(h.state().events.last(), Some(PlotGesture::Cancel)));
    assert!(
        !h.state()
            .events
            .iter()
            .any(|e| matches!(e, PlotGesture::End(_)))
    );
}
#[test]
fn same_frame_new_gesture_does_not_inherit_pending_end() {
    let mut h = harness();
    annotation(&mut h);
    let p = begin(&mut h);
    h.pointer_up(p.0 + 20., p.1 + 20.);
    h.pointer_down(p.0, p.1);
    h.frame(0.);
    h.pointer_up(p.0 + 30., p.1 + 30.);
    settle(&mut h);
    assert_eq!(
        h.state()
            .events
            .iter()
            .filter(|e| matches!(e, PlotGesture::End(_)))
            .count(),
        1
    );
    assert_eq!(
        h.state()
            .events
            .iter()
            .filter(|e| matches!(e, PlotGesture::Cancel))
            .count(),
        1
    );
}
#[test]
fn default_pan_and_annotation_keyboard_remain_available() {
    let mut h = harness();
    let p = point(&h, "sensor-plot", 0.5, 0.5);
    h.pointer_down(p.0, p.1);
    h.pointer_up(p.0 + 100., p.1);
    settle(&mut h);
    assert_ne!(h.state().window, ChartWindow { start: 2, end: 6 });
    assert!(h.state().events.is_empty());
    annotation(&mut h);
    let p = begin(&mut h);
    h.key(Key::Escape);
    settle(&mut h);
    assert!(matches!(h.state().events.last(), Some(PlotGesture::Cancel)));
    let w = h.state().window;
    h.key(Key::Right);
    settle(&mut h);
    assert_ne!(h.state().window, w, "keyboard viewport stays available");
    let _ = p;
}
#[test]
fn outside_move_cancels_once_and_return_does_not_reactivate() {
    let mut h = harness();
    annotation(&mut h);
    let rect = h.find("sensor-plot-gesture").unwrap().rect;
    h.pointer_down(rect.x + 1., rect.y + 1.);
    h.pointer_up(rect.x + 1., rect.y + 1.);
    settle(&mut h);
    assert!(h.state().events.is_empty());
    let p = begin(&mut h);
    h.pointer_move(rect.x + rect.w + 20., rect.y + rect.h + 20.);
    h.frame(0.);
    assert!(matches!(
        h.state().events.as_slice(),
        [PlotGesture::Begin(_), PlotGesture::Cancel]
    ));
    h.pointer_move(p.0, p.1);
    h.pointer_up(p.0, p.1);
    settle(&mut h);
    assert_eq!(h.state().events.len(), 2);
    let p = begin(&mut h);
    h.pointer_up(p.0 + 20., p.1 + 20.);
    settle(&mut h);
    assert!(matches!(h.state().events.last(), Some(PlotGesture::End(_))));
}
#[test]
fn outside_up_without_previous_move_cancels_once() {
    let mut h = harness();
    annotation(&mut h);
    let _ = begin(&mut h);
    let rect = h.find("sensor-plot-gesture").unwrap().rect;
    h.pointer_up(rect.x + rect.w + 20., rect.y);
    settle(&mut h);
    assert!(matches!(
        h.state().events.as_slice(),
        [PlotGesture::Begin(_), PlotGesture::Cancel]
    ));
}
#[test]
fn stale_default_pan_cannot_apply_after_mode_switch() {
    let mut h = harness();
    let p = point(&h, "sensor-plot", 0.5, 0.5);
    h.pointer_down(p.0, p.1);
    h.frame(0.);
    h.update(|s, _| s.gesture.set_enabled(true));
    h.pointer_up(p.0 + 100., p.1);
    settle(&mut h);
    assert_eq!(h.state().window, ChartWindow { start: 2, end: 6 });
    assert!(h.state().events.is_empty());
}
#[test]
fn resize_while_held_cancels_before_pointer_release() {
    let mut h = harness();
    annotation(&mut h);
    let p = begin(&mut h);
    h.update(|s, _| s.width = 600.);
    settle(&mut h);
    assert!(matches!(h.state().events.last(), Some(PlotGesture::Cancel)));
    let count = h.state().events.len();
    h.pointer_up(p.0 + 30., p.1 + 20.);
    settle(&mut h);
    assert_eq!(h.state().events.len(), count);
}
#[test]
fn mode_epoch_invalidates_held_route_even_if_enabled_again() {
    let mut h = harness();
    annotation(&mut h);
    let p = begin(&mut h);
    h.update(|s, _| {
        s.gesture.set_enabled(false);
        s.gesture.set_enabled(true);
    });
    settle(&mut h);
    assert!(matches!(h.state().events.last(), Some(PlotGesture::Cancel)));
    let count = h.state().events.len();
    h.pointer_up(p.0 + 30., p.1 + 20.);
    settle(&mut h);
    assert_eq!(h.state().events.len(), count);
}
#[test]
fn default_hover_and_zoom_still_use_host_data() {
    let mut h = harness();
    let p = point(&h, "sensor-plot", 0.6, 0.5);
    h.pointer_move(p.0, p.1);
    h.frame(0.);
    assert_eq!(h.state().crosshair.as_deref(), Some("4"));
    h.pointer_down(p.0, p.1);
    h.pointer_up(p.0, p.1);
    settle(&mut h);
    let old = h.state().window;
    h.key(Key::Char('+'));
    settle(&mut h);
    let new = h.state().window;
    assert!(new.end - new.start < old.end - old.start);
    assert!(h.state().events.is_empty());
}

#[test]
fn cancel_callback_can_disable_mode_before_next_begin() {
    let mut h = harness();
    annotation(&mut h);
    h.update(|s, _| s.cancel_disables = true);
    h.frame(0.);
    let p = begin(&mut h);
    h.pointer_up(p.0 + 20., p.1 + 20.);
    h.pointer_down(p.0, p.1);
    settle(&mut h);
    assert_eq!(
        h.state()
            .events
            .iter()
            .filter(|e| matches!(e, PlotGesture::Begin(_)))
            .count(),
        1
    );
    assert!(!h.state().gesture.enabled());
    assert!(!h.state().gesture.active());
}
#[test]
fn host_tool_change_can_invalidate_pending_annotation() {
    let mut h = harness();
    annotation(&mut h);
    let p = begin(&mut h);
    h.pointer_up(p.0 + 20., p.1 + 20.);
    h.frame(0.);
    h.update(|s, _| s.gesture.invalidate());
    settle(&mut h);
    assert!(h.state().gesture.enabled());
    assert!(matches!(h.state().events.last(), Some(PlotGesture::Cancel)));
    assert!(
        !h.state()
            .events
            .iter()
            .any(|e| matches!(e, PlotGesture::End(_)))
    );
}

#[test]
fn annotation_mode_keeps_semantic_plot_and_raw_measurements() {
    let mut h = harness();
    annotation(&mut h);
    let plot = h.find("sensor-plot-gesture").unwrap();
    assert_eq!(plot.role, "group");
    assert!(plot.label.contains("Anotacao"));
    let sample = h.find("sensor-point-4").unwrap();
    assert!(sample.label.contains("Sample 4: 4"));
}
#[test]
fn padding_press_does_not_discard_valid_pending_end() {
    let mut h = harness();
    annotation(&mut h);
    let p = begin(&mut h);
    let rect = h.find("sensor-plot-gesture").unwrap().rect;
    h.pointer_up(p.0 + 20., p.1 + 20.);
    h.pointer_down(rect.x + 1., rect.y + 1.);
    h.pointer_up(rect.x + 1., rect.y + 1.);
    settle(&mut h);
    assert!(matches!(h.state().events.last(), Some(PlotGesture::End(_))));
}

fn assert_cancelled(h: &Harness<Sensor>) {
    assert_eq!(
        h.state()
            .events
            .iter()
            .filter(|e| matches!(e, PlotGesture::Cancel))
            .count(),
        1
    );
    assert!(
        !h.state()
            .events
            .iter()
            .any(|e| matches!(e, PlotGesture::End(_)))
    );
    assert!(!h.state().gesture.active());
}
#[test]
fn same_size_move_while_held_cancels() {
    let mut h = harness();
    annotation(&mut h);
    let p = begin(&mut h);
    let before = h.find("sensor-plot-gesture").unwrap().rect;
    h.update(|s, _| s.offset = 40.);
    h.frame(1.);
    settle(&mut h);
    let after = h.find("sensor-plot-gesture").unwrap().rect;
    assert_eq!((before.w, before.h), (after.w, after.h));
    assert_ne!(before.y, after.y);
    assert_ne!(before.x, after.x);
    assert_cancelled(&h);
    h.pointer_up(p.0 + 20., p.1 + 50.);
    settle(&mut h);
    assert_cancelled(&h);
}
#[test]
fn same_size_move_and_release_queued_together_cancel() {
    let mut h = harness();
    annotation(&mut h);
    let p = begin(&mut h);
    let before = h.find("sensor-plot-gesture").unwrap().rect;
    h.update(|s, _| s.offset = 40.);
    h.pointer_up(p.0 + 20., p.1 + 50.);
    settle(&mut h);
    let after = h.find("sensor-plot-gesture").unwrap().rect;
    assert_eq!((before.w, before.h), (after.w, after.h));
    assert_ne!(before.y, after.y);
    assert_ne!(before.x, after.x);
    assert_cancelled(&h);
}
#[test]
fn focus_loss_cancels_capture() {
    let mut h = harness();
    annotation(&mut h);
    let p = begin(&mut h);
    h.window_focus(true);
    h.window_focus(false);
    settle(&mut h);
    assert_cancelled(&h);
    h.pointer_up(p.0 + 20., p.1 + 20.);
    settle(&mut h);
    assert_cancelled(&h);
}
#[test]
fn unmount_while_held_cancels_capture() {
    let mut h = harness();
    annotation(&mut h);
    let p = begin(&mut h);
    h.update(|s, _| s.shown = false);
    settle(&mut h);
    assert_cancelled(&h);
    h.pointer_up(p.0 + 20., p.1 + 20.);
    settle(&mut h);
    assert_cancelled(&h);
}
#[test]
fn unmount_with_release_queued_cancels_pending_end() {
    let mut h = harness();
    annotation(&mut h);
    let p = begin(&mut h);
    h.update(|s, _| s.shown = false);
    h.pointer_up(p.0 + 20., p.1 + 20.);
    settle(&mut h);
    assert_cancelled(&h);
}
#[test]
fn unmount_after_release_before_deferred_end_cancels() {
    let mut h = harness();
    annotation(&mut h);
    let p = begin(&mut h);
    h.pointer_up(p.0 + 20., p.1 + 20.);
    h.frame(0.);
    h.update(|s, _| s.shown = false);
    settle(&mut h);
    assert_cancelled(&h);
}

#[test]
fn completion_mount_leaves_no_element_or_focus_change() {
    let mut h = harness();
    annotation(&mut h);
    let p = begin(&mut h);
    let before = h.find("sensor-plot-gesture").unwrap();
    h.pointer_up(p.0 + 20., p.1 + 20.);
    settle(&mut h);
    let after = h.find("sensor-plot-gesture").unwrap();
    assert_eq!(before.rect, after.rect);
    assert_eq!(before.focused, after.focused);
    assert!(h.find("sensor-gesture-completion-1").is_none());
    assert!(matches!(h.state().events.last(), Some(PlotGesture::End(_))));
}
use std::collections::BTreeMap;

#[derive(Default)]
struct Panel {
    gesture: PlotGestureState,
    window: Option<ChartWindow>,
}
struct DynamicSensors {
    panels: BTreeMap<u32, Panel>,
    events: Vec<(u32, PlotGesture)>,
    remove_on_begin: bool,
}
fn dynamic_view(s: &DynamicSensors, _: &Ctx) -> Node {
    col().w_full().children(s.panels.iter().map(|(&id, panel)| {
        InteractiveSeriesChart::new(format!("sensor-{id}"), "Temperature", &samples())
            .mode(SupportedView::Line)
            .viewport(panel.window.unwrap_or(ChartWindow { start: 2, end: 6 }))
            .on_viewport(move |s: &mut DynamicSensors, window, _| {
                s.panels
                    .get_mut(&id)
                    .expect("stale viewport callback")
                    .window = Some(window);
            })
            .on_plot_gesture_for(
                &panel.gesture,
                move |s: &mut DynamicSensors| s.panels.get_mut(&id).map(|p| &mut p.gesture),
                move |s, event, _| {
                    assert!(s.panels.contains_key(&id), "stale removed panel callback");
                    s.events.push((id, event));
                    if s.remove_on_begin && matches!(event, PlotGesture::Begin(_)) {
                        s.panels.remove(&id);
                    }
                },
            )
            .build(&Theme::new(false, Accent::Blue))
    }))
}
fn dynamic_panel(enabled: bool) -> Panel {
    let mut panel = Panel::default();
    panel.gesture.set_enabled(enabled);
    panel
}
fn dynamic_harness() -> Harness<DynamicSensors> {
    Harness::new(
        DynamicSensors {
            panels: BTreeMap::from([(1, dynamic_panel(true)), (2, dynamic_panel(true))]),
            events: vec![],
            remove_on_begin: false,
        },
        dynamic_view,
        (900., 1600.),
        false,
    )
}
fn dynamic_begin(h: &mut Harness<DynamicSensors>, id: u32) -> (f32, f32) {
    let rect = h.find(&format!("sensor-{id}-plot-gesture")).unwrap().rect;
    let point = (rect.x + rect.w * 0.3, rect.y + rect.h * 0.3);
    h.pointer_down(point.0, point.1);
    h.frame(0.);
    point
}
fn dynamic_settle(h: &mut Harness<DynamicSensors>) {
    for _ in 0..5 {
        h.frame(0.);
    }
}
#[test]
fn dynamic_panels_route_events_independently() {
    let mut h = dynamic_harness();
    for id in [1, 2] {
        let p = dynamic_begin(&mut h, id);
        h.pointer_up(p.0 + 20., p.1 + 20.);
        dynamic_settle(&mut h);
    }
    for id in [1, 2] {
        assert_eq!(
            h.state()
                .events
                .iter()
                .filter(|(owner, e)| *owner == id && matches!(e, PlotGesture::Begin(_)))
                .count(),
            1
        );
        assert_eq!(
            h.state()
                .events
                .iter()
                .filter(|(owner, e)| *owner == id && matches!(e, PlotGesture::End(_)))
                .count(),
            1
        );
    }
}
#[test]
fn deleted_dynamic_panel_while_held_suppresses_stale_callback() {
    let mut h = dynamic_harness();
    let p = dynamic_begin(&mut h, 1);
    h.update(|s, _| {
        s.panels.remove(&1);
    });
    dynamic_settle(&mut h);
    h.pointer_up(p.0 + 20., p.1 + 20.);
    dynamic_settle(&mut h);
    assert!(matches!(
        h.state().events.as_slice(),
        [(1, PlotGesture::Begin(_))]
    ));
    let p = dynamic_begin(&mut h, 2);
    h.pointer_up(p.0 + 20., p.1 + 20.);
    dynamic_settle(&mut h);
    assert!(matches!(
        h.state().events.last(),
        Some((2, PlotGesture::End(_)))
    ));
}
#[test]
fn deleted_dynamic_panel_pending_end_cannot_target_new_id() {
    let mut h = dynamic_harness();
    let p = dynamic_begin(&mut h, 1);
    h.pointer_up(p.0 + 20., p.1 + 20.);
    h.frame(0.);
    assert!(h.state().panels[&1].gesture.active());
    let before = h.state().events.clone();
    assert!(
        before
            .iter()
            .any(|(_, e)| matches!(e, PlotGesture::Begin(_)))
    );
    assert!(
        before
            .iter()
            .all(|(id, e)| *id == 1 && matches!(e, PlotGesture::Begin(_) | PlotGesture::Update(_)))
    );
    h.update(|s, _| {
        s.panels.remove(&1);
        s.panels.insert(3, dynamic_panel(true));
    });
    dynamic_settle(&mut h);
    assert_eq!(h.state().events, before);
    let p = dynamic_begin(&mut h, 3);
    h.pointer_up(p.0 + 20., p.1 + 20.);
    dynamic_settle(&mut h);
    assert!(matches!(
        h.state().events.last(),
        Some((3, PlotGesture::End(_)))
    ));
    assert_eq!(
        h.state()
            .events
            .iter()
            .filter(|(owner, e)| *owner == 3 && matches!(e, PlotGesture::End(_)))
            .count(),
        1
    );
}
#[test]
fn deleted_dynamic_panel_default_pan_guard_is_safe() {
    let mut h = dynamic_harness();
    h.update(|s, _| s.panels.get_mut(&1).unwrap().gesture.set_enabled(false));
    h.frame(0.);
    let rect = h.find("sensor-1-plot").unwrap().rect;
    let p = (rect.x + rect.w / 2., rect.y + rect.h / 2.);
    h.pointer_down(p.0, p.1);
    h.frame(0.);
    h.update(|s, _| {
        s.panels.remove(&1);
    });
    h.pointer_up(p.0 + 120., p.1);
    dynamic_settle(&mut h);
    assert!(h.state().events.is_empty());
    assert!(h.state().panels.get(&2).unwrap().window.is_none());
}

#[test]
fn dynamic_callback_may_remove_its_own_panel() {
    let mut h = dynamic_harness();
    h.update(|s, _| s.remove_on_begin = true);
    h.frame(0.);
    let p = dynamic_begin(&mut h, 1);
    h.pointer_up(p.0 + 20., p.1 + 20.);
    dynamic_settle(&mut h);
    assert!(!h.state().panels.contains_key(&1));
    assert!(matches!(
        h.state().events.as_slice(),
        [(1, PlotGesture::Begin(_))]
    ));
}

#[test]
fn configurable_plot_height_keeps_geometry_and_norm_coordinates() {
    for (height, expected) in [
        (180., 180.),
        (250., 250.),
        (310., 310.),
        (640., 640.),
        (1., 96.),
        (1000., 640.),
        (f32::NAN, 180.),
        (f32::INFINITY, 180.),
        (f32::NEG_INFINITY, 180.),
    ] {
        let mut s = state();
        s.plot_height = height;
        let mut h = Harness::new(s, view, (800., 1200.), false);
        assert!((h.find("sensor-plot").unwrap().rect.h - expected).abs() < 0.1);
        annotation(&mut h);
        let p = begin(&mut h);
        let q = point(&h, "sensor-plot-gesture", 0.75, 0.75);
        h.pointer_move(q.0, q.1);
        h.frame(0.);
        h.pointer_up(q.0, q.1);
        settle(&mut h);
        assert!(
            matches!(h.state().events.as_slice(),[PlotGesture::Begin(a),PlotGesture::Update(_),PlotGesture::End(b)] if (a[0]-0.25).abs()<0.01 && (a[1]-0.25).abs()<0.01 && (b[0]-0.75).abs()<0.01 && (b[1]-0.75).abs()<0.01),
            "{height}: {p:?} {:?}",
            h.state().events
        );
    }
}
#[test]
fn changing_plot_height_cancels_gesture_and_deferred_completion_once() {
    for after_release in [false, true] {
        let mut h = harness();
        annotation(&mut h);
        let p = begin(&mut h);
        if after_release {
            h.pointer_up(p.0 + 20., p.1 + 20.);
            h.frame(0.);
        }
        h.update(|s, _| s.plot_height = 310.);
        if !after_release {
            h.pointer_up(p.0 + 20., p.1 + 20.);
        }
        settle(&mut h);
        h.frame(1.);
        assert_eq!(h.find("sensor-plot-gesture").unwrap().rect.h, 310.);
        assert_eq!(
            h.state()
                .events
                .iter()
                .filter(|e| matches!(e, PlotGesture::Cancel))
                .count(),
            1
        );
        assert!(
            !h.state()
                .events
                .iter()
                .any(|e| matches!(e, PlotGesture::End(_)))
        );
    }
}

#[test]
fn configurable_plot_height_independent_layers_crosshair_and_volume() {
    for mode in [
        SupportedView::Candles,
        SupportedView::Line,
        SupportedView::Area,
    ] {
        for scale in [ValueScale::Linear, ValueScale::Logarithmic] {
            let mut h = Harness::new(
                (mode, scale, None::<String>),
                |s, _| {
                    let data = ChartData {
                        bars: vec![
                            OhlcBar {
                                id: "a".into(),
                                time_label: "Range A".into(),
                                open: 1.,
                                high: 4.,
                                low: 1.,
                                close: 3.,
                                volume: Some(0.),
                            },
                            OhlcBar {
                                id: "b".into(),
                                time_label: "Range B".into(),
                                open: 3.,
                                high: 6.,
                                low: 2.,
                                close: 4.,
                                volume: None,
                            },
                        ],
                        series: vec![
                            SeriesPoint {
                                id: "a".into(),
                                time_label: "Sample A".into(),
                                value: Some(0.),
                            },
                            SeriesPoint {
                                id: "b".into(),
                                time_label: "Sample B".into(),
                                value: Some(4.),
                            },
                            SeriesPoint {
                                id: "c".into(),
                                time_label: "Sample C".into(),
                                value: None,
                            },
                        ],
                    };
                    let layers = [
                        ChartLayer {
                            id: "note".into(),
                            label: "Measurement note".into(),
                            kind: LayerKind::Text,
                            visible: true,
                            anchors: vec![[0.25, 0.75]],
                        },
                        ChartLayer {
                            id: "range".into(),
                            label: "Highlighted interval".into(),
                            kind: LayerKind::Rect,
                            visible: true,
                            anchors: vec![[0.25, 0.25], [0.75, 0.75]],
                        },
                    ];
                    let t = Theme::new(false, Accent::Blue);
                    row()
                        .child(
                            col().w(400.).child(
                                InteractiveSeriesChart::new("first", "Readings", &data)
                                    .mode(s.0)
                                    .plot_height(250.)
                                    .value_scale(s.1)
                                    .layers(&layers)
                                    .crosshair(s.2.as_deref())
                                    .on_crosshair(
                                        |s: &mut (SupportedView, ValueScale, Option<String>),
                                         id,
                                         _| s.2 = Some(id),
                                    )
                                    .build(&t),
                            ),
                        )
                        .child(
                            col().w(400.).child(
                                InteractiveSeriesChart::new("second", "Readings", &data)
                                    .mode(s.0)
                                    .plot_height(310.)
                                    .value_scale(s.1)
                                    .layers(&layers)
                                    .build(&t),
                            ),
                        )
                },
                (1000., 1100.),
                false,
            );
            for (key, height) in [("first", 250.), ("second", 310.)] {
                let plot = h.find(&format!("{key}-plot")).unwrap().rect;
                let note = h.find(&format!("{key}-layer-text-note")).unwrap().rect;
                assert_eq!(plot.h, height);
                assert!((note.y - plot.y - (8. + 0.75 * (height - 16.))).abs() < 1.);
                assert!((note.x - plot.x - plot.w * (0.02 + 0.25 * 0.96)).abs() < 1.);
                if mode == SupportedView::Candles {
                    assert_eq!(h.find(&format!("{key}-volume")).unwrap().rect.h, 64.);
                }
            }
            let plot = h.find("first-plot").unwrap().rect;
            h.pointer_move(plot.x + plot.w * 0.7, plot.y + plot.h * 0.5);
            h.frame(0.);
            assert_eq!(
                h.state().2.as_deref(),
                Some(if mode == SupportedView::Candles {
                    "b"
                } else {
                    "c"
                })
            );
            assert!(h.find("first-point-a").is_some() && h.find("second-point-a").is_some());
        }
    }
}

#[test]
fn plot_height_before_gesture_builder_matches_after() {
    let mut s = state();
    s.plot_height = 310.;
    s.gesture.set_enabled(true);
    let mut h = Harness::new(
        s,
        |s, _| {
            InteractiveSeriesChart::new("sensor", "Temperature", &samples())
                .mode(SupportedView::Line)
                .plot_height(s.plot_height)
                .on_plot_gesture(
                    &s.gesture,
                    |s: &mut Sensor| &mut s.gesture,
                    |s, event, _| s.events.push(event),
                )
                .build(&Theme::new(false, Accent::Blue))
        },
        (800., 900.),
        false,
    );
    let p = begin(&mut h);
    let q = point(&h, "sensor-plot-gesture", 0.75, 0.75);
    h.pointer_move(q.0, q.1);
    h.frame(0.);
    h.pointer_up(q.0, q.1);
    settle(&mut h);
    assert!(
        matches!(h.state().events.as_slice(),[PlotGesture::Begin(a),PlotGesture::Update(_),PlotGesture::End(b)] if (a[0]-0.25).abs()<0.01 && (a[1]-0.25).abs()<0.01 && (b[0]-0.75).abs()<0.01 && (b[1]-0.75).abs()<0.01),
        "{p:?} {:?}",
        h.state().events
    );
}
