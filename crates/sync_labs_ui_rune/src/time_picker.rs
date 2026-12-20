use crate::button::{act, ring};
use crate::theme::{colour, text_style};
use crate::{Button, Node, TextEdit, TextField, Theme, Tx};
use rune as r;
use std::rc::Rc;
pub use sync_labs_ui_core::date::CivilTime;
use sync_labs_ui_tokens as tok;
type Drafts<'a> = (
    &'a TextEdit,
    &'a TextEdit,
    Box<dyn FnOnce(TextField, TextField, Button) -> (TextField, TextField, Button)>,
);

/// A 24-hour, minute-precision picker. Every explicit hour/minute pick proposes a complete time.
/// ```
/// use sync_labs_ui_rune::{TimePicker,CivilTime,Theme,Accent};
/// let _=TimePicker::new("time","Time",CivilTime::new(9,30)).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct TimePicker<'a> {
    key: String,
    label: String,
    time: Option<CivilTime>,
    open: bool,
    disabled: bool,
    toggle: Option<Box<dyn FnOnce(r::El, bool) -> r::El>>,
    close: Option<Box<dyn FnOnce(r::El) -> r::El>>,
    drafts: Option<Drafts<'a>>,
    pick: Option<Rc<dyn Fn(r::El, CivilTime) -> r::El>>,
    draft_pick: Option<Rc<dyn Fn(r::El, CivilTime) -> r::El>>,
}
impl<'a> TimePicker<'a> {
    pub fn new(key: impl Into<String>, label: impl Into<String>, time: Option<CivilTime>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            time,
            open: false,
            disabled: false,
            toggle: None,
            close: None,
            drafts: None,
            pick: None,
            draft_pick: None,
        }
    }
    pub fn open(mut self, b: bool) -> Self {
        self.open = b;
        self
    }
    pub fn disabled(mut self, b: bool) -> Self {
        self.disabled = b;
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
        f: impl Fn(&mut S, CivilTime, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.pick = Some(Rc::new(move |el, time| {
            let f = f.clone();
            act(move |s: &mut S, tx| f(s, time, tx)).apply(el)
        }));
        self
    }
    /// Bind separate HH and MM editors. Apply or Return commits the valid complete draft.
    pub fn drafts<S: 'static>(
        mut self,
        hour: &'a TextEdit,
        minute: &'a TextEdit,
        h: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static,
        m: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static,
        f: impl Fn(&mut S, CivilTime, &mut Tx<'_>) + 'static,
    ) -> Self {
        let h = Rc::new(h);
        let m = Rc::new(m);
        let f = Rc::new(f);
        let (dh, dm) = (h.clone(), m.clone());
        self.draft_pick = Some(Rc::new(move |el, time| {
            let h = dh.clone();
            let m = dm.clone();
            act(move |s: &mut S, _| {
                h(s).set_text(&format!("{:02}", time.hour()));
                m(s).set_text(&format!("{:02}", time.minute()));
            })
            .apply(el)
        }));
        self.drafts = Some((
            hour,
            minute,
            Box::new(move |a, b, button| {
                let ah = h.clone();
                let bm = m.clone();
                let sh = h.clone();
                let sm = m.clone();
                let commit = Rc::new(move |s: &mut S, tx: &mut Tx<'_>| {
                    let hour = sh(s).text().to_owned();
                    let minute = sm(s).text().to_owned();
                    if let Some(time) = CivilTime::parse(&format!("{hour}:{minute}")) {
                        f(s, time, tx)
                    }
                });
                let (enter_h, enter_m, apply) = (commit.clone(), commit.clone(), commit);
                (
                    a.on_edit(move |s: &mut S| ah(s))
                        .on_submit(move |s, tx| enter_h(s, tx)),
                    b.on_edit(move |s: &mut S| bm(s))
                        .on_submit(move |s, tx| enter_m(s, tx)),
                    button.on_press(move |s: &mut S, tx| apply(s, tx)),
                )
            }),
        ));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key;
        let open = self.open && !self.disabled;
        let value = self
            .time
            .map(CivilTime::display)
            .unwrap_or_else(|| "Choose a time".into());
        let mut trigger = r::row()
            .key(key.clone())
            .role("combobox")
            .label(self.label)
            .a11y_value(value.clone())
            .expanded(open)
            .controls(format!("{key}-options"))
            .w_full()
            .padding(tok::SPACE.m)
            .radius(tok::RADIUS.field)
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
            let draft_time = self
                .drafts
                .as_ref()
                .and_then(|(h, m, _)| CivilTime::parse(&format!("{}:{}", h.text(), m.text())));
            let current = draft_time
                .or(self.time)
                .unwrap_or(CivilTime::new(0, 0).unwrap());
            let has_draft = self.drafts.is_some();
            let mut choices = r::col()
                .key(format!("{key}-options"))
                .w_full()
                .gap(tok::SPACE.s);
            if let Some((hour, minute, bind)) = self.drafts {
                let valid =
                    CivilTime::parse(&format!("{}:{}", hour.text(), minute.text())).is_some();
                let mut h = TextField::new(format!("{key}-hour-draft"), hour, false).label("Hour");
                let mut m =
                    TextField::new(format!("{key}-minute-draft"), minute, false).label("Minute");
                // A still-empty draft is incomplete. Only a populated invalid member
                // has a validation error, independently from its valid companion.
                if !hour.text().is_empty()
                    && CivilTime::parse(&format!("{}:00", hour.text())).is_none()
                {
                    const ERROR: &str = "Use HH (00-23)";
                    h = h
                        .error(ERROR)
                        .map_input(|el| el.invalid(true).description(ERROR));
                }
                if !minute.text().is_empty()
                    && CivilTime::parse(&format!("00:{}", minute.text())).is_none()
                {
                    const ERROR: &str = "Use MM (00-59)";
                    m = m
                        .error(ERROR)
                        .map_input(|el| el.invalid(true).description(ERROR));
                }
                let apply = Button::primary_row(format!("{key}-apply"), "Apply").disabled(!valid);
                let (h, m, apply) = bind(h, m, apply);
                let mut step = r::row().w_full().gap(tok::SPACE.s);
                for (delta, suffix, label) in [
                    (-1, "minus", "Decrease minute"),
                    (1, "plus", "Increase minute"),
                ] {
                    let next = current.step_minutes(delta);
                    let enabled = valid && next != current;
                    let mut el =
                        Button::row(format!("{key}-{suffix}"), if delta < 0 { "−" } else { "+" })
                            .disabled(!enabled)
                            .build(t)
                            .el
                            .label(label)
                            .w(48.)
                            .center()
                            .radius(tok::RADIUS.control)
                            .fill(colour(q.card))
                            .border(1., colour(q.sep));
                    if enabled && let Some(p) = &self.draft_pick {
                        el = p(el, next)
                    }
                    step = step.child(el);
                }
                let draft = |field: TextField, label: &str| {
                    r::col()
                        .grow(1.)
                        .shrink()
                        .min_w(0.)
                        .gap(tok::SPACE.xs)
                        .child(
                            r::text(label)
                                .font(text_style(tok::TYPE.callout_strong))
                                .color(colour(q.text2))
                                .a11y_hidden(),
                        )
                        .child(
                            field
                                .map_input(|el| {
                                    el.align(r::Align::Center)
                                        .font(text_style(tok::TYPE.clock_l))
                                        .h(tok::TYPE.clock_l.line)
                                })
                                .build(t)
                                .el,
                        )
                };
                choices = choices
                    .child(
                        r::row()
                            .w_full()
                            .padding(tok::SPACE.l)
                            .radius(tok::RADIUS.card)
                            .fill(colour(q.side))
                            .items_start()
                            .gap(tok::SPACE.s)
                            .child(draft(h, "Hour"))
                            .child(
                                r::text(":")
                                    .key(format!("{key}-separator"))
                                    .font(text_style(tok::TYPE.clock_l))
                                    .color(colour(q.text))
                                    .mt(tok::TYPE.callout.line + tok::SPACE.xs + tok::SPACE.s)
                                    .a11y_hidden(),
                            )
                            .child(draft(m, "Minute")),
                    )
                    .child(step.child(apply.build(t).el.w(120.)));
            }
            for (hour, limit, label, suffix) in
                [(true, 24, "Hour", "hour"), (false, 60, "Minute", "minute")]
            {
                let mut group = r::row()
                    .role("listbox")
                    .label(label)
                    .focus_group()
                    .w_full()
                    .flex_wrap()
                    .gap(tok::SPACE.xs);
                for v in 0..limit {
                    let time = if hour {
                        CivilTime::new(v, current.minute()).unwrap()
                    } else {
                        CivilTime::new(current.hour(), v).unwrap()
                    };
                    let selected = (draft_time.is_some() || !has_draft && self.time.is_some())
                        && if hour {
                            current.hour() == v
                        } else {
                            current.minute() == v
                        };
                    let mut option = r::row()
                        .key(format!("{key}-{suffix}-{v}"))
                        .role("option")
                        .label(format!("{label} {v:02}"))
                        .focus_selected(selected)
                        .size(38., 32.)
                        .center()
                        .radius(tok::RADIUS.control)
                        .fill(colour(if selected { q.fill2 } else { q.card }))
                        .child(
                            r::text(format!("{v:02}"))
                                .color(colour(q.text))
                                .a11y_hidden(),
                        );
                    if let Some(p) = if has_draft {
                        &self.draft_pick
                    } else {
                        &self.pick
                    } {
                        option = p(ring(option, t, 1.), time)
                    } else {
                        option = option.disabled(true)
                    }
                    group = group.child(option)
                }
                choices = choices.child(r::text(label).color(colour(q.text2))).child(
                    r::col()
                        .w_full()
                        .max_h(160.)
                        .scroll(r::ScrollSpec {
                            stick_bottom: false,
                        })
                        .child(group),
                )
            }
            wrap = wrap.child(choices)
        }
        if open && let Some(close) = self.close {
            wrap = close(wrap);
        }
        Node::from_el(wrap)
    }
}
