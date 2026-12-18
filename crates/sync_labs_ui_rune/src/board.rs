use crate::button::{act, ring};
use crate::theme::colour;
use crate::{DropZone, Node, Phase, Surface, Theme, Tx, drag_copy, text};
use rune as r;
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};
use sync_labs_ui_core::drag;
use sync_labs_ui_tokens as tok;

pub struct BoardCard {
    pub id: String,
    pub label: String,
    pub node: Node,
}
impl BoardCard {
    pub fn new(id: impl Into<String>, label: impl Into<String>, node: Node) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            node,
        }
    }
}
pub struct BoardColumn {
    pub id: String,
    pub label: String,
    pub cards: Vec<BoardCard>,
}
impl BoardColumn {
    pub fn new(id: impl Into<String>, label: impl Into<String>, cards: Vec<BoardCard>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            cards,
        }
    }
}
#[derive(Clone)]
struct Grab {
    id: String,
    from: String,
    offset: [f32; 2],
    rect: [f32; 3],
    height: f32,
    over: Option<(String, usize)>,
    moved: bool,
}
/// Each board instance owns gesture and measured layout state in the host.
#[derive(Clone, Default)]
pub struct BoardInteraction {
    columns: HashMap<String, [f32; 4]>,
    cards: HashMap<String, [f32; 4]>,
    grab: Option<Grab>,
}
type Move<S> = Rc<dyn Fn(&mut S, String, String, usize, &mut Tx<'_>)>;
type Open<S> = Rc<dyn Fn(&mut S, String, &mut Tx<'_>)>;
type Access<S> = Rc<dyn for<'a> Fn(&'a mut S) -> &'a mut BoardInteraction>;
/// Host-owned board. Movement emits proposals only; host applies them. Pointer drag requires
/// the instance interaction state; explicit move buttons always offer the keyboard path.
/// ```
/// use sync_labs_ui_rune::{Board,BoardColumn,Theme,Accent};
/// let _=Board::<()>::new("board",vec![BoardColumn::new("todo","Todo",vec![])]).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Board<S: 'static = ()> {
    key: String,
    columns: Vec<BoardColumn>,
    movement: Option<Move<S>>,
    open: Option<Open<S>>,
    interaction: BoardInteraction,
    access: Option<Access<S>>,
    reduced: bool,
}
impl<S: 'static> Board<S> {
    pub fn new(key: impl Into<String>, columns: Vec<BoardColumn>) -> Self {
        Self {
            key: key.into(),
            columns,
            movement: None,
            open: None,
            interaction: BoardInteraction::default(),
            access: None,
            reduced: false,
        }
    }
    pub fn on_move(
        mut self,
        f: impl Fn(&mut S, String, String, usize, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.movement = Some(Rc::new(f));
        self
    }
    pub fn on_open(mut self, f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static) -> Self {
        self.open = Some(Rc::new(f));
        self
    }
    pub fn interaction(
        mut self,
        state: &BoardInteraction,
        get: impl for<'a> Fn(&'a mut S) -> &'a mut BoardInteraction + 'static,
    ) -> Self {
        self.interaction = state.clone();
        self.access = Some(Rc::new(get));
        self
    }
    pub fn reduced_motion(mut self, on: bool) -> Self {
        self.reduced = on;
        self
    }
    /// Static board and keyboard movement. For pointer preview, use build_in with the host root layer.
    pub fn build(self, t: &Theme) -> Node {
        self.build_in(t, &mut Vec::new())
    }
    /// Place the drag copy into the host's window-coordinate overlay layer (pass it to root).
    pub fn build_in(mut self, t: &Theme, overlay: &mut Vec<Node>) -> Node {
        let q = t.tone();
        let key = self.key;
        let mut ids = HashSet::new();
        let mut seen = HashSet::new();
        self.columns
            .retain(|c| !c.id.is_empty() && ids.insert(c.id.clone()));
        for c in &mut self.columns {
            c.cards
                .retain(|card| !card.id.is_empty() && seen.insert(card.id.clone()));
        }
        let order = Rc::new(
            self.columns
                .iter()
                .map(|c| {
                    (
                        c.id.clone(),
                        c.label.clone(),
                        c.cards.iter().map(|v| v.id.clone()).collect::<Vec<_>>(),
                    )
                })
                .collect::<Vec<_>>(),
        );
        let mut board = crate::row()
            .key(key.clone())
            .role(crate::Role::Group)
            .label("Quadro")
            .w_full()
            .gap(tok::SPACE.m)
            .scroll_x();

        let active = self.interaction.grab.as_ref().filter(|g| g.moved);
        for column in self.columns {
            let cid = column.id;
            let count = column.cards.len();
            let mut zone = DropZone::new(format!("{key}-zone-{cid}"))
                .label(column.label.clone())
                .reduced_motion(self.reduced);
            if let Some(g) = active {
                zone = zone.lifted(Some(&format!("{key}-card-{}", g.id)));
                if let Some((over, at)) = &g.over
                    && *over == cid
                {
                    zone = zone.slot(Some(*at), g.height);
                }
            }
            for card in column.cards {
                let id = card.id;
                let card_key = format!("{key}-card-{id}");
                let open_key = format!("{key}-open-{id}");
                let title = card.label.clone();
                let mut content = r::col().gap(tok::SPACE.s).w_full();
                let mut header = r::col()
                    .key(open_key.clone())
                    .label(title.clone())
                    .child(card.node.el)
                    .w_full()
                    .min_h(32.);
                if let Some(f) = &self.open {
                    let f = f.clone();
                    let item = id.clone();
                    header = act(move |s, tx| f(s, item.clone(), tx)).apply(ring(
                        header.role("button"),
                        t,
                        -2.,
                    ));
                }
                content = content.child(header);
                if let Some(f) = &self.movement {
                    for (dest, label, items) in order.iter().filter(|(other, _, _)| *other != cid) {
                        let f = f.clone();
                        let item = id.clone();
                        let dest_id = dest.clone();
                        let index = items.len();
                        let focus = if self.open.is_some() {
                            open_key.clone()
                        } else {
                            format!("{key}-move-{id}-{cid}")
                        };
                        let name = format!("Mover {title} para {label}");
                        content = content.child(
                            act(move |s, tx| {
                                f(s, item.clone(), dest_id.clone(), index, tx);
                                tx.focus_when_shown(&focus);
                            })
                            .apply(ring(
                                r::row()
                                    .key(format!("{key}-move-{id}-{dest}"))
                                    .role("button")
                                    .label(name.clone())
                                    .min_h(32.)
                                    .padding(tok::SPACE.xs)
                                    .radius(tok::RADIUS.control)
                                    .child(
                                        r::text(name)
                                            .color(colour(q.accent_text))
                                            .wrap()
                                            .a11y_hidden(),
                                    ),
                                t,
                                -2.,
                            )),
                        );
                    }
                }
                let mut el = Surface::card(card_key.clone(), Node::from_el(content)).build(t);
                if let Some(get) = &self.access {
                    let get = get.clone();
                    let item = id.clone();
                    el = el.on_layout(move |s: &mut S, r| {
                        get(s).cards.insert(item.clone(), [r.x, r.y, r.w, r.h]);
                    });
                }
                if let (Some(get), Some(movement)) = (&self.access, &self.movement) {
                    let get = get.clone();
                    let movement = movement.clone();
                    let ids = order.clone();
                    let item = id.clone();
                    let from = cid.clone();
                    let focus = open_key.clone();
                    el = el.on_drag(move |s: &mut S, d, tx| {
                        let point = d.window_point();
                        let mut result = None;
                        let state = get(s);
                        match d.phase {
                            Phase::Down => {
                                state.grab = Some(Grab {
                                    id: item.clone(),
                                    from: from.clone(),
                                    offset: [d.x, d.y],
                                    rect: [point[0] - d.x, point[1] - d.y, d.w],
                                    height: d.h,
                                    over: None,
                                    moved: false,
                                });
                            }
                            Phase::Move | Phase::Up => {
                                if let Some(g) = state.grab.as_mut().filter(|g| g.id == item) {
                                    if d.dx.hypot(d.dy) > 4. {
                                        g.moved = true;
                                    }
                                    if g.moved {
                                        g.rect =
                                            [point[0] - g.offset[0], point[1] - g.offset[1], d.w];
                                        let hit = ids.iter().find(|(id, _, _)| {
                                            *id != g.from
                                                && state.columns.get(id).is_some_and(|rect| {
                                                    drag::slot_at(point, &[*rect]).is_some()
                                                })
                                        });
                                        g.over = hit.map(|(id, _, cards)| {
                                            let centres: Vec<_> = cards
                                                .iter()
                                                .filter_map(|id| state.cards.get(id))
                                                .map(|r| r[1] + r[3] / 2.)
                                                .collect();
                                            (
                                                id.clone(),
                                                drag::index_at(point[1], &centres).min(cards.len()),
                                            )
                                        });
                                    }
                                    if d.phase == Phase::Up {
                                        if g.moved && !d.cancelled() {
                                            result = g.over.clone();
                                        }
                                        state.grab = None;
                                    }
                                }
                                tx.animated();
                            }
                        }
                        if let Some((dest, index)) = result {
                            movement(s, item.clone(), dest, index, tx);
                            tx.focus_when_shown(&focus);
                        }
                    });
                }
                if active.is_some_and(|g| g.id == id) {
                    let g = active.unwrap();
                    let mut preview = Vec::new();
                    drag_copy(
                        &card_key,
                        Surface::card(format!("{key}-preview-{id}"), text(title.clone())).build(t),
                        g.rect,
                        t,
                        &mut preview,
                    );
                    overlay.extend(
                        preview
                            .into_iter()
                            .map(|node| node.key(format!("{key}-drag-preview"))),
                    );
                }
                zone = zone.card(card_key, el);
            }
            let mut col = crate::col()
                .key(format!("{key}-column-{cid}"))
                .w(240.)
                .min_h(240.)
                .gap(tok::SPACE.s)
                .pad(tok::SPACE.s)
                .fill(q.tile)
                .radius(tok::RADIUS.card)
                .child(
                    text(format!("{} · {count}", column.label))
                        .key(format!("{key}-column-{cid}-heading"))
                        .color(q.text)
                        .wrap(),
                )
                .child(zone.build::<S>(t));
            if let Some(get) = &self.access {
                let get = get.clone();
                col = col.on_layout(move |s: &mut S, r| {
                    get(s).columns.insert(cid.clone(), [r.x, r.y, r.w, r.h]);
                });
            }
            board = board.child(col);
        }
        if order.is_empty() {
            board = board.child(text("Sem colunas").color(q.text2));
        }
        board
    }
}
