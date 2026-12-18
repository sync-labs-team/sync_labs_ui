use crate::button::{act, ring};
use crate::theme::{colour, text_style};
use crate::{Button, Node, Theme, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;
type Pick<E> = Rc<dyn Fn(E, Option<u8>) -> E>;

/// Explicit rating from 1 through max; clearing means None, not zero stars.
/// ```
/// use sync_labs_ui_rune::{Rating,Theme,Accent};
/// let _=Rating::new("rating","Score",Some(3),5).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Rating {
    key: String,
    label: String,
    selected: Option<u8>,
    max: u8,
    disabled: bool,
    pick: Option<Pick<r::El>>,
}
impl Rating {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        selected: Option<u8>,
        max: u8,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            selected,
            max,
            disabled: false,
            pick: None,
        }
    }
    pub fn disabled(mut self, b: bool) -> Self {
        self.disabled = b;
        self
    }
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<u8>, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.pick = Some(Rc::new(move |el, v| {
            let f = f.clone();
            act(move |s: &mut S, tx| f(s, v, tx)).apply(el)
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let selected = self.selected.filter(|&v| v > 0 && v <= self.max);
        let mut group = r::row()
            .key(self.key.clone())
            .label(self.label.clone())
            .role("radiogroup")
            .focus_group()
            .w_full()
            .flex_wrap()
            .padding(tok::SPACE.m)
            .radius(tok::RADIUS.card)
            .fill(colour(q.side))
            .gap(tok::SPACE.s);
        for v in 1..=self.max {
            let on = selected == Some(v);
            let fill = selected.is_some_and(|s| v <= s);
            let mut el = r::row()
                .key(format!("{}-option-{}", self.key, v - 1))
                .role("radio")
                .label(format!("{v} of {}", self.max))
                .checked(on)
                .focus_selected(on)
                .size(38., 38.)
                .center()
                .radius(tok::RADIUS.control)
                .fill(colour(q.card))
                .border(
                    if on { 2. } else { 1. },
                    colour(if on { q.accent_text } else { q.sep }),
                )
                .child(
                    r::text(if fill { "★" } else { "☆" })
                        .font(text_style(tok::TYPE.large_title))
                        .color(colour(if fill { q.accent_text } else { q.text2 }))
                        .a11y_hidden(),
                );
            if self.disabled || self.pick.is_none() {
                el = el.disabled(true).layer_opacity(0.55)
            } else if let Some(f) = &self.pick {
                el = f(ring(el, t, 2.), Some(v))
            }
            group = group.child(el)
        }
        let mut wrap = r::col()
            .w_full()
            .gap(tok::SPACE.xs)
            .child(
                r::text(self.label)
                    .font(text_style(tok::TYPE.callout_strong))
                    .color(colour(q.text)),
            )
            .child(group);
        if self.max > 0 {
            let mut clear = Button::row(format!("{}-clear", self.key), "Clear rating")
                .disabled(self.disabled || self.pick.is_none() || selected.is_none())
                .build(t)
                .el
                .max_w(140.)
                .center()
                .fill(colour(q.card))
                .border(1., colour(q.sep));
            if !self.disabled
                && selected.is_some()
                && let Some(f) = &self.pick
            {
                clear = f(clear, None)
            }
            wrap = wrap.child(clear)
        }
        Node::from_el(wrap)
    }
}
