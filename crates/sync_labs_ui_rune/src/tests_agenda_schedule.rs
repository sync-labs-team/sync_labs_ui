use super::*;
use crate::testing::{Harness, Key};

fn day(d: u8) -> CivilDate {
    CivilDate::new(2026, 12, d).unwrap()
}
fn time(h: u8, m: u8) -> CivilTime {
    CivilTime::new(h, m).unwrap()
}

fn events() -> Vec<ScheduledEvent> {
    vec![
        ScheduledEvent::new(day(18), "a", "Planning", time(9, 0), time(10, 0)).recurrence("Weekly"),
        ScheduledEvent::new(day(18), "b", "Interview", time(9, 30), time(10, 30)),
        ScheduledEvent::new(day(19), "c", "Review", time(9, 0), time(10, 0)),
        ScheduledEvent::new(day(18), "d", "Short", time(11, 59), time(12, 0)),
        ScheduledEvent::new(
            day(18),
            "partial",
            "Before window",
            time(8, 30),
            time(9, 15),
        ),
        ScheduledEvent::new(day(18), "outside", "Outside", time(7, 0), time(8, 0)),
        ScheduledEvent::new(day(18), "bad", "Invalid", time(10, 0), time(9, 0)),
        ScheduledEvent::new(day(18), "a", "Duplicate", time(11, 0), time(11, 30)),
        ScheduledEvent::new(day(18), " ", "Blank", time(11, 0), time(11, 30)),
    ]
}

struct Host {
    view: AgendaView,
    picks: Vec<String>,
}
fn view(host: &Host, cx: &Ctx) -> Node {
    AgendaSchedule::new(
        "schedule",
        "Agenda",
        host.view,
        &[day(18), day(19)],
        &events(),
        [time(9, 0), time(12, 0)],
    )
    .on_event(|s: &mut Host, id, _| s.picks.push(id.into()))
    .build(&Theme::new(cx.system_dark, Accent::Blue))
}

fn disjoint(a: Rect, b: Rect) -> bool {
    a.x + a.w <= b.x + 0.1
        || b.x + b.w <= a.x + 0.1
        || a.y + a.h <= b.y + 0.1
        || b.y + b.h <= a.y + 0.1
}

#[test]
fn scheduler_day_week_and_timeline_geometry_and_host_order() {
    for mode in [AgendaView::Day, AgendaView::Week, AgendaView::Timeline] {
        let mut h = Harness::new(
            Host {
                view: mode,
                picks: Vec::new(),
            },
            view,
            (320., 650.),
            false,
        );
        let a = h.find("schedule-event-a").unwrap().rect;
        let b = h.find("schedule-event-b").unwrap().rect;
        let short = h.find("schedule-event-d").unwrap().rect;
        let partial = h.find("schedule-event-partial").unwrap().rect;
        assert!(disjoint(a, b), "{mode:?}: {a:?} {b:?}");
        assert!(disjoint(a, partial));
        if mode == AgendaView::Timeline {
            assert!((a.w - 60.).abs() < 0.5);
            assert!(b.x > a.x);
            assert!(short.w >= 30.);
        } else {
            assert!((a.h - 60.).abs() < 0.5);
            assert!(b.y > a.y);
            assert!(short.h >= 30.);
        }
        assert_eq!(h.a11y("schedule").unwrap()["name"], "Agenda");
        let ax = h.a11y("schedule-event-a").unwrap();
        assert_eq!(ax["role"], "button");
        assert!(ax["name"].as_str().unwrap().contains("Planning"));
        assert!(ax.to_string().contains("Weekly"));
        assert!(
            h.a11y("schedule-event-partial")
                .unwrap()
                .to_string()
                .contains("08:30")
        );
        assert!(h.find("schedule-event-bad").is_none());
        assert!(h.find("schedule-event-outside").is_none());
        assert!(h.find("schedule-event- ").is_none());
        assert_eq!(
            h.all()
                .iter()
                .filter(|n| n.key == "schedule-event-a")
                .count(),
            1
        );
        assert_eq!(
            h.find("schedule-event-c").is_some(),
            mode != AgendaView::Day
        );
        for id in if mode == AgendaView::Day {
            vec!["a", "b", "d", "partial"]
        } else {
            vec!["a", "b", "c", "d", "partial"]
        } {
            h.key(Key::Tab);
            h.frame(0.);
            assert!(
                h.find(&format!("schedule-event-{id}")).unwrap().focused,
                "{mode:?} {id}"
            );
            h.key(Key::Space);
            h.frame(0.);
        }
        assert_eq!(h.state().picks.last().map(String::as_str), Some("partial"));
    }
}

