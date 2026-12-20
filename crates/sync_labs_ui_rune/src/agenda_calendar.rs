use crate::button::{Act, act, ring};
use crate::theme::{colour, text_style};
use crate::{Node, Theme, Tx};
use rune as r;
use std::{collections::HashSet, rc::Rc};
use sync_labs_ui_core::date::CivilDate;
use sync_labs_ui_tokens as tok;

/// Day cell radius (v2-i-feedback agenda-calendar option 2, `.agenda-day{border-radius:3px;min-height:34px}`): not a token.
pub(crate) const DAY_RADIUS: f32 = 3.;
/// Day cell minimum height (v2-i-feedback agenda-calendar option 2, `.agenda-day{border-radius:3px;min-height:34px}`): not a token.
pub(crate) const DAY_MIN_HEIGHT: f32 = 34.;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WeekStart {
    #[default]
    Sunday,
    Monday,
}
#[derive(Clone, Debug)]
pub struct AgendaEvent {
    pub date: CivilDate,
    pub id: String,
    pub label: String,
}
impl AgendaEvent {
    pub fn new(date: CivilDate, id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            date,
            id: id.into(),
            label: label.into(),
        }
    }
}
type DatePick = Rc<dyn Fn(CivilDate) -> Act>;
type EventPick = Rc<dyn Fn(String) -> Act>;
fn date_pick<S: 'static>(f: impl Fn(&mut S, CivilDate, &mut Tx<'_>) + 'static) -> DatePick {
    let f = Rc::new(f);
    Rc::new(move |date| {
        let f = f.clone();
        act(move |s, tx| f(s, date, tx))
    })
}
/// A civil month grid and host-ordered events for its selected day. Reuses the civil-date
/// validation from the form primitives; no clock, agenda service or reminder side effects.
/// ```
/// use sync_labs_ui_rune::{AgendaCalendar,CivilDate,Theme,Accent};
/// let _=AgendaCalendar::new("agenda",CivilDate::new(2024,2,1).unwrap(),&[]).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct AgendaCalendar {
    key: String,
    month: CivilDate,
    events: Vec<AgendaEvent>,
    selected: Option<CivilDate>,
    week_start: WeekStart,
    month_pick: Option<DatePick>,
    pick: Option<DatePick>,
    event: Option<EventPick>,
}
impl AgendaCalendar {
    pub fn new(key: impl Into<String>, month: CivilDate, events: &[AgendaEvent]) -> Self {
        Self {
            key: key.into(),
            month,
            events: events.to_vec(),
            selected: None,
            week_start: WeekStart::Sunday,
            month_pick: None,
            pick: None,
            event: None,
        }
    }
    /// Sunday by default, matching candidate 1; the host may choose Monday.
    pub fn week_start(mut self, start: WeekStart) -> Self {
        self.week_start = start;
        self
    }
    pub fn selected(mut self, day: Option<CivilDate>) -> Self {
        self.selected = day;
        self
    }
    pub fn on_month<S: 'static>(
        mut self,
        f: impl Fn(&mut S, CivilDate, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.month_pick = Some(date_pick(f));
        self
    }
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, CivilDate, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.pick = Some(date_pick(f));
        self
    }
    pub fn on_event<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.event = Some(Rc::new(move |id| {
            let f = f.clone();
            act(move |s, tx| f(s, id.clone(), tx))
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key;
        let month = CivilDate::new(self.month.year(), self.month.month(), 1).unwrap();
        let days = CivilDate::days_in_month(month.year(), month.month()).unwrap();
        let month_name = [
            "Janeiro",
            "Fevereiro",
            "Março",
            "Abril",
            "Maio",
            "Junho",
            "Julho",
            "Agosto",
            "Setembro",
            "Outubro",
            "Novembro",
            "Dezembro",
        ][usize::from(month.month() - 1)];
        let month_label = format!("{month_name} de {}", month.year());
        let btn = |suffix: &str, name: &str, glyph: &str, next: Option<CivilDate>| {
            let mut el = r::row()
                .key(format!("{key}-{suffix}"))
                .role("button")
                .label(name)
                .size(32., 32.)
                .radius(tok::RADIUS.control)
                .center()
                .fill(colour(q.fill))
                .child(r::text(glyph).color(colour(q.text)).a11y_hidden());
            if let (Some(next), Some(f)) = (next, &self.month_pick) {
                el = f(next).apply(ring(el, t, -2.));
            } else {
                el = el.disabled(true);
            }
            el
        };
        let mut root = r::col()
            .key(key.clone())
            .role("group")
            .label("Agenda")
            .w_full()
            .gap(tok::SPACE.s)
            .child(
                r::row()
                    .w_full()
                    .center_y()
                    .gap(tok::SPACE.s)
                    .child(btn("prev", "Mês anterior", "‹", month.next_month(false)))
                    .child(
                        r::text(month_label.clone())
                            .font(text_style(tok::TYPE.section))
                            .color(colour(q.text))
                            .grow(1.)
                            .shrink()
                            .wrap(),
                    )
                    .child(btn("next", "Próximo mês", "›", month.next_month(true))),
            );
        let mut grid = r::col()
            .key(format!("{key}-grid"))
            .role("grid")
            .label(month_label)
            .focus_group()
            .w_full()
            .gap(tok::SPACE.xxs);
        let weekdays = match self.week_start {
            WeekStart::Sunday => ["Dom", "Seg", "Ter", "Qua", "Qui", "Sex", "Sáb"],
            WeekStart::Monday => ["Seg", "Ter", "Qua", "Qui", "Sex", "Sáb", "Dom"],
        };
        grid = grid.child(
            r::row()
                .w_full()
                .equal_columns(7)
                .children(weekdays.into_iter().map(|name| {
                    r::row()
                        .center()
                        .child(
                            r::text(name)
                                .font(text_style(tok::TYPE.caption))
                                .color(colour(q.text2)),
                        )
                        .a11y_hidden()
                })),
        );
        let mut seen = HashSet::new();
        let events: Vec<_> = self
            .events
            .into_iter()
            .filter(|v| !v.id.is_empty() && seen.insert(v.id.clone()))
            .collect();
        let first = usize::from(match self.week_start {
            WeekStart::Sunday => (month.weekday() + 1) % 7,
            WeekStart::Monday => month.weekday(),
        });
        for week in 0..(first + usize::from(days)).div_ceil(7) {
            let mut row = r::row()
                .role("row")
                .w_full()
                .equal_columns(7)
                .gap(tok::SPACE.xxs);
            for day_index in week * 7..week * 7 + 7 {
                if day_index < first || day_index >= first + usize::from(days) {
                    row = row.child(r::el().h(DAY_MIN_HEIGHT).a11y_hidden());
                    continue;
                }
                let day = (day_index - first + 1) as u8;
                let date = CivilDate::new(month.year(), month.month(), day).unwrap();
                let n = events.iter().filter(|e| e.date == date).count();
                let selected = self.selected == Some(date);
                let mut cell = r::col()
                    .key(format!("{key}-day-{day}"))
                    .role("gridcell")
                    .label(format!("{} · {n} eventos", date.display()))
                    .focus_selected(selected)
                    .a11y_value(format!("{n} eventos"))
                    .min_h(DAY_MIN_HEIGHT)
                    .radius(DAY_RADIUS)
                    .border(1., colour(q.sep))
                    .center()
                    .gap(1.)
                    .fill(colour(if selected { q.fill2 } else { q.card }))
                    .child(
                        r::text(day.to_string())
                            .font(text_style(tok::TYPE.body))
                            .color(colour(if selected && t.dark() {
                                q.accent_text
                            } else {
                                q.text
                            }))
                            .a11y_hidden(),
                    );
                if n > 0 {
                    cell = cell.child(
                        r::text(n.to_string())
                            .font(text_style(tok::TYPE.caption))
                            .color(colour(if selected && !t.dark() {
                                q.text
                            } else {
                                q.accent_text
                            }))
                            .a11y_hidden(),
                    );
                }
                if let Some(f) = &self.pick {
                    let prefix = key.clone();
                    cell = f(date).apply(ring(cell, t, -2.)).on_key_any(move |ev, tx| {
                        let target = match ev.key {
                            r::Key::Left => i16::from(day) - 1,
                            r::Key::Right => i16::from(day) + 1,
                            r::Key::Up => i16::from(day) - 7,
                            r::Key::Down => i16::from(day) + 7,
                            r::Key::Home => 1,
                            r::Key::End => i16::from(days),
                            _ => return false,
                        };
                        if (1..=i16::from(days)).contains(&target) {
                            tx.focus(format!("{prefix}-day-{target}"), true);
                        }
                        true
                    });
                }
                row = row.child(cell);
            }
            grid = grid.child(row);
        }
        root = root.child(grid);
        let selected = self
            .selected
            .filter(|d| d.year() == month.year() && d.month() == month.month());
        let mut list = r::col()
            .key(format!("{key}-events"))
            .role("list")
            .label("Eventos do dia")
            .w_full()
            .gap(tok::SPACE.xs);
        if let Some(d) = selected {
            list = list.child(
                r::text(format!("Eventos de {}", d.display()))
                    .font(text_style(tok::TYPE.callout_strong))
                    .color(colour(q.text)),
            );
            let mut count = 0;
            for e in events.into_iter().filter(|e| e.date == d) {
                count += 1;
                let mut el = r::row()
                    .key(format!("{key}-event-{}", e.id))
                    .role("listitem")
                    .label(e.label.clone())
                    .min_h(32.)
                    .padding(tok::SPACE.xs)
                    .radius(tok::RADIUS.control)
                    .child(r::text(e.label).color(colour(q.text)).wrap());
                if let Some(f) = &self.event {
                    el = f(e.id).apply(ring(el.role("button"), t, -2.));
                }
                list = list.child(el);
            }
            if count == 0 {
                list = list.child(
                    r::text("Sem eventos neste dia")
                        .role("status")
                        .color(colour(q.text2)),
                );
            }
        } else {
            list = list.child(
                r::text("Selecione um dia")
                    .role("status")
                    .color(colour(q.text2)),
            );
        }
        root = root.child(list);
        Node::from_el(root)
    }
}
