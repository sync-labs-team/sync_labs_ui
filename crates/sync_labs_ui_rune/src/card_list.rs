use crate::button::{Act, act, ring};
use crate::theme::{colour, text_style};
use crate::{Node, Surface, Theme, Tx};
use rune as r;
use std::{collections::HashSet, rc::Rc};
use sync_labs_ui_core::fit::bounded_min;
use sync_labs_ui_tokens as tok;
/// For an actionable card, supply passive body content; the card is the one accessible action.
/// Supply description(...) for meaningful details in an actionable card's inert visual body.
/// Set passive(true) for a card whose body contains its own independent controls.
pub struct CardListItem {
    pub id: String,
    pub label: String,
    pub node: Node,
    pub passive: bool,
    /// Additional host-supplied information; distinct from the primary accessible label.
    pub description: Option<String>,
}
impl CardListItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>, node: Node) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            node,
            passive: false,
            description: None,
        }
    }
    /// Preserve meaningful detail on the card without exposing nested visual controls.
    pub fn description(mut self, detail: impl Into<String>) -> Self {
        self.description = Some(detail.into());
        self
    }
    pub fn passive(mut self, on: bool) -> Self {
        self.passive = on;
        self
    }
}
pub struct Group {
    pub id: String,
    pub label: String,
    pub items: Vec<CardListItem>,
}
impl Group {
    pub fn new(id: impl Into<String>, label: impl Into<String>, items: Vec<CardListItem>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items,
        }
    }
}
type Pick = Rc<dyn Fn(String) -> Act>;
/// Ordered host-owned groups and cards, passive when no callback is supplied.
/// ```
/// use sync_labs_ui_rune::{GroupedCardList,Group,Theme,Accent};
/// let _=GroupedCardList::new("groups",vec![Group::new("a","Alpha",vec![])]).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct GroupedCardList {
    key: String,
    groups: Vec<Group>,
    selected: Option<String>,
    pick: Option<Pick>,
    grid: bool,
    available_width: Option<f32>,
}
impl GroupedCardList {
    pub fn new(key: impl Into<String>, groups: Vec<Group>) -> Self {
        Self {
            key: key.into(),
            groups,
            selected: None,
            pick: None,
            grid: false,
            available_width: None,
        }
    }
    /// Opt into pairs of cards, wrapped when two 145-point cards do not fit.
    /// The default remains a single column without a card-width minimum.
    pub fn grid(mut self, on: bool) -> Self {
        self.grid = on;
        self
    }
    /// In grid mode, supply the container width if it can be narrower than 145 points.
    /// This bounds the minimum without waiting for a layout frame.
    pub fn available_width(mut self, width: f32) -> Self {
        self.available_width = Some(width);
        self
    }
    pub fn selected(mut self, id: Option<&str>) -> Self {
        self.selected = id.map(str::to_owned);
        self
    }
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.pick = Some(Rc::new(move |id| {
            let f = f.clone();
            act(move |s, tx| f(s, id.clone(), tx))
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let min = self.available_width.map_or(145., |w| bounded_min(w, 145.));
        let mut seen = HashSet::new();
        let mut groups = HashSet::new();
        let mut root = r::col()
            .key(self.key.clone())
            .role("list")
            .label("Cartões agrupados")
            .w_full()
            .gap(tok::SPACE.l);
        for group in self.groups {
            if group.id.is_empty() || !groups.insert(group.id.clone()) {
                continue;
            }
            let items: Vec<_> = group
                .items
                .into_iter()
                .filter(|item| !item.id.is_empty() && seen.insert(item.id.clone()))
                .collect();
            let count = items.len();
            let mut g = r::col()
                .key(format!("{}-group-{}", self.key, group.id))
                .role("group")
                .label(group.label.clone())
                .a11y_value(format!("{count} cartões"))
                .w_full()
                .gap(tok::SPACE.s)
                .child(
                    r::text(format!("{} · {count}", group.label))
                        .key(format!("{}-group-{}-heading", self.key, group.id))
                        .font(text_style(tok::TYPE.section))
                        .color(colour(q.text))
                        .wrap_anywhere()
                        .a11y_hidden(),
                );
            let mut cards = Vec::with_capacity(count);
            for item in items {
                let selected = self.selected.as_deref() == Some(item.id.as_str());
                let actionable = !item.passive && self.pick.is_some();
                let mut body = item.node.el.w_full().min_w(0.).shrink().wrap();
                if actionable {
                    body = body.inert().a11y_hidden();
                }
                let mut node = Surface::card(
                    format!("{}-item-{}", self.key, item.id),
                    Node::from_el(body),
                )
                .build(t)
                .el
                .label(item.label.clone());
                node = if self.grid {
                    node.grow(1.).min_w(min).shrink()
                } else {
                    node.w_full()
                };
                if let Some(description) = item.description {
                    node = node.description(description);
                }
                if selected {
                    node = node.border(2., colour(q.accent)).a11y_value("Selecionado");
                }
                if !item.passive
                    && let Some(f) = &self.pick
                {
                    node = f(item.id).apply(ring(
                        node.role("button").label(item.label).checked(selected),
                        t,
                        1.,
                    ));
                } else {
                    node = node.role("listitem").focus_selected(selected);
                }
                cards.push(node);
            }
            if self.grid {
                let mut cards = cards.into_iter();
                while let Some(first) = cards.next() {
                    let mut row = r::row().w_full().flex_wrap().gap(tok::SPACE.s).child(first);
                    if let Some(second) = cards.next() {
                        row = row.child(second);
                    }
                    g = g.child(row);
                }
            } else {
                g = g.children(cards);
            }
            if count == 0 {
                g = g.child(
                    r::text("Sem cartões")
                        .key(format!("{}-empty-{}", self.key, group.id))
                        .role("status")
                        .color(colour(q.text2)),
                );
            }
            root = root.child(g);
        }
        if groups.is_empty() {
            root = root.child(r::text("Sem grupos").role("status").color(colour(q.text2)));
        }
        Node::from_el(root)
    }
}
