use crate::button::{Act, act, ring};
use crate::theme::{colour, text_style};
use crate::{Node, StatusKind, StatusPill, Theme, Tx};
use rune as r;
use std::{collections::HashSet, rc::Rc};
use sync_labs_ui_tokens as tok;
#[derive(Clone, Debug)]
pub struct TimelineItem {
    pub id: String,
    pub title: String,
    pub time: String,
    pub detail: Option<String>,
    pub status: Option<(String, StatusKind)>,
}
impl TimelineItem {
    pub fn new(id: impl Into<String>, title: impl Into<String>, time: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            time: time.into(),
            detail: None,
            status: None,
        }
    }
    pub fn detail(mut self, v: impl Into<String>) -> Self {
        self.detail = Some(v.into());
        self
    }
    pub fn status(mut self, label: impl Into<String>, kind: StatusKind) -> Self {
        self.status = Some((label.into(), kind));
        self
    }
}
type Pick = Rc<dyn Fn(String) -> Act>;
/// Ordered event history, never sorts or creates timestamps.
/// ```
/// use sync_labs_ui_rune::{Timeline,TimelineItem,Theme,Accent};
/// let _=Timeline::new("events",&[TimelineItem::new("a","Saved","09:41")]).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Timeline {
    key: String,
    items: Vec<TimelineItem>,
    pick: Option<Pick>,
    selected: Option<String>,
}
impl Timeline {
    pub fn new(key: impl Into<String>, items: &[TimelineItem]) -> Self {
        Self {
            key: key.into(),
            items: items.to_vec(),
            pick: None,
            selected: None,
        }
    }
    /// Host selected ID; a temporary empty history does not clear it.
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
        let mut root = r::col()
            .key(self.key.clone())
            .role("list")
            .label("Histórico")
            .w_full()
            .gap(tok::SPACE.s)
            .max_h(360.)
            .scroll(r::ScrollSpec {
                stick_bottom: false,
            });
        let mut seen = HashSet::new();
        for item in self.items {
            if item.id.is_empty() || !seen.insert(item.id.clone()) {
                continue;
            }
            let selected = self.selected.as_deref() == Some(item.id.as_str());
            let mut detail = r::col().grow(1.).shrink().gap(tok::SPACE.xxs).child(
                r::text(item.title.clone())
                    .font(text_style(tok::TYPE.callout_strong))
                    .color(colour(q.text))
                    .wrap(),
            );
            let mut spoken = format!("{} · {}", item.time, item.title);
            if let Some(d) = item.detail {
                spoken.push_str(&format!(" · {d}"));
                detail = detail.child(r::text(d).color(colour(q.text2)).wrap());
            }
            if let Some((l, k)) = item.status {
                spoken.push_str(&format!(" · {l}"));
                detail = detail.child(
                    StatusPill::new(format!("{}-status-{}", self.key, item.id), l, k)
                        .build(t)
                        .el,
                );
            }
            let mut el = r::row()
                .key(format!("{}-{}", self.key, item.id))
                .role("listitem")
                .label(spoken.clone())
                .w_full()
                .min_h(36.)
                .gap(tok::SPACE.m)
                // Reserve the intentional 1 px border inside the layout.
                .padding(tok::SPACE.s + 1.)
                .radius(tok::RADIUS.card)
                .border(1., colour(q.sep))
                .child(
                    r::text(item.time)
                        .font(text_style(tok::TYPE.caption))
                        .color(colour(q.text2))
                        .w(72.)
                        .wrap(),
                )
                .child(r::el().w(2.).h_full().fill(colour(q.sep)).a11y_hidden())
                .child(detail);
            if selected {
                el = el.fill(colour(q.fill2)).a11y_value("Selecionado");
            }
            if let Some(pick) = &self.pick {
                el = pick(item.id).apply(ring(
                    el.role("button").label(spoken).checked(selected),
                    t,
                    -2.,
                ));
            }
            root = root.child(el);
        }
        if seen.is_empty() {
            root = root.child(
                r::text("Sem eventos")
                    .key(format!("{}-empty", self.key))
                    .role("status")
                    .color(colour(q.text2)),
            );
        }
        Node::from_el(root)
    }
}
