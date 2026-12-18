use super::*;
use crate::testing::{Harness, Key};

struct Host {
    axis: SplitAxis,
    extent: f32,
    first: f32,
    minimums: (f32, f32),
    accept: bool,
    requests: Vec<f32>,
}

fn view(host: &Host, cx: &Ctx) -> Node {
    let split = SplitPane::new(
        "split",
        "Resize panes",
        host.axis,
        host.extent,
        host.first,
        [col(), col()],
    )
    .minimums(host.minimums.0, host.minimums.1)
    .on_resize(|s: &mut Host, value, _| {
        s.requests.push(value);
        if s.accept {
            s.first = value;
        }
    })
    .build(&Theme::new(cx.system_dark, Accent::Blue));
    col().child(match host.axis {
        SplitAxis::Horizontal => split.h(200.),
        SplitAxis::Vertical => split.w(200.),
    })
}
fn host(axis: SplitAxis) -> Host {
    Host {
        axis,
        extent: 400.,
        first: 180.,
        minimums: (100., 80.),
        accept: true,
        requests: Vec::new(),
    }
}

#[test]
fn split_pane_horizontal_drag_keyboard_and_bounds() {
    let mut h = Harness::new(host(SplitAxis::Horizontal), view, (640., 500.), false);
    let first = h.find("split-first").unwrap().rect;
    let second = h.find("split-second").unwrap().rect;
    let grip = h.find("split-handle").unwrap().rect;
    assert_eq!(first.w, 180.);
    assert_eq!(first.w + grip.w + second.w, 400.);
    assert_eq!(h.a11y("split-handle").unwrap()["role"], "slider");
    assert_eq!(h.a11y("split-handle").unwrap()["name"], "Resize panes");
    assert_eq!(h.a11y("split-handle").unwrap()["range"][0], 180.);
    assert!(
        h.a11y("split-handle").unwrap()["actions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|action| action == "set-value")
    );
    assert_eq!(h.a11y("split-handle").unwrap()["orientation"], "horizontal");
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("split-handle").unwrap().focused);
    h.key(Key::Home);
    h.frame(0.);
    assert_eq!(h.state().first, 100.);
    h.key(Key::End);
    h.frame(0.);
    assert_eq!(h.state().first, 400. - grip.w - 80.);
    h.key(Key::Right);
    h.frame(0.);
    assert_eq!(h.state().first, 400. - grip.w - 80.);
    assert!(h.find("split-handle").unwrap().focused);
    h.update(|s, _| s.first = 180.);
    h.frame(1.);
    let grip = h.find("split-handle").unwrap().rect;
    let (x, y) = (grip.x + grip.w / 2., grip.y + grip.h / 2.);
    h.pointer_down(x, y);
    h.pointer_move(x + 30., y);
    h.frame(0.);
    assert_eq!(h.state().first, 210.);
    h.pointer_move(x + 50., y);
    h.frame(0.);
    assert_eq!(h.state().first, 230.);
    h.pointer_up(x + 50., y);
    h.frame(0.);
    assert_eq!(h.state().first, 230.);
    let grip = h.find("split-handle").unwrap().rect;
    let (x, y) = (grip.x + grip.w / 2., grip.y + grip.h / 2.);
    h.pointer_down(x, y);
    h.pointer_move(x - 60., y);
    h.frame(0.);
    assert_eq!(h.state().first, 170.);
    h.key(Key::Escape);
    h.frame(0.);
    assert_eq!(h.state().first, 230.);
}

#[test]
fn split_pane_vertical_minimums_invalid_and_host_rejection() {
    let mut s = host(SplitAxis::Vertical);
    s.extent = 200.;
    s.first = 60.;
    s.minimums = (40., 40.);
    s.accept = false;
    let mut h = Harness::new(s, view, (640., 500.), true);
    let first = h.find("split-first").unwrap().rect;
    let grip = h.find("split-handle").unwrap().rect;
    let second = h.find("split-second").unwrap().rect;
    assert_eq!(first.h, 60.);
    assert_eq!(first.h + grip.h + second.h, 200.);
    assert_eq!(h.a11y("split-handle").unwrap()["orientation"], "vertical");
    h.key(Key::Tab);
    h.frame(0.);
    h.key(Key::Down);
    h.frame(0.);
    assert_eq!(h.state().first, 60.);
    assert!(h.state().requests[0] > 60.);
    h.update(|s, _| {
        s.extent = 70.;
        s.minimums = (100., 100.);
    });
    h.frame(1.);
    let first = h.find("split-first").unwrap().rect;
    let grip = h.find("split-handle").unwrap().rect;
    let second = h.find("split-second").unwrap().rect;
    assert_eq!(first.h, second.h);
    assert_eq!(first.h + grip.h + second.h, 70.);
    assert!(
        h.a11y("split-handle").unwrap()["states"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s == "disabled")
    );
    h.update(|s, _| {
        s.extent = f32::NAN;
        s.first = f32::INFINITY;
    });
    h.frame(1.);
    assert_eq!(h.find("split-first").unwrap().rect.h, 0.);
    assert_eq!(h.find("split-second").unwrap().rect.h, 0.);
}

#[test]
fn split_pane_no_resize_handler_is_inert() {
    let mut h = Harness::new(
        (),
        |_, cx| {
            col().child(
                SplitPane::new(
                    "split",
                    "Resize panes",
                    SplitAxis::Horizontal,
                    200.,
                    80.,
                    [col(), col()],
                )
                .minimums(30., 40.)
                .build(&Theme::new(cx.system_dark, Accent::Blue))
                .h(80.),
            )
        },
        (320., 200.),
        false,
    );
    let handle = h.a11y("split-handle").unwrap();
    assert!(
        handle["states"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s == "disabled")
    );
    let grip = h.find("split-handle").unwrap().rect;
    h.pointer_down(grip.x + 5., grip.y + 5.);
    h.pointer_move(grip.x + 30., grip.y + 5.);
    h.pointer_up(grip.x + 30., grip.y + 5.);
    h.frame(0.);
    assert_eq!(h.find("split-first").unwrap().rect.w, 80.);
}

#[test]
fn split_pane_vertical_drag_cancel_and_accessibility_value_action() {
    let mut s = host(SplitAxis::Vertical);
    s.extent = 200.;
    s.first = 60.;
    s.minimums = (40., 40.);
    let mut h = Harness::new(s, view, (640., 500.), false);
    let grip = h.find("split-handle").unwrap().rect;
    let (x, y) = (grip.x + grip.w / 2., grip.y + grip.h / 2.);
    h.pointer_down(x, y);
    h.pointer_move(x, y + 20.);
    h.frame(0.);
    assert_eq!(h.state().first, 80.);
    h.pointer_move(x, y + 35.);
    h.frame(0.);
    assert_eq!(h.state().first, 95.);
    h.key(Key::Escape);
    h.frame(0.);
    assert_eq!(h.state().first, 60.);
    assert!(h.set_a11y_value("split-handle", 120.));
    h.frame(0.);
    assert_eq!(h.state().first, 120.);
    assert_eq!(h.a11y("split-handle").unwrap()["range"][0], 120.);
    assert!(h.set_a11y_value("split-handle", 999.));
    h.frame(0.);
    assert_eq!(h.state().first, 200. - grip.h - 40.);
}
