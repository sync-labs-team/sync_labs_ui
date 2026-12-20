//! Line 17 of the catalogue: Toast (R5 toast 4, "Pílula com visto, empilhada"). Built from
//! `r::row`: the kit's `Toast` is a 320 card with the action on a line below, and its
//! `ToastRegion` a collapsed stack in the bottom-right corner.
use crate::button::{Act, act};
use crate::theme::{colour, shadow, spring, text_style};
use crate::{Node, Theme, Tx, icons};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;

/// An inverted notice with the check, the app's text, an optional action and the time line.
/// The app keeps the notices (`behavior::notice::Notices`). Keys: `key`; "{key}-text",
/// "{key}-undo", "{key}-line".
///
/// ```
/// use sync_labs_ui_rune::{Toast, Accent, Theme};
/// let t = Theme::new(false, Accent::Blue);
/// let _ = Toast::new("notice", "Tarefa removida").close("Fechar", |_: &mut (), _| {}).build(&t);
/// ```
pub struct Toast {
    key: String,
    text: String,
    action: Option<(String, Act)>,
    close: Option<(String, Act)>,
    remaining: Option<f32>,
    pill: bool,
    // No `type` alias: `public_api_is_neutral` rejects any alias that names Rune.
    hold: Option<Box<dyn FnOnce(r::El) -> r::El>>,
}
impl Toast {
    pub fn new(key: impl Into<String>, text: impl Into<String>) -> Toast {
        Toast {
            key: key.into(),
            text: text.into(),
            action: None,
            close: None,
            remaining: None,
            pill: false,
            hold: None,
        }
    }
    /// A text button in `toast_link` ("Desfazer"): pointer, Tab, Return and Space.
    pub fn action<S: 'static>(
        mut self,
        label: impl Into<String>,
        f: impl Fn(&mut S, &mut Tx<'_>) + 'static,
    ) -> Self {
        // Undone, the button goes; Rune would hand focus to the next notice's "Desfazer", which
        // then holds that notice for good and a second Return undoes the wrong task. As in the
        // accepted HTML (the button leaves, focus goes to the body), drop focus (rune `Tx::blur`,
        // el/tx.rs:783 at cb90d9e3a).
        self.action = Some((
            label.into(),
            act(move |s: &mut S, tx: &mut Tx<'_>| {
                f(s, tx);
                tx.blur()
            }),
        ));
        self
    }
    /// An independently labelled close action, without undo.
    pub fn close<S: 'static>(
        mut self,
        label: impl Into<String>,
        f: impl Fn(&mut S, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.close = Some((
            label.into(),
            act(move |s: &mut S, tx: &mut Tx<'_>| {
                f(s, tx);
                tx.blur();
            }),
        ));
        self
    }
    /// Use the rounded pill presentation and display the close action's label as text.
    pub fn pill(mut self, on: bool) -> Self {
        self.pill = on;
        self
    }
    /// Share of the time left, 1 to 0 (`Notice::fraction`): a 2 line along the foot.
    pub fn remaining(mut self, share: f32) -> Self {
        self.remaining = Some(if share.is_nan() {
            0.
        } else {
            share.clamp(0., 1.)
        });
        self
    }
    /// `true` while the pointer is over the notice or keyboard focus is inside it, `false` when
    /// both go (`Notices::hold`). Focus a pointer press left behind does not hold: in the accepted
    /// HTML the pressed "Desfazer" goes away and focus with it, while Rune hands focus to the next
    /// notice's button, which would then never expire.
    pub fn on_hold<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx<'_>) + 'static) -> Self {
        let f = Rc::new(f);
        let g = f.clone();
        let (k1, k2) = (self.key.clone(), self.key.clone());
        self.hold = Some(Box::new(move |el: r::El| {
            el.on_hover_change(move |s: &mut S, inside, tx| {
                let focused = tx.focus_visible() && tx.focus_within(&k1);
                f(s, inside || focused, &mut Tx::new(tx))
            })
            .on_focus_within_change(move |s: &mut S, focused, tx| {
                let inside = tx.is_hovered(&k2);
                g(
                    s,
                    (focused && tx.focus_visible()) || inside,
                    &mut Tx::new(tx),
                )
            })
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key;
        let s = tok::SPACE;
        let radius = if self.pill {
            tok::RADIUS.pill
        } else {
            tok::RADIUS.card
        };
        let mut el = r::row()
            .key(key.clone())
            .items_center()
            .gap(s.m)
            .min_h(tok::SIZE.round_button + 2. * s.s)
            .pt(s.s)
            .pr(if self.pill { s.m } else { s.s })
            .pb(s.s)
            .pl(s.l)
            .radius(radius)
            .fill(colour(q.toast_bg))
            .box_shadow(shadow(q, &tok::SHADOW.toast))
            .clip_rounded(radius)
            // Accepted `.x-ticon { margin-right: -4px }`: 8 from the check to the text.
            .child(
                r::icon(icons::VISTO.rune_icon(), tok::ICON.md)
                    .color(colour(q.toast_fg))
                    .mr(-s.xs)
                    .a11y_hidden(),
            );
        let message = r::text(self.text)
            .key(format!("{key}-text"))
            .font(text_style(tok::TYPE.ui))
            .color(colour(q.toast_fg))
            .wrap()
            .shrink();
        el = el.child(if self.pill {
            message.grow(1.).min_w(0.).wrap_anywhere()
        } else {
            message
        });
        if self.pill {
            el = el.w_full().max_w(600.).min_w(0.);
        }
        if let Some((label, a)) = self.action {
            let undo = r::row()
                .key(format!("{key}-undo"))
                .role("button")
                .label(label.clone())
                .center()
                .min_h(tok::SIZE.round_button)
                .px(s.s)
                .py(s.xs)
                .radius(tok::RADIUS.control)
                .child(
                    r::text(label)
                        .font(text_style(tok::TYPE.ui_strong))
                        .color(colour(q.toast_link))
                        .a11y_hidden(),
                )
                .focusable(true)
                // Accepted `outline: 3px solid toast_link; outline-offset: -3px`.
                .focus_ring(3., -3., colour(q.toast_link));
            el = el.child(a.apply(undo));
        }
        if let Some((label, a)) = self.close {
            let button = r::row()
                .key(format!("{key}-close"))
                .role("button")
                .label(label.clone())
                .center()
                .radius(tok::RADIUS.control)
                .focusable(true)
                .focus_ring(3., -3., colour(q.toast_link));
            let button = if self.pill {
                button
                    .min_h(tok::SIZE.round_button)
                    .min_w(tok::SIZE.round_button)
                    .max_w(100.)
                    .shrink()
                    .px(s.s)
                    .child(
                        r::text(label)
                            .font(text_style(tok::TYPE.ui_strong))
                            .color(colour(q.toast_link))
                            .min_w(0.)
                            .shrink()
                            .truncate()
                            .a11y_hidden(),
                    )
            } else {
                button
                    .size(tok::SIZE.round_button, tok::SIZE.round_button)
                    .child(
                        r::text("×")
                            .font(text_style(tok::TYPE.ui_strong))
                            .color(colour(q.toast_fg))
                            .a11y_hidden(),
                    )
            };
            el = el.child(a.apply(button));
        }
        if let Some(share) = self.remaining {
            el = el.child(
                r::el()
                    .key(format!("{key}-line"))
                    .pin(Some(0.), None, None, Some(0.))
                    .h(s.xxs)
                    .w_frac(share)
                    // The app redraws it every frame: a layout spring would trail the time.
                    .motion(r::Spring::NONE)
                    .fill(colour(q.toast_link))
                    .a11y_hidden(),
            );
        }
        if let Some(hold) = self.hold {
            el = hold(el);
        }
        Node::from_el(el)
    }
}

/// The notices in `layer` (pass it to `root`): a polite status region 16 in from the sides and
/// `SIZE.toast_bottom` above the foot, centred, 8 apart, newest at the bottom. Each comes up from
/// below the window on `SPRING.slide` and leaves fading 8 down; with `reduced` (pass
/// `Ctx::reduced_motion`) it shows and goes with no travel.
pub fn toast_stack(
    key: impl Into<String>,
    toasts: impl IntoIterator<Item = Node>,
    reduced: bool,
    layer: &mut Vec<Node>,
) {
    let travel = if reduced {
        r::Transition::none()
    } else {
        // Accepted: in from `translateY(calc(100% + 28px))` at opacity 0; out 8 down, fading.
        let mut enter = r::Transition::move_edge(r::Edge::Bottom);
        enter.insertion.offset.y = tok::SIZE.toast_bottom;
        enter.insertion.opacity = 0.;
        let mut leave = r::Transition::offset(0., tok::SPACE.s);
        leave.removal.opacity = 0.;
        let slide = spring(tok::SPRING.slide);
        r::Transition::asymmetric(enter, leave).springs(r::SpringPair::new(slide, slide))
    };
    let s = tok::SPACE;
    layer.push(Node::from_el(
        r::col()
            .key(key)
            .pin(Some(s.l), None, Some(s.l), Some(tok::SIZE.toast_bottom))
            .items_center()
            .gap(s.s)
            .role("status")
            .live_region(r::LiveRegion::Polite)
            .children(toasts.into_iter().map(|n| n.el.transition(travel))),
    ));
}
