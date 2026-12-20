use crate::button::{Act, act, ring};
use crate::theme::{colour, text_style};
use crate::{CivilDate, CivilTime, Node, Theme, Tx};
use rune as r;
use std::{collections::BTreeSet, rc::Rc};
use sync_labs_ui_tokens as tok;

// Geometry in logical points: time is one point per minute on a full-size schedule.
const RAIL: f32 = 82.;
const DAY_WIDTH: f32 = 180.;
const LANE_WIDTH: f32 = 140.;

/// Host-selected view of the prepared civil days.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgendaView {
    /// Vertical time axis for the first supplied day.
    Day,
    /// Vertical time axis for up to seven supplied days.
    Week,
    /// Horizontal time axis with one lane group for each supplied day.
    Timeline,
}

/// Host-owned event within one civil day. A recurrence label is informational.
#[derive(Clone, Debug)]
pub struct ScheduledEvent {
    date: CivilDate,
    id: String,
    label: String,
    start: CivilTime,
    end: CivilTime,
    recurrence: Option<String>,
}
impl ScheduledEvent {
    /// Define the actual event times. Blank labels fall back to the ID.
    pub fn new(
        date: CivilDate,
        id: impl Into<String>,
        label: impl Into<String>,
        start: CivilTime,
        end: CivilTime,
    ) -> Self {
        let id = id.into();
        let label = label.into();
        let label = if label.trim().is_empty() {
            id.clone()
        } else {
            label
        };
        Self {
            date,
            id,
            label,
            start,
            end,
            recurrence: None,
        }
    }

    /// Supply recurrence metadata for display, without generating occurrences.
    pub fn recurrence(mut self, label: impl Into<String>) -> Self {
        let label = label.into();
        self.recurrence = (!label.trim().is_empty()).then_some(label);
        self
    }
}

struct Placed {
    event: ScheduledEvent,
    day: usize,
    offset: f32,
    length: f32,
    lane: usize,
}

fn minutes(time: CivilTime) -> u16 {
    u16::from(time.hour()) * 60 + u16::from(time.minute())
}

