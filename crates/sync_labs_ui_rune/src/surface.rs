//! Line 14 of the catalogue: Surface (R2 option 1, "Elevação suave").
use crate::button::{Act, act, ring};
use crate::theme::{colour, shadow, spring};
use crate::{Node, Theme, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;

pub struct Surface {
    key: String,
    content: Node,
    tile: bool,
    legacy_tile: bool,
    flat_card: bool,
    glass: bool,
    reduced_transparency: bool,
    lifted: bool,
    // No `type` alias: `public_api_is_neutral` rejects any alias that names Rune.
    lift: Option<Box<dyn FnOnce(r::El) -> r::El>>,
    action: Option<(String, Act)>,
}
impl Surface {
    fn new(key: String, content: Node, tile: bool) -> Surface {
        Surface {
            key,
            content,
            tile,
            legacy_tile: false,
            flat_card: false,
            glass: false,
            reduced_transparency: false,
            lifted: false,
            lift: None,
            action: None,
        }
    }
    /// Card with the original radius and elevation.
    pub fn card(key: impl Into<String>, content: Node) -> Surface {
        Surface::new(key.into(), content, false)
    }
    /// Flat card with separator border and field radius.
    pub fn flat_card(key: impl Into<String>, content: Node) -> Surface {
        let mut surface = Self::card(key, content);
        surface.flat_card = true;
        surface
    }
    /// Transparent block with separator border and field radius.
    pub fn tile(key: impl Into<String>, content: Node) -> Surface {
        Surface::new(key.into(), content, true)
    }
    /// Preserves the original tile paint for components outside the block redesign.
    pub(crate) fn legacy_tile(key: impl Into<String>, content: Node) -> Surface {
        let mut surface = Self::tile(key, content);
        surface.legacy_tile = true;
        surface
    }
    /// A passive glass surface, or a normal button when an explicit action is supplied. Pass
    /// `Ctx::reduced_transparency` so its opaque paint remains legible without backdrop blur.
    /// ```
    /// use sync_labs_ui_rune::{Surface, text, Theme, Accent};
    /// let node = Surface::glass("sample", text("Glass"))
    ///     .reduced_transparency(true).build(&Theme::new(true, Accent::Blue));
    /// let _ = node;
    /// ```
    pub fn glass(key: impl Into<String>, content: Node) -> Surface {
        let mut surface = Surface::new(key.into(), content, false);
        surface.glass = true;
        surface
    }
    pub fn reduced_transparency(mut self, on: bool) -> Self {
        self.reduced_transparency = on;
        self
    }
    /// Card only: raised 3. The app owns the state (Rune hover only tints).
    pub fn lifted(mut self, on: bool) -> Self {
        self.lifted = on;
        self
    }
    /// Card only: `true` when the pointer enters or keyboard focus arrives, `false` when it
    /// leaves or focus goes.
    pub fn on_lift<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx<'_>) + 'static) -> Self {
        let f = Rc::new(f);
        let g = f.clone();
        let key = self.key.clone();
        let key2 = self.key.clone();
        self.lift = Some(Box::new(move |el: r::El| {
            // Accepted CSS: `:hover, :focus-visible { lift }`, so leaving with the pointer keeps
            // the lift while keyboard focus still shows its ring, on the card or a control inside.
            el.on_hover_change(move |s: &mut S, inside, tx| {
                let kept = tx.focus_visible() && tx.focus_within(&key);
                f(s, inside || kept, &mut Tx::new(tx))
            })
            .on_focus_within_change(move |s: &mut S, focused, tx| {
                if !focused {
                    // Lifted = hovered OR focus-visible: losing focus drops it only if the
                    // pointer is outside too.
                    let inside = tx.is_hovered(&key2);
                    g(s, inside, &mut Tx::new(tx))
                } else if tx.focus_visible() {
                    g(s, true, &mut Tx::new(tx))
                }
            })
        }));
        self
    }
    /// Makes the surface a button named `label` (pointer, Tab, Return, Space).
    /// As in HTML, a button holds no interactive content: the content is hidden from screen readers,
    /// so it must not contain a control (one would stay in the Tab order, unnamed to them).
    pub fn action<S: 'static>(
        mut self,
        label: impl Into<String>,
        f: impl Fn(&mut S, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.action = Some((label.into(), act(f)));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let (fill, radius) = if self.glass {
            let tok::Rgba(r, g, b, a) = q.glass;
            (
                tok::Rgba(r, g, b, if self.reduced_transparency { 255 } else { a }),
                tok::RADIUS.field,
            )
        } else if self.legacy_tile {
            (q.tile, tok::RADIUS.tile)
        } else if self.tile {
            (tok::Rgba(0, 0, 0, 0), tok::RADIUS.field)
        } else {
            (
                q.card,
                if self.flat_card {
                    tok::RADIUS.field
                } else {
                    tok::RADIUS.card
                },
            )
        };
        let mut el = r::col()
            .key(self.key)
            .fill(colour(fill))
            .radius(radius)
            .padding(if self.glass {
                tok::SPACE.m
            } else {
                tok::SPACE.l
            });
        if self.glass || self.flat_card || (self.tile && !self.legacy_tile) {
            el = el.border(1., colour(q.sep));
        }
        if self.glass {
            if self.reduced_transparency {
                // Blur drops on this commit; opacity must not lag behind on a colour spring.
                el = el.motion(r::Spring::NONE);
            } else {
                el = el.backdrop_blur(12.);
            }
        } else if !self.tile {
            if !self.flat_card {
                let card = if t.dark() {
                    &tok::SHADOW.card.dark
                } else {
                    &tok::SHADOW.card.light
                };
                let layers = if self.lifted {
                    std::slice::from_ref(&tok::SHADOW.lift)
                } else {
                    &card[..]
                };
                el = layers.iter().fold(el, |el, l| el.box_shadow(shadow(q, l)));
            }
            let rise = if self.lifted { 3. } else { 0. };
            let motion = spring(tok::SPRING.toggle);
            el = el
                .offset_motion(motion)
                // Accepted HTML: `transform: translateY(-3px)`.
                .offset(0., -rise);
            if let Some(lift) = self.lift {
                // Rune's `offset` moves the hit test with the card (docs/rune.md, falta 9): a
                // pointer resting in the bottom 3 pt would leave, drop the card, enter and flicker.
                // This pad, out of flow and unpainted, takes hits and springs back down as far as
                // the card rises, so the resting rect stays hovered. As first child it sits under
                // the content, whose controls keep their own hover.
                let pad = r::col()
                    .pin(Some(0.), Some(0.), Some(0.), Some(0.))
                    .hit()
                    .offset_motion(motion)
                    .offset(0., rise);
                el = lift(el.child(pad));
            }
        }
        let content = self.content.el;
        Node::from_el(match self.action {
            Some((label, a)) => {
                let el = el.child(content.a11y_hidden()).role("button").label(label);
                a.apply(ring(el, t, 2.))
            }
            None => el.child(content),
        })
    }
}
