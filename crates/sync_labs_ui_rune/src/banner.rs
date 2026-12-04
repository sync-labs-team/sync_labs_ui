//! Line 21 of the catalogue: Banner, the agent notification (R7 banner 3, "Topo ao centro com
//! contador"). Built from `r::row` on the layer: the kit's `Toast` is a 320 card in a region held
//! to the bottom-right corner (falta 21).
use crate::button::{Act, act};
use crate::overlay;
use crate::theme::{colour, spring, text_style};
use crate::{Node, Theme, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;

/// Glass blur of the notification (v5:988): not a token. The accepted HTML adds `saturate(180%)`,
/// which Rune's `backdrop_blur` does not do (falta 27).
pub(crate) const BLUR: f32 = 30.;
/// The banner uses the control radius.
pub(crate) const RADIUS: f32 = tok::RADIUS.control;

/// An agent's or client's activity, or an error the app could not carry out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BannerKind {
    /// Polite; goes by itself (`behavior::notice::Feed`, 3.8 s).
    Activity,
    /// An alert, `red_text` title and a red "!"; stays until a person closes it or acts.
    Error,
}

/// The notification at the top centre, 16 down, `min(SIZE.banner, W − 2·SIZE.banner_inset)`
/// wide: glass under a 30 blur (opaque when the system asks for less transparency, C6), control radius
/// and an accent leading border. It comes down from above the window on `SPRING.banner` and goes back up;
/// under reduced motion it shows and goes in place. An activity shows the agent's avatar, the
/// name and up to two lines of text, and is pressed to open the task; an error shows the red "!",
/// the title in `red_text`, the text and the app's action. "+N" (an accent badge, or a red one for
/// "+N erro") and the round X at the right. The app keeps one at a time
/// (`behavior::notice::Feed`), hides it while the palette is open and holds its time while the
/// pointer is over it or focus inside ([`on_hold`](Self::on_hold)). Keys: `key`,
/// "{key}-main", "{key}-title", "{key}-text", "{key}-action", "{key}-more", "{key}-close".
///
/// ```
/// use sync_labs_ui_rune::{Banner, BannerKind, Accent, Theme};
/// let t = Theme::new(false, Accent::Blue);
/// let mut layer = Vec::new();
/// Banner::new("notice", BannerKind::Error, "Falha", "Tente novamente").close("Fechar", |_: &mut (), _| {}).build(&t, &mut layer);
/// ```
pub struct Banner {
    key: String,
    kind: BannerKind,
    title: String,
    text: String,
    avatar: Option<Node>,
    more: Option<String>,
    action: Option<(String, Act)>,
    press: Option<(String, Act)>,
    close: Option<(String, Act)>,
    reduced: bool,
    reduced_transparency: bool,
    // No `type` alias: `public_api_is_neutral` rejects any alias that names Rune.
    hold: Option<Box<dyn FnOnce(r::El) -> r::El>>,
}
impl Banner {
    pub fn new(
        key: impl Into<String>,
        kind: BannerKind,
        title: impl Into<String>,
        text: impl Into<String>,
    ) -> Banner {
        Banner {
            key: key.into(),
            kind,
            title: title.into(),
            text: text.into(),
            avatar: None,
            more: None,
            action: None,
            press: None,
            close: None,
            reduced: false,
            reduced_transparency: false,
            hold: None,
        }
    }
    /// The actor's avatar, 36 (an activity).
    pub fn avatar(mut self, n: Node) -> Self {
        self.avatar = Some(n);
        self
    }
    /// The count at the right, from the app: "+2" (activities it replaced) or "+1 erro".
    pub fn more(mut self, text: impl Into<String>) -> Self {
        self.more = Some(text.into());
        self
    }
    /// An error's action under its text ("Tentar de novo"), in `accent_text`.
    pub fn action<S: 'static>(
        mut self,
        label: impl Into<String>,
        f: impl Fn(&mut S, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.action = Some((label.into(), act(f)));
        self
    }
    /// An activity's body is a button that opens the task (1b 7.7); `label` names it ("Abrir
    /// ALF-15: Agente Alfa moveu …").
    pub fn on_press<S: 'static>(
        mut self,
        label: impl Into<String>,
        f: impl Fn(&mut S, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.press = Some((label.into(), act(f)));
        self
    }
    /// The round X; `label` names it ("Fechar notificação").
    pub fn close<S: 'static>(
        mut self,
        label: impl Into<String>,
        f: impl Fn(&mut S, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.close = Some((label.into(), act(f)));
        self
    }
    /// `true` while the pointer is over it or keyboard focus is inside, `false` when both go
    /// (`Feed::hold`), as [`Toast::on_hold`](crate::Toast::on_hold).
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
    /// Pass `Ctx::reduced_motion`.
    pub fn reduced_motion(mut self, on: bool) -> Self {
        self.reduced = on;
        self
    }
    /// Pass `Ctx::reduced_transparency`: the glass is opaque (Rune already drops the blur).
    pub fn reduced_transparency(mut self, on: bool) -> Self {
        self.reduced_transparency = on;
        self
    }
    /// The notification goes into `layer` (pass it to `root`).
    pub fn build(self, t: &Theme, layer: &mut Vec<Node>) {
        let q = t.tone();
        let s = tok::SPACE;
        let key = self.key;
        let error = self.kind == BannerKind::Error;
        let say = |words: String, token: tok::Text, paint: tok::Rgba| {
            r::text(words).font(text_style(token)).color(colour(paint))
        };
        let lead = if error {
            Some(
                r::row()
                    .size(tok::SIZE.avatar[6], tok::SIZE.avatar[6])
                    .radius(tok::RADIUS.pill)
                    .fill(colour(q.red))
                    .center()
                    .child(say("!".into(), tok::TYPE.section, q.on_status))
                    .a11y_hidden(),
            )
        } else {
            self.avatar.map(|a| a.el.a11y_hidden())
        };
        let mut words = r::col()
            .grow(1.)
            .shrink()
            .gap(s.xxs)
            .child(
                say(
                    self.title.clone(),
                    tok::TYPE.callout_strong,
                    if error { q.red_text } else { q.text },
                )
                .key(format!("{key}-title"))
                .wrap(),
            )
            .child(
                say(self.text.clone(), tok::TYPE.callout, q.text2)
                    .key(format!("{key}-text"))
                    .wrap()
                    .max_lines(2),
            );
        let mut independent = None;
        if let Some((label, a)) = self.action {
            let action = a.apply(
                r::row()
                    .key(format!("{key}-action"))
                    .role("button")
                    .label(label.clone())
                    .focusable(true)
                    .self_start()
                    .min_h(tok::SIZE.round_button)
                    .min_w(tok::SIZE.round_button)
                    .center()
                    .radius(tok::RADIUS.control)
                    .focus_ring(3., -3., colour(q.accent_text))
                    .child(say(label, tok::TYPE.callout_strong, q.accent_text).a11y_hidden()),
            );
            if self.press.is_some() {
                independent = Some(action);
            } else {
                words = words.child(action);
            }
        }
        let mut main = r::row()
            .key(format!("{key}-main"))
            .grow(1.)
            .shrink()
            .items_center()
            .gap(s.m);
        if let Some(l) = lead {
            main = main.child(l);
        }
        // A pressable body is named by its label; its words would be read twice.
        main = main.child(if self.press.is_some() {
            words.a11y_hidden()
        } else {
            words
        });
        if let Some((label, a)) = self.press {
            // Accepted `button.bn-main:focus-visible::after { outline: 3px accent_text; offset -3px }`.
            main = a.apply(main.role("button").label(label).focusable(true).focus_ring(
                3.,
                -3.,
                colour(q.accent_text),
            ));
        }
        let mut el = r::row()
            .key(key.clone())
            .role(if error { "alert" } else { "status" })
            .live_region(if error {
                r::LiveRegion::Assertive
            } else {
                r::LiveRegion::Polite
            })
            .label(format!("{}: {}", self.title, self.text))
            .w(tok::SIZE.banner)
            .shrink()
            .items_center()
            .gap(s.m)
            .py(s.m)
            .px(s.m + s.xxs)
            // Rune paints the border inside the layout; compensate for its intentional 4 px width.
            .pl(s.m + s.xxs + 4.)
            .radius(RADIUS)
            .border_sides([0., 0., 0., 4.], colour(q.accent_text))
            .backdrop_blur(BLUR)
            .fill(colour(if self.reduced_transparency {
                let tok::Rgba(r, g, b, _) = q.glass;
                tok::Rgba(r, g, b, 255)
            } else {
                q.glass
            }))
            .clip_rounded(RADIUS)
            // The layer carries the motion; the glass adds no fade of its own.
            .transition(r::Transition::none())
            .child(main);
        if let Some(action) = independent {
            el = el.child(action);
        }
        if let Some(more) = self.more {
            let (fill, ink) = if error {
                (q.red, q.on_status)
            } else {
                (q.accent, q.on_accent)
            };
            el = el.child(
                say(more, tok::TYPE.badge, ink)
                    .key(format!("{key}-more"))
                    .fill(colour(fill))
                    .px(s.xs)
                    .py(s.xxs)
                    .radius(tok::RADIUS.pill)
                    .self_start(),
            );
        }
        if let Some((label, a)) = self.close {
            el = el.child(
                a.apply(overlay::close_button(
                    format!("{key}-close"),
                    label,
                    tok::SIZE.avatar[2],
                    12.,
                    q,
                ))
                .self_start(),
            );
        }
        if let Some(hold) = self.hold {
            el = hold(el);
        }
        let travel = if self.reduced {
            r::Transition::none()
        } else {
            // Accepted: in from `translateY(calc(-100% - 16px))`, out the same way.
            let mut t = r::Transition::move_edge(r::Edge::Top);
            t.insertion.offset.y -= tok::SIZE.banner_inset;
            t.removal.offset.y -= tok::SIZE.banner_inset;
            let b = spring(tok::SPRING.banner);
            t.springs(r::SpringPair::new(b, b))
        };
        let inset = tok::SIZE.banner_inset;
        layer.push(Node::from_el(
            r::row()
                .key(format!("{key}-layer"))
                .pin(Some(inset), Some(inset), Some(inset), None)
                .justify_center()
                .items_start()
                // Rune plays the transition of the element that mounts: the layer's.
                .transition(travel)
                .child(el),
        ));
    }
}
