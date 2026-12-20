use crate::button::{act, ring};
use crate::theme::{colour, text_style};
use crate::{Button, Node, TextEdit, TextField, Theme, Tx};
use rune as r;
use std::rc::Rc;
pub use sync_labs_ui_core::date::CivilDate;
use sync_labs_ui_tokens as tok;

type Draft<'a> = (
    &'a TextEdit,
    Box<dyn FnOnce(TextField, Button, Option<CivilDate>, Option<CivilDate>) -> (TextField, Button)>,
);

/// App-owned civil date and displayed month, constrained to optional inclusive bounds.
/// ```
/// use sync_labs_ui_rune::{DatePicker,CivilDate,Theme,Accent};
/// let month=CivilDate::new(2024,2,1).unwrap();
/// let _=DatePicker::new("date","Date",None,month).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct DatePicker<'a> {
    key: String,
    label: String,
    date: Option<CivilDate>,
    month: CivilDate,
    min: Option<CivilDate>,
    max: Option<CivilDate>,
    open: bool,
    disabled: bool,
    toggle: Option<Box<dyn FnOnce(r::El, bool) -> r::El>>,
    close: Option<Box<dyn FnOnce(r::El) -> r::El>>,
    pick: Option<Rc<dyn Fn(r::El, CivilDate) -> r::El>>,
    move_month: Option<Rc<dyn Fn(Button, CivilDate) -> Button>>,
    draft: Option<Draft<'a>>,
}
impl<'a> DatePicker<'a> {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        date: Option<CivilDate>,
        month: CivilDate,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            date,
            month,
            min: None,
            max: None,
            open: false,
            disabled: false,
            toggle: None,
            close: None,
            pick: None,
            move_month: None,
            draft: None,
        }
    }
    pub fn min(mut self, date: CivilDate) -> Self {
        self.min = Some(date);
        self
    }
    pub fn max(mut self, date: CivilDate) -> Self {
        self.max = Some(date);
        self
    }
    pub fn open(mut self, on: bool) -> Self {
        self.open = on;
        self
    }
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    pub fn on_toggle<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        let g = f.clone();
        let key = self.key.clone();
        self.toggle = Some(Box::new(move |el, open| {
            act(move |s: &mut S, tx| f(s, !open, tx)).apply(el)
        }));
        self.close = Some(Box::new(move |el| {
            el.on_key(move |s: &mut S, ev, tx| {
                if ev.key != r::Key::Escape {
                    return false;
                }
                let mut tx = Tx::new(tx);
                g(s, false, &mut tx);
                tx.focus(&key);
                true
            })
        }));
        self
    }
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, CivilDate, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.pick = Some(Rc::new(move |el, date| {
            let f = f.clone();
            act(move |s: &mut S, tx| f(s, date, tx)).apply(el)
        }));
        self
    }
    pub fn on_month<S: 'static>(
        mut self,
        f: impl Fn(&mut S, CivilDate, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.move_month = Some(Rc::new(move |button, date| {
            let f = f.clone();
            button.on_press(move |s: &mut S, tx| f(s, date, tx))
        }));
        self
    }
    /// An app-owned date draft. Apply commits only a parsed date within bounds.
    pub fn draft<S: 'static>(
        mut self,
        edit: &'a TextEdit,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static,
        f: impl Fn(&mut S, CivilDate, &mut Tx<'_>) + 'static,
    ) -> Self {
        let access = Rc::new(access);
        let a = access.clone();
        self.draft = Some((
            edit,
            Box::new(move |field, button, min, max| {
                let button = button.on_press(move |s: &mut S, tx| {
                    if let Some(date) = CivilDate::parse(access(s).text())
                        .filter(|d| min.is_none_or(|m| *d >= m) && max.is_none_or(|m| *d <= m))
                    {
                        f(s, date, tx)
                    }
                });
                (field.on_edit(move |s| a(s)), button)
            }),
        ));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key;
        let open = self.open && !self.disabled;
        let value = self
            .date
            .map(CivilDate::display)
            .unwrap_or_else(|| "Choose a date".into());
        let mut trigger = r::row()
            .key(key.clone())
            .role("combobox")
            .label(self.label)
            .a11y_value(value.clone())
            .expanded(open)
            .controls(format!("{key}-calendar"))
            .w_full()
            .padding(tok::SPACE.m)
            .radius(tok::RADIUS.check)
            .border(1., colour(q.text2))
            .fill(colour(q.fill))
            .child(r::text(value).color(colour(q.text)));
        if self.disabled {
            trigger = trigger.disabled(true)
        } else {
            trigger = ring(trigger, t, 2.);
            if let Some(f) = self.toggle {
                trigger = f(trigger, open)
            }
        }
        let mut wrap = r::col().w_full().gap(tok::SPACE.s).child(trigger);
        if open {
            if let Some((edit, bind)) = self.draft {
                let valid = CivilDate::parse(edit.text()).is_some_and(|d| {
                    self.min.is_none_or(|m| d >= m) && self.max.is_none_or(|m| d <= m)
                });
                let mut field =
                    TextField::new(format!("{key}-draft"), edit, false).label("Date DD/MM/YYYY");
                if !valid && !edit.text().is_empty() {
                    field = field.error("Invalid date")
                }
                let button = Button::row(format!("{key}-apply"), "Apply").disabled(!valid);
                let (field, button) = bind(field, button, self.min, self.max);
                wrap = wrap.child(field.build(t).el).child(button.build(t).el);
            }
            let mut header = r::row().w_full().center_y().gap(tok::SPACE.s);
            for (forward, label, suffix) in [(false, "Previous", "prev"), (true, "Next", "next")] {
                let adjacent = self.month.next_month(forward);
                let mut btn = Button::row(format!("{key}-{suffix}"), label)
                    .disabled(adjacent.is_none() || self.move_month.is_none());
                if let (Some(date), Some(f)) = (adjacent, &self.move_month) {
                    btn = f(btn, date)
                }
                if forward {
                    header = header.child(
                        r::text(format!(
                            "{:02}/{:04}",
                            self.month.month(),
                            self.month.year()
                        ))
                        .color(colour(q.text))
                        .grow(1.),
                    );
                }
                header = header.child(btn.build(t).el.w(82.));
            }
            let offset = usize::from(
                CivilDate::new(self.month.year(), self.month.month(), 1)
                    .unwrap()
                    .weekday(),
            );
            let days = CivilDate::days_in_month(self.month.year(), self.month.month()).unwrap();
            let mut grid = r::col()
                .key(format!("{key}-calendar"))
                .role("grid")
                .label("Calendar days")
                .row_count((offset + usize::from(days)).div_ceil(7) + 1)
                .column_count(7)
                .radius(tok::RADIUS.control)
                .focus_group()
                .w_full()
                .gap(tok::SPACE.xs);
            let headings = r::row()
                .key(format!("{key}-weekdays"))
                .role("row")
                .row_index(1)
                .w_full()
                .equal_columns(7)
                .children(
                    [
                        ("M", "Monday"),
                        ("T", "Tuesday"),
                        ("W", "Wednesday"),
                        ("T", "Thursday"),
                        ("F", "Friday"),
                        ("S", "Saturday"),
                        ("S", "Sunday"),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(i, (short, name))| {
                        r::row()
                            .key(format!("{key}-weekday-{i}"))
                            .role("columnheader")
                            .label(name)
                            .column_index(i + 1)
                            .grid_cell(i)
                            .center()
                            .child(r::text(short).color(colour(q.text2)).a11y_hidden())
                    }),
                );
            grid = grid.child(headings);
            let mut week_index = 2;
            let week_row = |index| {
                r::row()
                    .key(format!("{key}-week-{index}"))
                    .role("row")
                    .row_index(index)
                    .w_full()
                    .equal_columns(7)
                    .gap(tok::SPACE.xs)
            };
            let mut week = week_row(week_index);
            for day in 1..=days {
                let date = CivilDate::new(self.month.year(), self.month.month(), day).unwrap();
                let valid =
                    self.min.is_none_or(|m| date >= m) && self.max.is_none_or(|m| date <= m);
                let selected = self.date == Some(date);
                let cell = (offset + usize::from(day) - 1) % 7;
                if cell == 0 && day > 1 {
                    grid = grid.child(week);
                    week_index += 1;
                    week = week_row(week_index);
                }
                let mut el = r::row()
                    .key(format!("{key}-day-{day}"))
                    .role("gridcell")
                    .label(format!(
                        "{} {} {}",
                        day,
                        [
                            "January",
                            "February",
                            "March",
                            "April",
                            "May",
                            "June",
                            "July",
                            "August",
                            "September",
                            "October",
                            "November",
                            "December"
                        ][usize::from(date.month() - 1)],
                        date.year()
                    ))
                    .focus_selected(selected)
                    .grid_cell(cell)
                    .column_index(cell + 1)
                    .h(38.)
                    .center()
                    .radius(tok::RADIUS.control)
                    .border(1., colour(q.sep))
                    .fill(colour(if selected { q.fill2 } else { q.card }))
                    .child(
                        r::text(day.to_string())
                            .font(text_style(tok::TYPE.body))
                            .color(colour(q.text))
                            .a11y_hidden(),
                    );
                if !valid || self.pick.is_none() {
                    el = el.disabled(true)
                } else if let Some(f) = &self.pick {
                    let prefix = key.clone();
                    let month = self.month;
                    let min = self.min;
                    let max = self.max;
                    el = f(ring(el, t, 1.), date).on_key_any(move |ev, tx| {
                        let delta = match ev.key {
                            r::Key::Left => -1,
                            r::Key::Right => 1,
                            r::Key::Up => -7,
                            r::Key::Down => 7,
                            _ => return false,
                        };
                        if let Ok(next) = u8::try_from(i16::from(day) + delta)
                            && let Some(d) = CivilDate::new(month.year(), month.month(), next)
                            && min.is_none_or(|m| d >= m)
                            && max.is_none_or(|m| d <= m)
                        {
                            tx.focus(format!("{prefix}-day-{next}"), true)
                        }
                        true
                    })
                }
                week = week.child(el)
            }
            wrap = wrap.child(header).child(grid.child(week))
        }
        if open && let Some(close) = self.close {
            wrap = close(wrap);
        }
        Node::from_el(wrap)
    }
}
