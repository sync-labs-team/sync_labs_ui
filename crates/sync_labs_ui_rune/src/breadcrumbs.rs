use crate::button::{Act, act, ring};
use crate::theme::colour;
use crate::{Link, Node, Theme, Tx};
use rune as r;
use std::{collections::HashSet, rc::Rc};
use sync_labs_ui_tokens as tok;

#[derive(Clone)]
pub struct Crumb {
    pub id: String,
    pub label: String,
}
impl Crumb {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}
type Pick = Rc<dyn Fn(String) -> Act>;
type Toggle = Rc<dyn Fn(bool) -> Act>;
/// A compact path; middle destinations are disclosed on demand, not lost on narrow screens.
/// Host owns expansion and destination. The last crumb is passive.
/// ```
/// use sync_labs_ui_rune::{Breadcrumbs,Crumb,Theme,Accent};
/// let _=Breadcrumbs::new("path",&[Crumb::new("home","Home"),Crumb::new("doc","Doc")]).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Breadcrumbs {
    key: String,
    crumbs: Vec<Crumb>,
    expanded: bool,
    compact: bool,
    pick: Option<Pick>,
    toggle: Option<Toggle>,
    escape: Option<Box<dyn FnOnce(r::El, String) -> r::El>>,
}
impl Breadcrumbs {
    pub fn new(key: impl Into<String>, crumbs: &[Crumb]) -> Self {
        Self {
            key: key.into(),
            crumbs: crumbs.to_vec(),
            expanded: false,
            compact: false,
            pick: None,
            toggle: None,
            escape: None,
        }
    }
    /// The host chooses compact layout based on its actual available width.
    pub fn compact(mut self, on: bool) -> Self {
        self.compact = on;
        self
    }
    pub fn expanded(mut self, on: bool) -> Self {
        self.expanded = on;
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
    pub fn on_expand<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        let g = f.clone();
        self.toggle = Some(Rc::new(move |on| {
            let g = g.clone();
            act(move |s, tx| g(s, on, tx))
        }));
        self.escape = Some(Box::new(move |el, key| {
            el.on_key(move |s: &mut S, ev, tx| {
                if ev.key != r::Key::Escape {
                    return false;
                }
                f(s, false, &mut Tx::new(tx));
                tx.focus(key.clone(), true);
                true
            })
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let mut seen = HashSet::new();
        let crumbs: Vec<_> = self
            .crumbs
            .into_iter()
            .filter(|x| !x.id.is_empty() && seen.insert(x.id.clone()))
            .collect();
        let n = crumbs.len();
        // A disclosure without an expansion callback cannot reveal hidden destinations.
        let compact = n > 2 && self.compact && self.toggle.is_some();
        let mut trail = r::row()
            .key(format!("{}-trail", self.key))
            .flex_wrap()
            .w_full()
            .gap(tok::SPACE.xs)
            .center_y();
        let link = |c: &Crumb| {
            Link::new(format!("{}-crumb-{}", self.key, c.id), c.label.clone())
                .inline()
                .with_act(self.pick.as_ref().map(|f| f(c.id.clone())))
                .build(t)
                .el
        };
        let separator = || r::text("›").color(colour(q.text2)).a11y_hidden();
        let more_key = format!("{}-more", self.key);
        let menu_key = format!("{}-middle", self.key);
        if let Some(last) = crumbs.last() {
            if n > 1 {
                trail = trail.child(link(&crumbs[0])).child(separator());
            }
            if compact {
                let mut more = r::row()
                    .key(more_key.clone())
                    .role("button")
                    .label("Mostrar caminhos intermediários")
                    .controls(menu_key.clone())
                    .expanded(self.expanded)
                    .min_w(32.)
                    .min_h(32.)
                    .radius(tok::RADIUS.control)
                    .center()
                    .child(r::text("…").color(colour(q.text)).a11y_hidden());
                if let Some(f) = &self.toggle {
                    more = f(!self.expanded).apply(ring(more, t, 1.));
                } else {
                    more = more.disabled(true);
                }
                trail = trail.child(more).child(separator());
            } else if n > 2 {
                for c in &crumbs[1..n - 1] {
                    trail = trail.child(link(c)).child(separator());
                }
            }
            trail = trail.child(
                r::text(last.label.clone())
                    .key(format!("{}-crumb-{}", self.key, last.id))
                    .label(last.label.clone())
                    .current(r::Current::Location)
                    .color(colour(q.text))
                    .wrap()
                    .shrink(),
            );
        }
        let mut root = r::col()
            .key(self.key.clone())
            .role("navigation")
            .label("Caminho atual")
            .w_full()
            .gap(tok::SPACE.s)
            .child(trail);
        if self.expanded && compact {
            let mut menu = r::col()
                .key(menu_key)
                .label("Caminhos intermediários")
                .role("menu")
                .focus_group()
                .w_full()
                .padding(tok::SPACE.s)
                .gap(tok::SPACE.xs)
                .radius(tok::RADIUS.menu)
                .fill(colour(q.menu));
            for c in &crumbs[1..n - 1] {
                menu = menu.child(link(c).role("menuitem"));
            }
            if let Some(f) = self.escape {
                menu = f(menu, more_key);
            }
            root = root.child(menu);
        }
        Node::from_el(root)
    }
}
