use crate::button::{act, ring};
use crate::theme::colour;
use crate::{Node, Theme, Tx};
use rune as r;
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};
pub use sync_labs_ui_core::graph_geometry::Viewport;
use sync_labs_ui_tokens as tok;
#[derive(Clone, Debug)]
pub struct GraphNode {
    pub id: String,
    pub label: String,
    pub x: f32,
    pub y: f32,
}
impl GraphNode {
    pub fn new(id: impl Into<String>, label: impl Into<String>, x: f32, y: f32) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            x,
            y,
        }
    }
}
#[derive(Clone, Debug)]
pub struct GraphEdge {
    pub from: String,
    pub to: String,
}
impl GraphEdge {
    pub fn new(from: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
        }
    }
}
/// Host-owned gesture baseline; prevents accumulated deltas drifting across rerenders.
#[derive(Default)]
pub struct GraphPan {
    start: Option<Viewport>,
}
type View<S> = Rc<dyn Fn(&mut S, Viewport, &mut Tx<'_>)>;
type Pick<S> = Rc<dyn Fn(&mut S, String, &mut Tx<'_>)>;
type Access<S> = Rc<dyn for<'a> Fn(&'a mut S) -> &'a mut GraphPan>;
/// Draws supplied node positions and edges, not a computed graph. The textual list provides
/// the same IDs without a canvas. Pan requires host gesture state; controls also pan and zoom.
/// ```
/// use sync_labs_ui_rune::{GraphView,GraphNode,Theme,Accent};
/// let _=GraphView::<()>::new("graph",&[GraphNode::new("a","A",40.,40.)],&[]).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct GraphView<S: 'static = ()> {
    key: String,
    nodes: Vec<GraphNode>,
    edges: Vec<GraphEdge>,
    viewport: Viewport,
    view: Option<View<S>>,
    pick: Option<Pick<S>>,
    pan: Option<Access<S>>,
    selected: Option<String>,
}
impl<S: 'static> GraphView<S> {
    pub fn new(key: impl Into<String>, nodes: &[GraphNode], edges: &[GraphEdge]) -> Self {
        Self {
            key: key.into(),
            nodes: nodes.to_vec(),
            edges: edges.to_vec(),
            viewport: Viewport::default(),
            view: None,
            pick: None,
            pan: None,
            selected: None,
        }
    }
    pub fn viewport(mut self, v: Viewport) -> Self {
        self.viewport = v.bounded();
        self
    }
    pub fn selected(mut self, id: Option<&str>) -> Self {
        self.selected = id.map(str::to_owned);
        self
    }
    pub fn on_viewport(mut self, f: impl Fn(&mut S, Viewport, &mut Tx<'_>) + 'static) -> Self {
        self.view = Some(Rc::new(f));
        self
    }
    pub fn on_pick(mut self, f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static) -> Self {
        self.pick = Some(Rc::new(f));
        self
    }
    pub fn pan_state(
        mut self,
        get: impl for<'a> Fn(&'a mut S) -> &'a mut GraphPan + 'static,
    ) -> Self {
        self.pan = Some(Rc::new(get));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let v = self.viewport.bounded();
        let mut seen = HashSet::new();
        let nodes: Vec<_> = self
            .nodes
            .into_iter()
            .filter(|n| !n.id.is_empty() && seen.insert(n.id.clone()))
            .collect();
        let points: HashMap<_, _> = nodes
            .iter()
            .filter_map(|n| v.point(n.x, n.y).map(|p| (n.id.as_str(), p)))
            .collect();
        let labels: HashMap<_, _> = nodes
            .iter()
            .map(|n| (n.id.as_str(), n.label.as_str()))
            .collect();
        let mut shape = r::Shape::new();
        let mut edge_labels = Vec::new();
        for e in &self.edges {
            if let (Some(a), Some(b)) = (labels.get(e.from.as_str()), labels.get(e.to.as_str())) {
                edge_labels.push(format!("{a} – {b}"));
            }
            if let (Some(a), Some(b)) = (points.get(e.from.as_str()), points.get(e.to.as_str())) {
                shape =
                    shape.stroke_with(vec![*a, *b], false, 2., r::LineCap::Round, colour(q.text2));
            }
        }
        let mut graph = r::el()
            .key(format!("{}-canvas", self.key))
            .w_full()
            .h(220.)
            .radius(tok::RADIUS.card)
            .fill(colour(q.tile))
            .clip_rounded(tok::RADIUS.card)
            .child(
                r::canvas(shape)
                    .pin(Some(0.), Some(0.), Some(0.), Some(0.))
                    .a11y_hidden(),
            );
        for n in &nodes {
            let Some(p) = points.get(n.id.as_str()) else {
                continue;
            };
            let active = self.selected.as_deref() == Some(n.id.as_str());
            let mut el = r::row()
                .key(format!("{}-node-{}", self.key, n.id))
                .absolute(p[0] - 32., p[1] - 16.)
                .size(64., 32.)
                .radius(tok::RADIUS.field)
                .center()
                .fill(colour(if active { q.accent } else { q.card }))
                .border(2., colour(q.accent_text))
                .child(
                    r::text(n.label.clone())
                        .color(colour(if active { q.on_accent } else { q.text }))
                        .truncate()
                        .a11y_hidden(),
                )
                .a11y_hidden();
            if let Some(f) = &self.pick {
                let f = f.clone();
                let id = n.id.clone();
                el = el
                    .on_press_tx(move |s: &mut S, tx| f(s, id.clone(), &mut Tx::new(tx)))
                    .focusable(false);
            }
            graph = graph.child(el);
        }
        if let (Some(get), Some(f)) = (self.pan, self.view.clone()) {
            graph = graph.on_drag(move |s: &mut S, d, tx| {
                let state = get(s);
                let next = match d.phase {
                    r::Phase::Down => {
                        state.start = Some(v);
                        None
                    }
                    r::Phase::Move => state.start.map(|start| start.pan_by(d.dx, d.dy)),
                    r::Phase::Up => state.start.take().map(|start| {
                        if d.cancelled() {
                            start
                        } else {
                            start.pan_by(d.dx, d.dy)
                        }
                    }),
                };
                if let Some(next) = next {
                    f(s, next, &mut Tx::new(tx));
                }
            });
        }
        let mut root = r::col()
            .key(self.key.clone())
            .role("group")
            .label("Grafo")
            .w_full()
            .gap(tok::SPACE.s);
        if let Some(f) = self.view {
            let mut controls = r::row().w_full().flex_wrap().gap(tok::SPACE.xs);
            for (id, label, next) in [
                ("plus", "Zoom +", v.zoom_by(1.25)),
                ("minus", "Zoom −", v.zoom_by(0.8)),
                ("reset", "Restaurar", Viewport::default()),
                ("left", "Pan ←", v.pan_by(-24., 0.)),
                ("right", "Pan →", v.pan_by(24., 0.)),
                ("up", "Pan ↑", v.pan_by(0., -24.)),
                ("down", "Pan ↓", v.pan_by(0., 24.)),
            ] {
                let f = f.clone();
                controls = controls.child(
                    act(move |s, tx| f(s, next, tx)).apply(ring(
                        r::row()
                            .key(format!("{}-{id}", self.key))
                            .role("button")
                            .label(label)
                            .min_w(32.)
                            .min_h(32.)
                            .padding(tok::SPACE.s)
                            .radius(tok::RADIUS.control)
                            .fill(colour(q.fill))
                            .child(r::text(label).color(colour(q.text)).a11y_hidden()),
                        t,
                        -2.,
                    )),
                );
            }
            root = root.child(controls);
        }
        root = root
            .child(
                r::text(format!(
                    "Zoom {:.0}% · Pan X {:.0} Y {:.0}",
                    v.zoom * 100.,
                    v.pan_x,
                    v.pan_y
                ))
                .key(format!("{}-viewport", self.key))
                .color(colour(q.text2))
                .wrap(),
            )
            .child(graph)
            .child(r::text("Nós").color(colour(q.text2)));
        let mut list = r::row()
            .w_full()
            .flex_wrap()
            .role("list")
            .label("Nós do grafo")
            .gap(tok::SPACE.xs);
        for n in nodes {
            let active = self.selected.as_deref() == Some(n.id.as_str());
            let mut el = r::row()
                .key(format!("{}-list-{}", self.key, n.id))
                .role("listitem")
                .label(n.label.clone())
                .min_h(32.)
                .w(120.)
                .grow(1.)
                .shrink()
                .min_w(0.)
                .radius(tok::RADIUS.control)
                .center()
                .padding(tok::SPACE.xs)
                .fill(colour(q.card))
                .border(1., colour(if active { q.accent_text } else { q.sep }))
                .child(
                    r::text(n.label)
                        .color(colour(q.text))
                        .wrap_anywhere()
                        .min_w(0.)
                        .shrink()
                        .a11y_hidden(),
                );
            if active {
                el = el.fill(colour(q.fill2)).a11y_value("Selecionado");
            }
            if let Some(f) = &self.pick {
                let f = f.clone();
                let id = n.id;
                el = act(move |s, tx| f(s, id.clone(), tx)).apply(ring(el.role("button"), t, -2.));
            }
            list = list.child(el);
        }
        root = root.child(list).child(
            r::text(format!(
                "Arestas: {}",
                if edge_labels.is_empty() {
                    "nenhuma".into()
                } else {
                    edge_labels.join(", ")
                }
            ))
            .key(format!("{}-edges", self.key))
            .color(colour(q.text2))
            .wrap(),
        );
        Node::from_el(root)
    }
}
