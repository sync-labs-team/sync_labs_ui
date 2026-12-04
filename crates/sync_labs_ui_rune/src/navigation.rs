use crate::button::{act, ring};
use crate::theme::{colour, text_style};
use crate::{Icon, Theme, Tx};
use rune as r;
use std::{collections::HashSet, rc::Rc};
use sync_labs_ui_tokens as tok;

/// Host-owned navigation item, shared by tabs and bottom navigation.
#[derive(Clone)]
pub struct NavItem {
    pub id: String,
    pub label: String,
    pub icon: Option<&'static Icon>,
    pub disabled: bool,
}
impl NavItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            disabled: false,
        }
    }
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
}

pub(crate) fn pick<S: 'static>(
    f: impl Fn(&mut S, usize, &mut Tx<'_>) + 'static,
) -> Rc<dyn Fn(r::El, usize) -> r::El> {
    let f = Rc::new(f);
    Rc::new(move |el, i| {
        let f = f.clone();
        act(move |s, tx| f(s, i, tx)).apply(el)
    })
}
pub(crate) fn wire(
    el: r::El,
    t: &Theme,
    disabled: bool,
    pick: Option<&Rc<dyn Fn(r::El, usize) -> r::El>>,
    i: usize,
) -> r::El {
    if disabled {
        el.disabled(true)
    } else if let Some(pick) = pick {
        pick(ring(el, t, -2.), i)
    } else {
        el
    }
}
pub(crate) fn items(items: Vec<NavItem>) -> Vec<(usize, NavItem)> {
    let mut seen = HashSet::new();
    items
        .into_iter()
        .enumerate()
        .filter(|(_, x)| !x.id.is_empty() && seen.insert(x.id.clone()))
        .collect()
}
pub(crate) fn label(text: String, t: &Theme, selected: bool, disabled: bool) -> r::El {
    let q = t.tone();
    r::text(text)
        .font(text_style(tok::TYPE.callout_strong))
        .color(colour(if disabled {
            q.text2
        } else if selected {
            q.accent_text
        } else {
            q.text
        }))
        .a11y_hidden()
}
