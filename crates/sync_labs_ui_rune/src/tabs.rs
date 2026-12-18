use crate::navigation;
use crate::theme::colour;
use crate::{NavItem, Node, Theme, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;

/// Tabs own no selection or panel state; only the selected enabled panel mounts.
/// Stable IDs preserve focus between host rerenders.
/// ```
/// use sync_labs_ui_rune::{Tabs,NavItem,Theme,Accent,text};
/// let _=Tabs::new("tabs","Views",&[NavItem::new("alpha","Alpha")]).selected(Some(0)).panel(0,text("Content")).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Tabs {
    key: String,
    label: String,
    items: Vec<NavItem>,
    selected: Option<usize>,
    panels: Vec<(usize, Node)>,
    bounded_panel: bool,
    outlined: bool,
    pick: Option<Rc<dyn Fn(r::El, usize) -> r::El>>,
}
impl Tabs {
    pub fn new(key: impl Into<String>, label: impl Into<String>, items: &[NavItem]) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            items: items.to_vec(),
            selected: None,
            panels: Vec::new(),
            bounded_panel: false,
            outlined: false,
            pick: None,
        }
    }
    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }
    pub fn panel(mut self, index: usize, panel: Node) -> Self {
        self.panels.push((index, panel));
        self
    }
    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx<'_>) + 'static) -> Self {
        self.pick = Some(navigation::pick(f));
        self
    }
    pub(crate) fn outlined(mut self, on: bool) -> Self {
        self.outlined = on;
        self
    }
    pub(crate) fn bounded_panel(mut self, on: bool) -> Self {
        self.bounded_panel = on;
        self
    }

    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key;
        let mut tabs = r::row()
            .key(format!("{key}-list"))
            .role("tablist")
            .label(self.label.clone())
            .focus_group()
            .w_full()
            .scroll_x()
            .gap(tok::SPACE.s)
            .padding(tok::SPACE.xs);
        let mut active = None;
        for (i, item) in navigation::items(self.items) {
            let selected = self.selected == Some(i) && !item.disabled;
            let row_key = format!("{key}-tab-{}", item.id);
            let panel_key = format!("{key}-panel-{}", item.id);
            if selected {
                active = Some((i, row_key.clone(), panel_key.clone()));
            }
            let mut el = r::col()
                .key(row_key)
                .role("tab")
                .label(item.label.clone())
                .focus_selected(selected)
                .controls(panel_key)
                .min_h(36.)
                .min_w(48.)
                .padding(tok::SPACE.s)
                .radius(tok::RADIUS.control)
                .gap(tok::SPACE.xs)
                .child(navigation::label(item.label, t, selected, item.disabled));
            if selected && self.outlined {
                el = el.border(1., colour(q.accent_text));
            } else if selected {
                el = el.child(
                    r::el()
                        .h(3.)
                        .w_full()
                        .fill(colour(q.accent))
                        .radius(tok::RADIUS.pill)
                        .a11y_hidden(),
                );
            }
            tabs = tabs.child(navigation::wire(
                el,
                t,
                item.disabled,
                self.pick.as_ref(),
                i,
            ));
        }
        let mut root = r::col().key(key).w_full().gap(tok::SPACE.s).child(tabs);
        if self.bounded_panel {
            root = root.grow(1.).shrink().min_h(0.);
        }
        if let Some((idx, tab_key, panel_key)) = active
            && let Some((_, panel)) = self.panels.into_iter().find(|(i, _)| *i == idx)
        {
            let container = r::col()
                .key(panel_key)
                .role("tabpanel")
                .labelled_by(tab_key)
                .focusable(true)
                .w_full();
            let container = if self.bounded_panel {
                container.grow(1.).shrink().min_h(0.)
            } else {
                container
            };
            root = root.child(container.child(panel.el));
        }
        Node::from_el(root)
    }
}
