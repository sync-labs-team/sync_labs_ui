use crate::button::{Act, act, ring};
use crate::theme::{colour, text_style};
use crate::{Avatar, AvatarKind, Node, Theme, Tx};
use rune as r;
use std::collections::HashSet;
use sync_labs_ui_tokens as tok;
#[derive(Clone)]
pub struct AvatarMember {
    pub id: String,
    pub name: String,
    pub kind: AvatarKind,
}
impl AvatarMember {
    pub fn new(id: impl Into<String>, name: impl Into<String>, kind: AvatarKind) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind,
        }
    }
}
/// Overlapping passive members; the accessible group includes all names, even overflow.
/// ```
/// use sync_labs_ui_rune::{AvatarGroup,AvatarMember,AvatarKind,Theme,Accent};
/// let _=AvatarGroup::new("team",&[AvatarMember::new("a","Ana",AvatarKind::Person)]).max_visible(3).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct AvatarGroup {
    key: String,
    members: Vec<AvatarMember>,
    max: usize,
    show: Option<Act>,
    expanded: bool,
}
impl AvatarGroup {
    pub fn new(key: impl Into<String>, members: &[AvatarMember]) -> Self {
        Self {
            key: key.into(),
            members: members.to_vec(),
            max: 3,
            show: None,
            expanded: false,
        }
    }
    pub fn max_visible(mut self, n: usize) -> Self {
        self.max = n;
        self
    }
    pub fn expanded(mut self, on: bool) -> Self {
        self.expanded = on;
        self
    }
    pub fn on_members<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.show = Some(act(f));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let mut seen = HashSet::new();
        let members: Vec<_> = self
            .members
            .into_iter()
            .filter(|m| !m.id.is_empty() && seen.insert(m.id.clone()))
            .collect();
        let total = members.len();
        let spoken = format!(
            "{total} membros: {}",
            members
                .iter()
                .map(|m| m.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
        let max = self.max.min(total);
        let mut stack = r::row()
            .key(format!("{}-stack", self.key))
            .w_full()
            .scroll_x()
            .center_y()
            .gap(0.);
        for (i, m) in members.iter().take(max).enumerate() {
            let mut avatar = Avatar::new(&m.id, &m.name, m.kind, 38.)
                .key(format!("{}-avatar-{}", self.key, m.id))
                .build(t)
                .el
                .border(2., colour(q.card))
                .a11y_hidden();
            if i > 0 {
                avatar = avatar.ml(-7.);
            }
            stack = stack.child(avatar);
        }
        if total > max {
            stack = stack.child(
                r::text(format!("+{}", total - max))
                    .key(format!("{}-more", self.key))
                    .ml(5.)
                    .px(10.)
                    .py(4.)
                    .radius(tok::RADIUS.pill)
                    .fill(colour(q.card))
                    .border(1., colour(q.sep))
                    .font(text_style(tok::Text {
                        weight: 700,
                        ..tok::TYPE.body
                    }))
                    .color(colour(q.accent_text))
                    .a11y_hidden(),
            );
        }
        let mut root = r::col()
            .key(self.key.clone())
            .role("group")
            .label("Equipe")
            .a11y_value(spoken)
            .w_full()
            .min_w(0.)
            .shrink()
            .gap(tok::SPACE.s)
            .child(stack);
        if let Some(show) = self.show {
            root = root.child(
                show.apply(ring(
                    r::row()
                        .key(format!("{}-members", self.key))
                        .role("button")
                        .label("Ver membros")
                        .expanded(self.expanded)
                        .min_h(32.)
                        .w_full()
                        .center()
                        .radius(tok::RADIUS.control)
                        .fill(colour(q.card))
                        .border(1., colour(q.sep))
                        .child(r::text("Ver membros").color(colour(q.text)).a11y_hidden()),
                    t,
                    -2.,
                )),
            );
        }
        if self.expanded {
            for m in members {
                root = root.child(r::text(m.name).color(colour(q.text)).wrap());
            }
        }
        Node::from_el(root)
    }
}