/// Day, week and horizontal timeline from host-prepared events and visible days. Time windows
/// and events use same-day civil minutes, without timezone, overnight or recurrence calculations.
/// Events outside the window are omitted; partly visible events keep their original time label.
/// Blank or repeated IDs and nonpositive durations are ignored. Overlaps have deterministic lanes.
/// Short durations get the minimum button hit extent; labels retain the real start and end.
/// Source ordering defines keyboard traversal, and the host owns all actions.
///
/// ```
/// use sync_labs_ui_rune::{Accent, AgendaSchedule, AgendaView, CivilDate, CivilTime, ScheduledEvent, Theme};
/// let day = CivilDate::new(2026, 12, 19).unwrap();
/// let start = CivilTime::new(9, 0).unwrap();
/// let end = CivilTime::new(17, 0).unwrap();
/// let event = ScheduledEvent::new(day, "review", "Review", start, end);
/// let _ = AgendaSchedule::new("agenda", "Schedule", AgendaView::Day, &[day], &[event], [start, end])
///     .build(&Theme::new(false, Accent::Blue));
/// ```
pub struct AgendaSchedule {
    key: String,
    label: String,
    view: AgendaView,
    days: Vec<CivilDate>,
    events: Vec<ScheduledEvent>,
    window: [CivilTime; 2],
    event: Option<Rc<dyn Fn(String) -> Act>>,
}
impl AgendaSchedule {
    /// Choose visible days in host order and a bounded civil time window.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        view: AgendaView,
        days: &[CivilDate],
        events: &[ScheduledEvent],
        window: [CivilTime; 2],
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            view,
            days: days.to_vec(),
            events: events.to_vec(),
            window,
            event: None,
        }
    }

    /// Request the selected event by stable host ID. Without a callback events are read-only.
    pub fn on_event<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx<'_>) + 'static) -> Self {
        let f = Rc::new(f);
        self.event = Some(Rc::new(move |id| {
            let f = f.clone();
            act(move |s, tx| f(s, &id, tx))
        }));
        self
    }

    /// Render the prepared schedule using a scrollable time grid.
    pub fn build(self, theme: &Theme) -> Node {
        let q = theme.tone();
        let key = self.key;
        let [start, end] = self.window.map(minutes);
        let mut seen_days = BTreeSet::new();
        let days: Vec<_> = self
            .days
            .into_iter()
            .filter(|day| seen_days.insert(*day))
            .take(match self.view {
                AgendaView::Day => 1,
                AgendaView::Week => 7,
                AgendaView::Timeline => usize::MAX,
            })
            .collect();
        let mut root = r::col()
            .key(key.clone())
            .role("group")
            .label(self.label)
            .w_full()
            .gap(tok::SPACE.s);
        if start >= end || days.is_empty() {
            let status = if start >= end {
                "Intervalo inválido"
            } else {
                "Sem dias"
            };
            return Node::from_el(
                root.child(
                    r::text(status)
                        .key(format!("{key}-status"))
                        .role("status")
                        .color(colour(q.text2)),
                ),
            );
        }
        let min_hit = tok::SIZE.round_button;
        let extent = f32::from(end - start).max(min_hit);
        let scale = extent / f32::from(end - start);
        let offset = |minute: u16| f32::from(minute - start) * scale;
        let mut seen_ids = BTreeSet::new();
        let mut events: Vec<_> = self
            .events
            .into_iter()
            .filter_map(|event| {
                let day = days.iter().position(|day| *day == event.date)?;
                let (a, b) = (minutes(event.start).max(start), minutes(event.end).min(end));
                if a >= b || event.id.trim().is_empty() || !seen_ids.insert(event.id.clone()) {
                    return None;
                }
                let length = (offset(b) - offset(a)).max(min_hit).min(extent);
                Some(Placed {
                    event,
                    day,
                    offset: offset(a).min(extent - length),
                    length,
                    lane: 0,
                })
            })
            .collect();
        let mut ordered: Vec<_> = (0..events.len()).collect();
        ordered.sort_by(|&a, &b| {
            events[a]
                .day
                .cmp(&events[b].day)
                .then(events[a].offset.total_cmp(&events[b].offset))
                .then(events[a].length.total_cmp(&events[b].length))
                .then(a.cmp(&b))
        });
        let mut lanes = vec![Vec::<f32>::new(); days.len()];
        for i in ordered {
            let event = &mut events[i];
            let ends = &mut lanes[event.day];
            event.lane = ends
                .iter()
                .position(|end| *end <= event.offset)
                .unwrap_or(ends.len());
            let end = event.offset + event.length;
            if event.lane == ends.len() {
                ends.push(end);
            } else {
                ends[event.lane] = end;
            }
        }
        let vertical = self.view != AgendaView::Timeline;
        let gap = tok::SPACE.xs;
        let mut sizes = Vec::with_capacity(days.len());
        let mut origins = Vec::with_capacity(days.len());
        let mut total = 0.;
        for lane in &lanes {
            let count = lane.len().max(1) as f32;
            origins.push(total);
            let size = if vertical {
                (count * LANE_WIDTH).max(DAY_WIDTH)
            } else {
                count * (min_hit + gap)
            };
            sizes.push(size);
            total += size;
        }
        let header = min_hit;
        let (width, height) = if vertical {
            (RAIL + total, header + extent)
        } else {
            (RAIL + extent, header + total)
        };
        let mut grid = r::col().key(format!("{key}-grid")).w(width).h(height);
        let text = |content: String| {
            r::text(content)
                .font(text_style(tok::TYPE.caption))
                .color(colour(q.text2))
                .a11y_hidden()
        };
        let line = |x, y, w, h| {
            r::el()
                .absolute(x, y)
                .size(w, h)
                .fill(colour(q.sep))
                .a11y_hidden()
        };
        let mut last_label = -RAIL;
        for minute in start..=end {
            if minute != start && minute != end && minute % 60 != 0 {
                continue;
            }
            let at = offset(minute);
            let label = format!("{:02}:{:02}", minute / 60, minute % 60);
            if vertical {
                grid = grid.child(line(RAIL, header + at, total, 1.));
                if at - last_label >= 20. {
                    grid = grid.child(
                        text(label)
                            .absolute(0., (header + at - 8.).min(height - 20.))
                            .w(RAIL),
                    );
                    last_label = at;
                }
            } else {
                grid = grid.child(line(RAIL + at, header, 1., total));
                // Compare actual label positions after clamping the final tick.
                let label_width = 40.;
                let x = (RAIL + at - label_width / 2.).min(width - label_width);
                if x - last_label >= label_width {
                    grid = grid.child(
                        text(label)
                            .key(format!("{key}-tick-{minute}"))
                            .absolute(x, 0.)
                            .w(label_width),
                    );
                    last_label = x;
                }
            }
        }
        for (i, day) in days.iter().enumerate() {
            let label = text(day.display());
            if vertical {
                grid = grid.child(line(RAIL + origins[i], 0., 1., height)).child(
                    label
                        .absolute(RAIL + origins[i] + gap, 0.)
                        .w(sizes[i] - gap),
                );
            } else {
                grid = grid
                    .child(line(0., header + origins[i], width, 1.))
                    .child(label.absolute(0., header + origins[i] + gap).w(RAIL));
            }
        }
        for placed in events {
            let event = placed.event;
            let lane = placed.lane as f32;
            let (x, y, w, h) = if vertical {
                let cell = sizes[placed.day] / lanes[placed.day].len().max(1) as f32;
                (
                    RAIL + origins[placed.day] + lane * cell + gap / 2.,
                    header + placed.offset,
                    cell - gap,
                    placed.length,
                )
            } else {
                (
                    RAIL + placed.offset,
                    header + origins[placed.day] + lane * (min_hit + gap),
                    placed.length,
                    min_hit,
                )
            };
            let value = format!(
                "{} {}–{}",
                event.date.display(),
                event.start.display(),
                event.end.display()
            );
            let mut card = r::col()
                .key(format!("{key}-event-{}", event.id))
                .label(event.label.clone())
                .a11y_value(value.clone())
                .absolute(x, y)
                .size(w, h)
                .padding(gap)
                .radius(tok::RADIUS.control)
                .clip_rounded(tok::RADIUS.control)
                .fill(colour(q.fill2))
                .border(1., colour(q.sep))
                .child(
                    r::text(event.label)
                        .font(text_style(tok::TYPE.callout))
                        .color(colour(q.text))
                        .truncate()
                        .shrink()
                        .min_w(0.)
                        .a11y_hidden(),
                );
            if w >= 100. && h >= 48. {
                card = card.child(text(value).wrap_anywhere().shrink());
            }
            if let Some(recurrence) = event.recurrence {
                card = card.description(recurrence.clone());
                if w >= 100. && h >= 70. {
                    card = card.child(text(recurrence).wrap_anywhere().shrink());
                }
            }
            card = if let Some(pick) = &self.event {
                pick(event.id).apply(ring(card.role("button"), theme, -2.))
            } else {
                card.role("group")
            };
            grid = grid.child(card);
        }
        root = root.child(
            r::text(format!(
                "{}–{}",
                self.window[0].display(),
                self.window[1].display()
            ))
            .color(colour(q.text2))
            .font(text_style(tok::TYPE.caption)),
        );
        Node::from_el(
            root.child(
                r::col()
                    .key(format!("{key}-scroll"))
                    .w_full()
                    .scroll_x()
                    .child(grid),
            ),
        )
    }
}
