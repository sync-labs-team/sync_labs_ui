use crate::navigation;
use crate::theme::colour;
use crate::{NavItem, Node, Theme, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;

/// An equal-column bottom navigation; the app owns route and current item.
/// ```
/// use sync_labs_ui_rune::{BottomNav,NavItem,Theme,Accent,icons};
/// let _=BottomNav::new("nav","Navigation",&[NavItem::new("home","Home").icon(&icons::HOJE)]).selected(Some(0)).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct BottomNav {
    key: String,
    label: String,
    items: Vec<NavItem>,
    selected: Option<usize>,
    pick: Option<Rc<dyn Fn(r::El, usize) -> r::El>>,
}
impl BottomNav {
    pub fn new(key: impl Into<String>, label: impl Into<String>, items: &[NavItem]) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            items: items.to_vec(),
            selected: None,
            pick: None,
        }
    }
    pub fn selected(mut self, value: Option<usize>) -> Self {
        self.selected = value;
        self
    }
    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx<'_>) + 'static) -> Self {
        self.pick = Some(navigation::pick(f));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let items = navigation::items(self.items);
        let mut root = r::row()
            .role("navigation")
            .label(self.label)
            .key(self.key.clone())
            .w_full()
            .equal_columns(items.len().max(1))
            .padding(tok::SPACE.xs)
            .gap(tok::SPACE.xxs)
            .radius(tok::RADIUS.card)
            .fill(colour(q.card));
        for (i, item) in items {
            let active = self.selected == Some(i);
            let mut el = r::col()
                .key(format!("{}-{}", self.key, item.id))
                .role("button")
                .label(item.label.clone())
                .min_w(0.)
                .min_h(56.)
                .gap(tok::SPACE.xxs)
                .padding(tok::SPACE.xs)
                .radius(tok::RADIUS.pill)
                .items_center();
            if active {
                el = el
                    .current(r::Current::Page)
                    .border(1., colour(q.accent_text));
            }
            if let Some(icon) = item.icon {
                el = el.child(
                    r::icon(icon.rune_icon(), tok::ICON.lg)
                        .color(colour(if active { q.accent_text } else { q.text2 }))
                        .a11y_hidden(),
                );
            }
            el = el.child(
                navigation::label(item.label, t, active, item.disabled)
                    .w_full()
                    .wrap(),
            );
            root = root.child(navigation::wire(
                el,
                t,
                item.disabled,
                self.pick.as_ref(),
                i,
            ));
        }
        Node::from_el(root)
    }
}
