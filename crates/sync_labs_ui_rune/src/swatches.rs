//! App-owned accent choice; never changes base or appearance.
use crate::button::{act, ring};
use crate::theme::{colour, text_style};
use crate::{Accent, Node, Theme, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;

/// Five official accent colours with named radio items and a visible selection mark.
/// ```
/// use sync_labs_ui_rune::{Accent, Swatches, Theme};
/// let t = Theme::new(false, Accent::Blue);
/// let _ = Swatches::new("accent", "Accent").selected(t.accent()).build(&t);
/// ```
pub struct Swatches {
    key: String,
    label: String,
    selected: Option<Accent>,
    disabled: bool,
    pick: Option<Rc<dyn Fn(r::El, Accent) -> r::El>>,
}
impl Swatches {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            selected: None,
            disabled: false,
            pick: None,
        }
    }
    pub fn selected(mut self, accent: Accent) -> Self {
        self.selected = Some(accent);
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Accent, &mut Tx<'_>) + Clone + 'static,
    ) -> Self {
        self.pick = Some(Rc::new(move |el, accent| {
            let f = f.clone();
            act(move |s: &mut S, tx| f(s, accent, tx)).apply(el)
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let selected = self.selected.unwrap_or(t.accent());
        let mut group = r::row()
            .key(self.key.clone())
            .role("radiogroup")
            .label(self.label)
            .focus_group()
            .w_full()
            .gap(tok::SPACE.s)
            .flex_wrap();
        for (i, (accent, label)) in Accent::ALL
            .into_iter()
            .zip(["Azul", "Índigo", "Brasa", "Floresta", "Sync Labs"])
            .enumerate()
        {
            let on = accent == selected;
            let ink = t.with_accent(accent).tone();
            let dot = r::row()
                .key(format!("{}-{}-dot", self.key, accent.key()))
                .size(34., 34.)
                .radius(tok::RADIUS.pill)
                .fill(colour(ink.accent))
                .border(1., colour(q.sep))
                .center()
                .child(
                    r::text(if on { "✓" } else { "" })
                        .font(text_style(tok::TYPE.callout_strong))
                        .color(colour(ink.on_accent)),
                )
                .a11y_hidden();
            let mut item = r::col()
                .key(format!("{}-{}", self.key, accent.key()))
                .w(100.)
                .min_w(100.)
                .min_h(84.)
                .grow(1.)
                .role("radio")
                .label(label)
                .checked(on)
                .focus_selected(on)
                .position_in_set(i + 1, 5)
                .radius(12.)
                .fill(colour(q.card))
                .border(
                    if on { 2. } else { 1. },
                    colour(if on { q.accent_text } else { q.sep }),
                )
                .padding(tok::SPACE.s)
                .gap(tok::SPACE.xs)
                .items_center()
                .child(
                    r::row()
                        .size(44., 44.)
                        .center()
                        .radius(tok::RADIUS.pill)
                        .border(if on { 2. } else { 0. }, colour(q.accent_text))
                        .child(dot)
                        .a11y_hidden(),
                )
                .child(
                    r::text(label)
                        .font(text_style(tok::TYPE.callout_strong))
                        .color(colour(q.text))
                        .a11y_hidden(),
                );
            if self.disabled || self.pick.is_none() {
                item = item.disabled(true);
            } else if let Some(pick) = &self.pick {
                item = pick(ring(item, t, 2.), accent);
            }
            group = group.child(item);
        }
        Node::from_el(group)
    }
}