#[test]
fn scheduler_passive_invalid_window_and_empty_days() {
    let h = Harness::new(
        (),
        |_, cx| {
            AgendaSchedule::new(
                "s",
                "Read only",
                AgendaView::Day,
                &[day(18)],
                &events(),
                [time(9, 0), time(12, 0)],
            )
            .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (320., 650.),
        true,
    );
    assert_eq!(h.a11y("s-event-a").unwrap()["role"], "group");
    assert!(!h.find("s-event-a").unwrap().focused);
    let invalid = Harness::new(
        (),
        |_, cx| {
            AgendaSchedule::new(
                "s",
                "Read only",
                AgendaView::Week,
                &[day(18)],
                &events(),
                [time(12, 0), time(9, 0)],
            )
            .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (320., 650.),
        false,
    );
    assert!(invalid.find("s-status").is_some());
    assert!(invalid.find("s-event-a").is_none());
    let empty = Harness::new(
        (),
        |_, cx| {
            AgendaSchedule::new(
                "s",
                "Read only",
                AgendaView::Week,
                &[],
                &events(),
                [time(9, 0), time(12, 0)],
            )
            .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (320., 650.),
        false,
    );
    assert!(empty.find("s-status").is_some());
    assert!(empty.find("s-event-a").is_none());
}
#[test]
fn scheduler_narrow_horizontal_scroll_reveals_clickable_events() {
    for mode in [AgendaView::Week, AgendaView::Timeline] {
        let mut h = Harness::new(
            Host {
                view: mode,
                picks: Vec::new(),
            },
            |host, cx| {
                let events = [
                    ScheduledEvent::new(day(18), "first", "First", time(9, 0), time(10, 0)),
                    ScheduledEvent::new(day(19), "later", "Later", time(15, 0), time(16, 0)),
                ];
                AgendaSchedule::new(
                    "schedule",
                    "Agenda",
                    host.view,
                    &[day(18), day(19)],
                    &events,
                    [time(9, 0), time(16, 0)],
                )
                .on_event(|s: &mut Host, id, _| s.picks.push(id.into()))
                .build(&Theme::new(cx.system_dark, Accent::Blue))
            },
            (240., 650.),
            false,
        );
        let later = h.find("schedule-event-later").unwrap().rect;
        assert!(later.x > 240., "{mode:?} {later:?}");
        let viewport = h.find("schedule-scroll").unwrap().rect;
        h.wheel_at(viewport.x + 100., viewport.y + 20., -1000., 0.);
        h.frame(1.);
        let later = h.find("schedule-event-later").unwrap().rect;
        assert!(
            later.x >= viewport.x && later.x + later.w <= viewport.x + viewport.w + 1.,
            "{mode:?} {later:?} {viewport:?}"
        );
        h.press("schedule-event-later");
        assert_eq!(h.state().picks, ["later"]);
    }
}
#[test]
fn scheduler_timeline_tick_labels_do_not_overlap_at_window_end() {
    let h = Harness::new(
        (),
        |_, cx| {
            AgendaSchedule::new(
                "s",
                "Schedule",
                AgendaView::Timeline,
                &[day(18)],
                &events(),
                [time(9, 0), time(15, 0)],
            )
            .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (1280., 800.),
        false,
    );
    let mut previous: Option<Rect> = None;
    for minute in (9 * 60..=15 * 60).step_by(60) {
        let tick = h.find(&format!("s-tick-{minute}")).unwrap().rect;
        if let Some(last) = previous {
            assert!(disjoint(last, tick), "{last:?}, {tick:?}");
        }
        previous = Some(tick);
    }
}
