use crate::button::{act, ring};
use crate::theme::{colour, text_style};
use crate::{Node, Theme, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;

pub(crate) fn option_row(
    key: String,
    label: String,
    selected: bool,
    highlighted: bool,
    t: &Theme,
) -> r::El {
    let q = t.tone();
    ring(
        r::row()
            .key(key)
            .role("option")
            .label(label.clone())
            .focus_selected(selected)
            .w_full()
            .padding(tok::SPACE.s)
            .radius(tok::RADIUS.row)
            .fill(colour(if selected || highlighted {
                q.fill2
            } else {
                q.card
            }))
            .child(
                r::text(label)
                    .font(text_style(if highlighted {
                        tok::TYPE.body_strong
                    } else {
                        tok::TYPE.body
                    }))
                    .color(colour(if highlighted { q.accent_text } else { q.text }))
                    .wrap()
                    .a11y_hidden(),
            ),
        t,
        2.,
    )
}
/// Select from discrete choices; opening does not commit a new value.
/// ```
/// use sync_labs_ui_rune::{Select,Theme,Accent};
/// let _ = Select::new("select","Area", &["Design","QA"]).current(Some(0)).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Select {
    key: String,
    label: String,
    items: Vec<String>,
    current: Option<usize>,
    open: bool,
    disabled: bool,
    outlined: bool,
    disabled_indices: Vec<usize>,
    dismiss: Option<Box<dyn FnOnce(r::El) -> r::El>>,
    toggle: Option<Rc<dyn Fn(r::El, bool) -> r::El>>,
    pick: Option<Rc<dyn Fn(r::El, usize) -> r::El>>,
    trigger_map: Option<Box<dyn FnOnce(r::El) -> r::El>>,
}
impl Select {
    pub fn new<T: AsRef<str>>(
        key: impl Into<String>,
        label: impl Into<String>,
        items: &[T],
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            items: items.iter().map(|x| x.as_ref().into()).collect(),
            current: None,
            open: false,
            disabled: false,
            outlined: false,
            disabled_indices: vec![],
            dismiss: None,
            toggle: None,
            pick: None,
            trigger_map: None,
        }
    }
    pub fn current(mut self, i: Option<usize>) -> Self {
        self.current = i;
        self
    }
    pub fn open(mut self, on: bool) -> Self {
        self.open = on;
        self
    }
    /// Use a card surface with a separator outline around the trigger and list.
    pub fn outlined(mut self, on: bool) -> Self {
        self.outlined = on;
        self
    }
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    pub fn disabled_indices(mut self, indices: &[usize]) -> Self {
        self.disabled_indices = indices.to_vec();
        self
    }
    pub fn on_toggle<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        let key = self.key.clone();
        let first = self
            .current
            .filter(|&i| i < self.items.len() && !self.disabled_indices.contains(&i))
            .or_else(|| (0..self.items.len()).find(|i| !self.disabled_indices.contains(i)))
            .unwrap_or(0);
        let dismiss = f.clone();
        self.dismiss = Some(Box::new(move |el| {
            el.on_focus_within_change(move |s: &mut S, within, tx| {
                if !within {
                    dismiss(s, false, &mut Tx::new(tx));
                }
            })
        }));
        self.toggle = Some(Rc::new(move |el, open| {
            let g = f.clone();
            let k = key.clone();
            let h = f.clone();
            let k2 = key.clone();
            let el = if !open {
                act(move |s: &mut S, tx| {
                    g(s, true, tx);
                    tx.focus_when_shown(&format!("{k}-option-{first}"));
                })
                .apply(el)
            } else {
                act(move |s: &mut S, tx| {
                    g(s, false, tx);
                    tx.focus(&k);
                })
                .apply(el)
            };
            el.on_key(move |s: &mut S, ev, tx| {
                let show = match ev.key {
                    r::Key::Escape => false,
                    r::Key::Down | r::Key::Up if !open => true,
                    _ => return false,
                };
                let mut tx = Tx::new(tx);
                h(s, show, &mut tx);
                if show {
                    tx.focus_when_shown(&format!("{k2}-option-{first}"));
                } else {
                    tx.focus(&k2);
                }
                true
            })
        }));
        self
    }
    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx<'_>) + 'static) -> Self {
        let f = Rc::new(f);
        let key = self.key.clone();
        self.pick = Some(Rc::new(move |el, i| {
            let f = f.clone();
            let k = key.clone();
            act(move |s: &mut S, tx| {
                f(s, i, tx);
                tx.focus(&k)
            })
            .apply(el)
        }));
        self
    }
    pub(crate) fn map_trigger(mut self, f: impl FnOnce(r::El) -> r::El + 'static) -> Self {
        self.trigger_map = Some(Box::new(f));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let open = self.open && !self.disabled;
        let key = self.key;
        let value = self
            .current
            .and_then(|i| self.items.get(i))
            .map(String::as_str)
            .unwrap_or("Select an option");
        let mut trigger = r::row()
            .key(key.clone())
            .role("combobox")
            .label(self.label)
            .a11y_value(value)
            .expanded(open)
            .controls(format!("{key}-options"))
            .has_popup(r::HasPopup::Listbox)
            .w_full()
            .padding(tok::SPACE.m)
            .radius(tok::RADIUS.field)
            .fill(colour(q.fill))
            .child(
                r::text(value)
                    .font(text_style(tok::TYPE.body))
                    .color(colour(q.text))
                    .grow(1.)
                    .wrap(),
            )
            .child(r::text("▾").color(colour(q.text2)));
        if self.outlined {
            trigger = trigger.fill(colour(q.card)).border(1., colour(q.sep));
        }
        if self.disabled {
            trigger = trigger.disabled(true)
        } else {
            trigger = ring(trigger, t, 2.);
            if let Some(toggle) = &self.toggle {
                trigger = toggle(trigger, open)
            }
        }
        if let Some(map) = self.trigger_map {
            trigger = map(trigger);
        }
        let mut wrap = r::col().w_full().gap(tok::SPACE.xs).child(trigger);
        if open && let Some(dismiss) = self.dismiss {
            wrap = dismiss(wrap)
        }
        if open {
            let mut list = r::col()
                .key(format!("{key}-options"))
                .role("listbox")
                .focus_group()
                .w_full()
                .radius(tok::RADIUS.field)
                .fill(colour(q.card))
                .padding(tok::SPACE.xs);
            if self.outlined {
                list = list.border(1., colour(q.sep));
            }
            if self.items.is_empty() {
                list = list.child(r::text("No results").role("status").color(colour(q.text2)));
            }
            for (i, label) in self.items.into_iter().enumerate() {
                let mut option = option_row(
                    format!("{key}-option-{i}"),
                    label,
                    self.current == Some(i),
                    false,
                    t,
                );
                if self.disabled_indices.contains(&i) || self.pick.is_none() {
                    option = option.disabled(true);
                    if self.outlined {
                        option = option.layer_opacity(0.55);
                    }
                } else {
                    if let Some(toggle) = &self.toggle {
                        option = toggle(option, true)
                    }
                    if let Some(pick) = &self.pick {
                        option = pick(option, i)
                    }
                }
                list = list.child(option)
            }
            wrap = wrap.child(
                r::col()
                    .w_full()
                    .max_h(200.)
                    .scroll(r::ScrollSpec {
                        stick_bottom: false,
                    })
                    .child(list),
            );
        }
        Node::from_el(wrap)
    }
}
