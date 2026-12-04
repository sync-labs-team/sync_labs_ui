//! Line 20 of the catalogue: Sheet (R7 sheet 1, "Flutuante com véu · linha do 1b"). Built from
//! `r::col` on the layer: the kit has no sheet (falta 25), and its `Dialog` is centred.
use crate::button::act;
use crate::overlay::{self, Closer};
use crate::theme::{colour, shadow, spring};
use crate::{Node, Theme, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;

/// Entry scale from the edge (1b:517): not a token.
pub(crate) const EDGE_SCALE: f32 = 0.96;

/// The panel and its close as the close gets wired, with who opened it and the panel's key.
struct Parts {
    panel: r::El,
    button: Option<r::El>,
    opener: Option<String>,
    key: String,
}

/// The detail panel: a full-height layer flush with the right edge,
/// `min(SIZE.sheet, W)` wide, square corners, `sheet` fill and the local modal shadow, over a
/// `scrim` that closes it when pressed. Header fixed at the top with the round close, sections
/// 18 apart in a body that scrolls inside, and a fixed foot (the comment field).
///
/// Opened from a task's card, the card becomes the panel (shared motion on `SPRING.sheet`): the
/// app gives the card [`Node::matched`] with its key, passes that key to
/// [`from_card`](Self::from_card) and draws the card's slot instead of the card while the panel
/// is open (`behavior::sheet::SheetState::placeholder`). From elsewhere it comes in from the
/// right edge at scale 0.96. Under reduced motion it opens and closes in place. Escape, the scrim
/// and the close call `on_close`; focus stays inside while open and goes back to the
/// [`opener`](Self::opener) when it goes. Keys: `key` (the panel), "{key}-scrim", "{key}-head",
/// "{key}-close", "{key}-body", "{key}-foot".
///
/// ```
/// use sync_labs_ui_rune::{Sheet, text, Accent, Theme};
/// let t = Theme::new(false, Accent::Blue);
/// let mut layer = Vec::new();
/// Sheet::new("panel", "Detalhes").body_label("Conteúdo").section(text("Exemplo")).build(&t, &mut layer);
/// ```
pub struct Sheet {
    key: String,
    label: String,
    card: Option<String>,
    opener: Option<String>,
    showing: Option<String>,
    header: Vec<Node>,
    sections: Vec<Node>,
    footer: Option<Node>,
    close_label: Option<String>,
    body_label: Option<String>,
    reduced: bool,
    // No `type` alias: `public_api_is_neutral` rejects any alias that names Rune.
    close: Option<Box<dyn FnOnce(Parts) -> Parts>>,
}
impl Sheet {
    /// `label` names the dialog ("Detalhe da tarefa").
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Sheet {
        Sheet {
            key: key.into(),
            label: label.into(),
            card: None,
            opener: None,
            showing: None,
            header: Vec::new(),
            sections: Vec::new(),
            footer: None,
            close_label: None,
            body_label: None,
            reduced: false,
            close: None,
        }
    }
    /// Opened from this card (its key, the card's [`Node::matched`] id): the card becomes the panel.
    pub fn from_card(mut self, card: impl Into<String>) -> Self {
        self.card = Some(card.into());
        self
    }
    /// The key focus goes back to when the panel goes: the card, or the control that opened it.
    pub fn opener(mut self, key: impl Into<String>) -> Self {
        self.opener = Some(key.into());
        self
    }
    /// The task shown: another one swaps the content, which fades in on `SPRING.pop`.
    pub fn showing(mut self, id: impl Into<String>) -> Self {
        self.showing = Some(id.into());
        self
    }
    /// In the fixed header, before the close (the organisation and id, "Salvo").
    pub fn header(mut self, n: Node) -> Self {
        self.header.push(n);
        self
    }
    /// Name the scrolling content without changing the dialog name.
    pub fn body_label(mut self, label: impl Into<String>) -> Self {
        self.body_label = Some(label.into());
        self
    }
    /// A section of the body, 18 from the next.
    pub fn section(mut self, n: Node) -> Self {
        self.sections.push(n);
        self
    }
    /// The fixed foot, under a `sep` rule (the comment field).
    pub fn footer(mut self, n: Node) -> Self {
        self.footer = Some(n);
        self
    }
    /// The close's name ("Fechar"); without it the header has no close.
    pub fn close_label(mut self, text: impl Into<String>) -> Self {
        self.close_label = Some(text.into());
        self
    }
    /// Pass `Ctx::reduced_motion`.
    pub fn reduced_motion(mut self, on: bool) -> Self {
        self.reduced = on;
        self
    }
    /// Escape, a press on the scrim or the close. The app closes it (`SheetState::close`).
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        let f: Closer<S> = Rc::new(f);
        self.close = Some(Box::new(move |p: Parts| {
            let Parts {
                panel,
                button,
                opener,
                key,
            } = p;
            let g = f.clone();
            let to = opener.clone();
            let button = button.map(|b| {
                act(move |s: &mut S, tx: &mut Tx<'_>| {
                    g(s, tx);
                    overlay::back(tx, to.as_deref());
                })
                .apply(b)
            });
            // Focus moves into the panel as it opens (the accepted `sheet.focus()`), ringless.
            let mount = key.clone();
            let panel = panel.on_mount(move |_: &mut S, tx| tx.focus(mount.clone(), false));
            Parts {
                panel: overlay::modal(panel, opener.clone(), f),
                button,
                opener,
                key,
            }
        }));
        self
    }
    /// The scrim and the panel go into `layer` (pass it to `root`).
    pub fn build(self, t: &Theme, layer: &mut Vec<Node>) {
        let q = t.tone();
        let s = tok::SPACE;
        let key = self.key;
        let still = self.reduced;
        let sheet = spring(tok::SPRING.sheet);
        layer.push(Node::from_el(overlay::scrim(
            format!("{key}-scrim"),
            q.scrim,
            still,
        )));

        let mut head = r::row()
            .key(format!("{key}-head"))
            .w_full()
            .items_center()
            .gap(s.m)
            .pt(s.m)
            .pr(s.m)
            .pb(s.xs)
            .pl(tok::SIZE.sheet_pad)
            .child(
                r::row()
                    .grow(1.)
                    .shrink()
                    .items_center()
                    .gap(s.m)
                    .children(self.header.into_iter().map(|n| n.el)),
            );
        let button = self.close_label.map(|label| {
            overlay::close_button(
                format!("{key}-close"),
                label,
                tok::SIZE.round_button,
                14.,
                q,
            )
        });
        // Keyed by the task: another task mounts new content, which fades in on `SPRING.pop`.
        let mut content = r::col()
            .key(format!(
                "{key}-content{}",
                self.showing.map(|id| format!("-{id}")).unwrap_or_default()
            ))
            .w_full()
            .pt(s.xs)
            .px(tok::SIZE.sheet_pad)
            .pb(s.xl)
            .gap(tok::SIZE.sheet_gap_inner)
            .children(self.sections.into_iter().map(|n| n.el));
        if !still {
            let pop = spring(tok::SPRING.pop);
            content =
                content.transition(r::Transition::opacity().springs(r::SpringPair::new(pop, pop)));
        }
        let mut body = r::col()
            .key(format!("{key}-body"))
            .transition(r::Transition::none())
            .w_full()
            .grow(1.)
            .shrink()
            .min_h(0.)
            .scroll(r::ScrollSpec {
                stick_bottom: false,
            })
            .child(content);
        if let Some(label) = self.body_label {
            body = body.role("group").label(label);
        }
        let mut panel = r::col()
            .key(key.clone())
            .role("dialog")
            .label(self.label)
            .focusable(true)
            .tab_index(-1)
            .no_focus_ring()
            .w(tok::SIZE.sheet)
            .shrink()
            .h_full()
            // Square corners (sheet option 2, `.sheet-modal{border-radius:0}`): not a token.
            .radius(0.)
            .fill(colour(q.sheet))
            .clip_rounded(0.)
            // The layer carries the motion; the panel adds no fade of its own.
            .transition(r::Transition::none());
        panel = overlay::MODAL_SHADOW
            .iter()
            .fold(panel, |el, l| el.box_shadow(shadow(q, l)));
        let parts = Parts {
            panel,
            button,
            opener: self.opener.clone(),
            key: key.clone(),
        };
        let Parts { panel, button, .. } = match self.close {
            Some(close) => close(parts),
            None => Parts {
                panel: parts.panel.modal_trap(),
                ..parts
            },
        };
        if let Some(b) = button {
            head = head.child(b);
        }
        let mut inner = r::col()
            .key(format!("{key}-inner"))
            .w_full()
            .h_full()
            .child(head)
            .child(body);
        if let Some(foot) = self.footer {
            inner = inner.child(
                r::col()
                    .key(format!("{key}-foot"))
                    .w_full()
                    .pt(s.s)
                    .px(s.l)
                    .pb(s.l)
                    .border_sides([1., 0., 0., 0.], colour(q.sep))
                    .child(foot.el),
            );
        }
        let mut panel = panel.child(inner);
        // Rune plays the transition of the element that mounts, not of its children: the layer
        // carries the entry from the edge.
        let travel = match (&self.card, still) {
            (Some(card), false) => {
                panel = panel.matched(card.clone()).motion(sheet);
                r::Transition::none()
            }
            (None, false) => {
                // Accepted `translateX(calc(100% + 12px)) scale(.96)` with the sheet's top-left as
                // origin: the layer slides one sheet and a gap and scales about its top-right.
                let mut t = r::Transition::scale_anchor(EDGE_SCALE, r::Vec2::new(1., 0.)).combined(
                    r::Transition::offset(tok::SIZE.sheet + tok::SIZE.sheet_gap, 0.),
                );
                t.insertion.opacity = 1.;
                t.removal.opacity = 1.;
                t.springs(r::SpringPair::new(sheet, sheet))
            }
            _ => r::Transition::none(),
        };
        layer.push(Node::from_el(
            r::row()
                .key(format!("{key}-layer"))
                .absolute(0., 0.)
                .w_full()
                .h_full()
                .justify_end()
                .transition(travel)
                .child(panel),
        ));
    }
}
