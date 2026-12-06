use crate::button::{Act, act, ring};
use crate::theme::{colour, text_style};
use crate::{Node, Theme, Tx};
use rune as r;
use std::{collections::BTreeSet, rc::Rc};
use sync_labs_ui_tokens as tok;

/// One independent toggle. The host owns its stable id and selected state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToggleItem {
    id: String,
    label: String,
    selected: bool,
    disabled: bool,
}
impl ToggleItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            selected: false,
            disabled: false,
        }
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

type ToggleAction = Rc<dyn Fn(String, bool) -> Act>;

/// Named group of independent toggle buttons, unlike the exclusive [Segmented](crate::Segmented).
/// Selection and disabled status remain host-owned. Each enabled item has its own tab stop,
/// accepts pointer, Space and Return, and announces its checked state. Empty or repeated IDs
/// are ignored (first occurrence wins), so one action never ambiguously identifies two items.
///
/// ```
/// use sync_labs_ui_rune::{Accent, Theme, ToggleGroup, ToggleItem};
/// let _ = ToggleGroup::new("filters", "Filters", &[
///     ToggleItem::new("one", "One").selected(true),
///     ToggleItem::new("two", "Two"),
/// ]).on_toggle(|state: &mut Vec<String>, id, selected, _| {
///     if selected { state.push(id.to_owned()); }
///     else { state.retain(|value| value != id); }
/// }).build(&Theme::new(false, Accent::Blue));
/// ```
pub struct ToggleGroup {
    key: String,
    label: String,
    items: Vec<ToggleItem>,
    action: Option<ToggleAction>,
}
impl ToggleGroup {
    pub fn new(key: impl Into<String>, label: impl Into<String>, items: &[ToggleItem]) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            items: items.to_vec(),
            action: None,
        }
    }
    pub fn on_toggle<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, bool, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.action = Some(Rc::new(move |id, selected| {
            let f = f.clone();
            act(move |state: &mut S, tx| f(state, &id, selected, tx))
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let mut group = r::row()
            .key(self.key.clone())
            .role("group")
            .label(self.label)
            .gap(tok::SPACE.xs)
            .w_full();
        let mut seen = BTreeSet::new();
        for item in self.items {
            if item.id.is_empty() || !seen.insert(item.id.clone()) {
                continue;
            }
            let selected = item.selected;
            let disabled = item.disabled || self.action.is_none();
            let mut option = r::row()
                .key(format!("{}-{}", self.key, item.id))
                .role("button")
                .label(item.label.clone())
                .checked(selected)
                .min_h(tok::SIZE.round_button)
                .min_w(tok::SIZE.round_button)
                .px(tok::SPACE.m)
                .center()
                .radius(tok::RADIUS.control)
                .fill(colour(if selected { q.fill2 } else { q.card }))
                .border(1., colour(if selected { q.accent_text } else { q.sep }))
                .child(
                    r::text(item.label)
                        .font(text_style(tok::TYPE.callout_strong))
                        .color(colour(if disabled { q.text2 } else { q.text }))
                        .a11y_hidden(),
                );
            if disabled {
                option = option.disabled(true);
            } else if let Some(action) = &self.action {
                option = action(item.id, !selected).apply(ring(option, t, 2.));
            }
            group = group.child(option);
        }
        Node::from_el(group).wrap_children()
    }
}
