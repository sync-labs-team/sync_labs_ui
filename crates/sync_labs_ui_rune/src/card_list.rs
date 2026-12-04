use crate::button::{Act, act, ring};
use crate::theme::{colour, text_style};
use crate::{Node, Surface, Theme, Tx};
use rune as r;
use std::{collections::HashSet, rc::Rc};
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
}
impl GroupedCardList {
    pub fn new(key: impl Into<String>, groups: Vec<Group>) -> Self {
        Self {
            key: key.into(),
            groups,
            selected: None,
            pick: None,
        }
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
            let mut g = r::col()
                .key(format!("{}-group-{}", self.key, group.id))
                .role("group")
                .label(group.label.clone())
                .w_full()
                .gap(tok::SPACE.s)
                .child(
                    r::text(group.label)
                        .font(text_style(tok::TYPE.section))
                        .color(colour(q.text))
                        .wrap()
                        .a11y_hidden(),
                );
            let mut count = 0;
            for item in group.items {
                if item.id.is_empty() || !seen.insert(item.id.clone()) {
                    continue;
                }
                count += 1;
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
                .label(item.label.clone())
                .w_full();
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
                g = g.child(node);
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
