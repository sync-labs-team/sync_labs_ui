//! Line 19 of the catalogue: DropZone (R6 drop-zone 4, "Vaga aberta onde vai cair"). Built on
//! `Node::on_drag` (L5b): the kit has no list that takes a dragged row, and Rune's `on_drop_*`
//! is for files from the system.
use crate::theme::{colour, shadow, spring};
use crate::{Node, Theme};
use rune as r;
use sync_labs_ui_tokens as tok;

/// The card being dragged stays in its column at this opacity (v5:818): not a token.
pub(crate) const LIFTED: f32 = 0.35;
/// The board's gap between cards (v5:209, the frame of the accepted HTML).
pub(crate) const GAP: f32 = 10.;
/// Slot height (drop-zone option 2, `.drop-slot{height:5px;border-radius:3px}`): not a token.
pub(crate) const SLOT_HEIGHT: f32 = 5.;
/// Slot radius (drop-zone option 2, `.drop-slot{height:5px;border-radius:3px}`): not a token.
pub(crate) const SLOT_RADIUS: f32 = 3.;

/// A board column's card list that takes a dragged card. The column does not light up:
/// a slot the card's height opens where it would land (`fill2`, `radius.card`) and the cards below slide
/// down on `SPRING.slide`; on the drop the card flies from the copy to its place (shared motion,
/// keyed by the card). The dragged card stays in its own column at 35%. Under reduced motion the
/// slot opens without the slide and the card lands without the flight. The app finds the column
/// and the place (`behavior::drag`) and owns the drag. Keys: `key`; the slot "{key}-slot".
/// Use [`insertion_line`](Self::insertion_line) for a thin accent slot instead.
///
/// Rune commits what a drag handler changes at once, so the slide would not play: the app must
/// call [`crate::Tx::animated`] in its drag handler while the card moves. A card released with
/// nowhere to land flies back as well: see [`released`](Self::released).
///
/// ```ignore
/// node.on_drag(move |s: &mut App, d, tx| {
///     if d.phase == Phase::Move {
///         tx.animated(); // the neighbours slide and the slot opens on a spring
///         s.drag_to(id, d.window_point());
///     }
/// })
/// ```
///
/// ```
/// use sync_labs_ui_rune::{DropZone, text, Accent, Theme};
/// let t = Theme::new(false, Accent::Blue);
/// let _ = DropZone::new("zone").label("Em andamento").card("card", text("Tarefa")).build::<()>(&t);
/// ```
pub struct DropZone {
    key: String,
    label: Option<String>,
    cards: Vec<(String, Node)>,
    lifted: Option<String>,
    slot: Option<(usize, f32)>,
    line: bool,
    reduced: bool,
    back: Option<(String, u32)>,
}
impl DropZone {
    pub fn new(key: impl Into<String>) -> DropZone {
        DropZone {
            key: key.into(),
            label: None,
            cards: Vec::new(),
            lifted: None,
            slot: None,
            line: false,
            reduced: false,
            back: None,
        }
    }
    /// A meaningful name for the destination column.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
    /// A card, keyed `key` (the id its flight is matched by).
    pub fn card(mut self, key: impl Into<String>, card: Node) -> Self {
        self.cards.push((key.into(), card));
        self
    }
    /// The card being dragged, when it is in this column.
    pub fn lifted(mut self, key: Option<&str>) -> Self {
        self.lifted = key.map(str::to_owned);
        self
    }
    /// While a card is dragged over this column: the slot before the `at`-th of the other cards
    /// (`behavior::drag::index_at`), with the dragged card's `height`. Non-finite or non-positive
    /// heights open no slot; with [`insertion_line`](Self::insertion_line), height is only validated.
    pub fn slot(mut self, at: Option<usize>, height: f32) -> Self {
        self.slot = at
            .filter(|_| height.is_finite() && height > 0.)
            .map(|i| (i, height));
        self
    }
    /// Opt into drop-zone option 2 (`drop-zone-2.html`, `.drop-slot{height:5px;border-radius:3px}`): a thin accent line; the dragged card's height is only validated.
    pub fn insertion_line(mut self) -> Self {
        self.line = true;
        self
    }
    /// A card released with no place to land (outside every column, its own column, Escape)
    /// flies back to its place from the copy, but Rune matches only an element that mounts, and
    /// that card is the same one. Pass its key and a count the app raises at each such release:
    /// the card gets a holder keyed by the count, so it mounts again and the flight runs. Keep
    /// passing it, unchanged, until the next release (a holder that goes away in the middle of a
    /// drag would end it). The holder hands the card its focus back as it mounts (ring as the last
    /// input had it), so a release never leaves focus on another card; `build::<App>` names the
    /// app state for that.
    pub fn released(mut self, card: Option<(&str, u32)>) -> Self {
        self.back = card.map(|(k, n)| (k.to_owned(), n));
        self
    }
    /// Pass `Ctx::reduced_motion`.
    pub fn reduced_motion(mut self, on: bool) -> Self {
        self.reduced = on;
        self
    }
    /// `S` is the app's state type, the one its view and handlers take: the holder of
    /// [`released`](Self::released) hands focus back from a handler on it. The compiler cannot
    /// check it: any other `S` builds, and the app panics the first time a card comes back
    /// ("handler registered for a different state type than the app's", `rune/src/states.rs:56`
    /// at cb90d9e3a). Name it at every call:
    ///
    /// ```ignore
    /// struct App { /* the board, the drag, the release count */ }
    /// fn view(s: &App, cx: &Ctx) -> Node {
    ///     // …
    ///     DropZone::new("col-0").released(s.back()).build::<App>(&t) // not `build::<()>`
    /// }
    /// ```
    pub fn build<S: 'static>(self, t: &Theme) -> Node {
        let q = t.tone();
        let slide = if self.reduced {
            r::Spring::NONE
        } else {
            spring(tok::SPRING.slide)
        };
        let slot = self.slot.map(|(at, height)| {
            let (height, radius, fill) = if self.line {
                (SLOT_HEIGHT, SLOT_RADIUS, q.accent_text)
            } else {
                (height, tok::RADIUS.card, q.fill2)
            };
            let fade = r::Transition::opacity().springs(r::SpringPair::new(slide, slide));
            (
                at,
                r::el()
                    .key(format!("{}-slot", self.key))
                    .w_full()
                    .h(height)
                    .radius(radius)
                    .fill(colour(fill))
                    .transition(fade)
                    .a11y_hidden(),
            )
        });
        let mut children = Vec::new();
        let mut others = 0;
        let mut slot = slot;
        for (key, card) in self.cards {
            let lifted = self.lifted.as_deref() == Some(key.as_str());
            if !lifted {
                if slot.as_ref().is_some_and(|(at, _)| *at == others) {
                    children.push(slot.take().unwrap().1);
                }
                others += 1;
            }
            // The lifted card carries no match: its copy does, until the drop.
            let hold = self
                .back
                .as_ref()
                .filter(|(k, _)| *k == key)
                .map(|(k, n)| (format!("{k}-back{n}"), key.clone()));
            let el = if lifted {
                let mut el = card.el.opacity(LIFTED);
                if self.reduced {
                    el = el.opacity_motion(r::Spring::NONE);
                }
                el
            } else {
                card.el.matched(key).motion(slide)
            };
            children.push(match hold {
                // The card was pressed to be dragged, so it held focus; the remount drops it to the next
                // card. Give it back, ring as the last input had it (Rune `Tx::focus`, el/tx.rs:792).
                Some((h, card)) => r::col().key(h).w_full().motion(slide).child(el).on_mount(
                    move |_: &mut S, tx| {
                        let ring = tx.focus_visible();
                        tx.focus(card.clone(), ring)
                    },
                ),
                None => el,
            });
        }
        children.extend(slot.map(|(_, el)| el));
        let mut el = r::col().key(self.key).w_full().gap(GAP).children(children);
        if let Some(label) = self.label {
            el = el.role("group").label(label);
        }
        Node::from_el(el)
    }
}

/// The copy of the dragged card that follows the pointer, into `layer` (pass it to `root`):
/// at `rect` `[x, y, w]` in window points (the pointer less where the card was taken), straight,
/// with `shadow.lift`, deaf to input and hidden from the reader. Keyed "{key}-copy"; it carries
/// the card's match, so the dropped card flies from it. The app calls [`crate::Tx::animated`] in
/// its drag handler while the card moves, or the slide and the flight do not play (see
/// [`DropZone`], with an example).
pub fn drag_copy(key: &str, card: Node, rect: [f32; 3], t: &Theme, layer: &mut Vec<Node>) {
    let [x, y, w] = rect;
    if !x.is_finite() || !y.is_finite() || !w.is_finite() || w <= 0. {
        return;
    }
    layer.push(Node::from_el(
        r::el()
            .key(format!("{key}-copy"))
            .absolute(x, y)
            .w(w)
            .matched(key.to_owned())
            .radius(tok::RADIUS.card)
            .box_shadow(shadow(t.tone(), &tok::SHADOW.lift))
            // Follows the pointer frame by frame: a layout spring would trail it.
            .motion(r::Spring::NONE)
            .inert()
            .a11y_hidden()
            .child(card.el),
    ));
}
