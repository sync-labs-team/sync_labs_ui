use crate::button::{act, ring};
use crate::theme::{colour, text_style};
use crate::{Node, Theme, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;
/// One selected option, with independent disabled items and arrow navigation.
/// ```
/// use sync_labs_ui_rune::{RadioGroup,Theme,Accent};
/// let _=RadioGroup::new("choice","Area", &["Design","QA"]).selected(Some(1)).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct RadioGroup {
    key: String,
    label: String,
    items: Vec<String>,
    selected: Option<usize>,
    disabled: Vec<usize>,
    locked: bool,
    pick: Option<Rc<dyn Fn(r::El, usize) -> r::El>>,
}
impl RadioGroup {
    pub fn new<T: AsRef<str>>(
        key: impl Into<String>,
        label: impl Into<String>,
        items: &[T],
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            items: items.iter().map(|s| s.as_ref().into()).collect(),
            selected: None,
            disabled: vec![],
            locked: false,
            pick: None,
        }
    }
    pub fn selected(mut self, i: Option<usize>) -> Self {
        self.selected = i;
        self
    }
    pub fn disabled_indices(mut self, i: &[usize]) -> Self {
        self.disabled = i.to_vec();
        self
    }
    pub fn disabled(mut self, b: bool) -> Self {
        self.locked = b;
        self
    }
    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx<'_>) + 'static) -> Self {
        let f = Rc::new(f);
        self.pick = Some(Rc::new(move |el, i| {
            let f = f.clone();
            act(move |s: &mut S, tx| f(s, i, tx)).apply(el)
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let len = self.items.len();
        let mut group = r::col()
            .key(self.key.clone())
            .role("radiogroup")
            .label(self.label.clone())
            .focus_group()
            .w_full()
            .gap(tok::SPACE.xs)
            .child(
                r::text(self.label)
                    .font(text_style(tok::TYPE.callout_strong))
                    .color(colour(q.text)),
            );
        for (i, label) in self.items.into_iter().enumerate() {
            let on = self.selected == Some(i);
            let mut el = r::row()
                .key(format!("{}-option-{i}", self.key))
                .role("radio")
                .label(label.clone())
                .checked(on)
                .focus_selected(on)
                .position_in_set(i + 1, len)
                .w_full()
                .center_y()
                .gap(tok::SPACE.s)
                .min_h(40.)
                .padding(tok::SPACE.s)
                .radius(tok::RADIUS.field)
                .fill(colour(q.card))
                .border(1., colour(if on { q.accent_text } else { q.sep }))
                .child(
                    r::row()
                        .size(18., 18.)
                        .radius(tok::RADIUS.pill)
                        .border(2., colour(if on { q.accent_text } else { q.text2 }))
                        .center()
                        .child(
                            r::el()
                                .size(9., 9.)
                                .radius(tok::RADIUS.pill)
                                .fill(colour(if on { q.accent_text } else { q.card })),
                        )
                        .a11y_hidden(),
                )
                .child(
                    r::text(label)
                        .font(text_style(if on {
                            tok::TYPE.body_strong
                        } else {
                            tok::TYPE.body
                        }))
                        .color(colour(q.text))
                        .wrap()
                        .a11y_hidden(),
                );
            if self.locked || self.disabled.contains(&i) || self.pick.is_none() {
                el = el.disabled(true).layer_opacity(0.65)
            } else if let Some(f) = &self.pick {
                el = f(ring(el, t, 2.), i)
            }
            group = group.child(el)
        }
        Node::from_el(group)
    }
}
