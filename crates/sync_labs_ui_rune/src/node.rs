use crate::layout::{Align, Drag, Enter, LayoutDirection, Rect, Role, Side};
use crate::theme::{colour, shadow, text_style};
use crate::{Ic, Icon, IconSize, Theme, Tx};
use rune as r;
use sync_labs_ui_tokens as tok;

pub struct Node {
    pub(crate) el: r::El,
    text_len: usize,
}
impl Node {
    pub(crate) fn from_el(el: r::El) -> Self {
        Self { el, text_len: 0 }
    }
    fn map(self, f: impl FnOnce(r::El) -> r::El) -> Self {
        Self {
            el: f(self.el),
            text_len: self.text_len,
        }
    }
    pub fn child(self, n: Node) -> Self {
        self.map(|el| el.child(n.el))
    }
    pub fn children(self, it: impl IntoIterator<Item = Node>) -> Self {
        self.map(|el| el.children(it.into_iter().map(|n| n.el)))
    }
    pub fn w(self, v: f32) -> Self {
        self.map(|el| el.w(v))
    }
    pub fn h(self, v: f32) -> Self {
        self.map(|el| el.h(v))
    }
    /// Preferred width over height when one dimension is determined by the layout.
    /// Explicit width and height take priority; non-finite or non-positive ratios clear it.
    ///
    /// ```
    /// use sync_labs_ui_rune::{col, text};
    /// let _ = col().w_full().max_w(480.).aspect_ratio(16. / 9.)
    ///     .center().child(text("Preview"));
    /// ```
    pub fn aspect_ratio(self, ratio: f32) -> Self {
        self.map(|el| el.aspect_ratio(ratio))
    }
    pub fn w_full(self) -> Self {
        self.map(r::El::w_full)
    }
    pub fn h_full(self) -> Self {
        self.map(r::El::h_full)
    }
    pub fn grow(self, f: f32) -> Self {
        self.map(|el| el.grow(f))
    }
    pub fn shrink(self) -> Self {
        self.map(r::El::shrink)
    }
    pub fn min_w(self, v: f32) -> Self {
        self.map(|el| el.min_w(v))
    }
    pub fn max_w(self, v: f32) -> Self {
        self.map(|el| el.max_w(v))
    }
    pub fn min_h(self, v: f32) -> Self {
        self.map(|el| el.min_h(v))
    }
    pub fn gap(self, v: f32) -> Self {
        self.map(|el| el.gap(v))
    }
    pub fn pad(self, v: f32) -> Self {
        self.map(|el| el.padding(v))
    }
    pub fn pad_xy(self, x: f32, y: f32) -> Self {
        self.map(|el| el.px(x).py(y))
    }
    pub fn pad_sides(self, top: f32, right: f32, bottom: f32, left: f32) -> Self {
        self.map(|el| el.pt(top).pr(right).pb(bottom).pl(left))
    }
    pub fn margin_sides(self, top: f32, right: f32, bottom: f32, left: f32) -> Self {
        self.map(|el| el.mt(top).mr(right).mb(bottom).ml(left))
    }
    /// Set layout and paragraph direction for this subtree, including mixed-direction islands.
    /// The engine resolves inherited direction; component-specific keyboard behavior may vary.
    ///
    /// ```
    /// use sync_labs_ui_rune::{LayoutDirection, row, text};
    /// let _ = row().direction(LayoutDirection::Rtl)
    ///     .child(text("שלום"))
    ///     .child(text("123").direction(LayoutDirection::Ltr));
    /// ```
    pub fn direction(self, direction: LayoutDirection) -> Self {
        self.map(|el| el.dir(direction.rune()))
    }
    pub fn align(self, a: Align) -> Self {
        self.map(|el| match a {
            Align::Start => el.items_start(),
            Align::Center => el.items_center(),
            Align::End => el.items_end(),
        })
    }
    pub fn center(self) -> Self {
        self.map(r::El::center)
    }
    pub fn justify_between(self) -> Self {
        self.map(r::El::justify_between)
    }
    pub fn wrap_children(self) -> Self {
        self.map(r::El::flex_wrap)
    }
    pub fn equal_columns(self, n: usize) -> Self {
        self.map(|el| el.equal_columns(n))
    }
    pub fn fill(self, c: tok::Rgba) -> Self {
        self.map(|el| el.fill(colour(c)))
    }
    pub fn radius(self, v: f32) -> Self {
        self.map(|el| el.radius(v))
    }
    pub fn radii(self, tl: f32, tr: f32, br: f32, bl: f32) -> Self {
        self.map(|el| el.corners([tl, tr, br, bl]))
    }
    pub fn border(self, w: f32, c: tok::Rgba) -> Self {
        self.map(|el| el.border(w, colour(c)))
    }
    pub fn rule(self, side: Side, c: tok::Rgba) -> Self {
        let mut widths = [0.; 4];
        widths[match side {
            Side::Top => 0,
            Side::Trailing => 1,
            Side::Bottom => 2,
            Side::Leading => 3,
        }] = 1.;
        self.map(|el| el.border_sides(widths, colour(c)))
    }
    pub fn opacity(self, o: f32) -> Self {
        self.map(|el| el.opacity(o))
    }
    /// Dynamic shadow colours resolve against the supplied theme, not a hidden default.
    pub fn shadow(self, theme: &Theme, layers: &[tok::ShadowLayer]) -> Self {
        self.map(|el| {
            layers
                .iter()
                .fold(el, |el, l| el.box_shadow(shadow(theme.tone(), l)))
        })
    }
    pub fn clip(self, radius: f32) -> Self {
        self.map(|el| el.clip_rounded(radius))
    }
    pub fn style(self, t: tok::Text) -> Self {
        self.map(|el| el.font(text_style(t)))
    }
    pub fn color(self, c: tok::Rgba) -> Self {
        self.map(|el| el.color(colour(c)))
    }
    pub fn truncate(self) -> Self {
        self.map(r::El::truncate)
    }
    pub fn wrap(self) -> Self {
        self.map(r::El::wrap)
    }
    pub fn selectable(self) -> Self {
        self.map(|el| el.selectable(true))
    }
    pub fn strike(self, on: bool) -> Self {
        let len = self.text_len;
        if on && len > 0 {
            self.map(|el| el.strike(0, len, None))
        } else {
            self
        }
    }
    pub fn scroll_y(self) -> Self {
        self.map(|el| {
            el.scroll(r::ScrollSpec {
                stick_bottom: false,
            })
        })
    }
    pub fn scroll_x(self) -> Self {
        self.map(r::El::scroll_x)
    }
    pub fn at(self, x: f32, y: f32) -> Self {
        self.map(|el| el.absolute(x, y))
    }
    pub fn key(self, k: impl Into<String>) -> Self {
        self.map(|el| el.key(k))
    }
    pub fn role(self, role: Role) -> Self {
        self.map(|el| el.role(role.tag()))
    }
    pub fn label(self, l: impl Into<String>) -> Self {
        self.map(|el| el.label(l))
    }
    /// Expose an application-owned value when it is not already the control's text.
    pub fn value(self, value: impl Into<String>) -> Self {
        self.map(|el| el.a11y_value(value))
    }
    /// Hide a purely decorative visual from assistive technology; never use for controls.
    pub fn decorative(self) -> Self {
        self.map(r::El::a11y_hidden)
    }
    pub fn focusable(self, on: bool) -> Self {
        self.map(|el| el.focusable(on))
    }
    pub fn focus_selected(self, on: bool) -> Self {
        self.map(|el| el.focus_selected(on))
    }
    pub fn live_region(self) -> Self {
        self.map(|el| el.live_region(r::LiveRegion::Polite))
    }
    pub fn on_press<S: 'static>(self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.map(|el| el.on_press_tx(move |s, tx| f(s, &mut Tx::new(tx))))
    }
    /// Handle Escape while this node or a descendant has keyboard focus. Return true to consume
    /// the key. Existing inner handlers run first, and other keys pass through unchanged.
    ///
    /// ```
    /// use sync_labs_ui_rune::{col, Button, Theme, Accent, icons};
    /// let _ = col().on_escape(|open: &mut bool, tx| {
    ///     if *open { *open = false; tx.focus("actions"); true } else { false }
    /// }).child(Button::accent_round("actions", &icons::MAIS, "Actions")
    ///     .on_press(|open: &mut bool, _| *open = !*open)
    ///     .build(&Theme::new(false, Accent::Blue)));
    /// ```
    pub fn on_escape<S: 'static>(self, f: impl Fn(&mut S, &mut Tx<'_>) -> bool + 'static) -> Self {
        self.map(|el| {
            el.chain_on_key(move |s, event, tx| {
                if event.key == r::Key::Escape {
                    f(s, &mut Tx::new(tx))
                } else {
                    false
                }
            })
        })
    }
    pub fn on_drag<S: 'static>(self, f: impl Fn(&mut S, &Drag, &mut Tx<'_>) + 'static) -> Self {
        self.map(|el| el.on_drag(move |s, d, tx| f(s, &Drag::from_rune(d), &mut Tx::new(tx))))
    }
    /// Right click (Ctrl+click on macOS) and, with focus on this node or inside it, the Menu key and
    /// Shift+F10: the point in window points, the anchor of a context menu.
    pub fn on_secondary_press<S: 'static>(
        self,
        f: impl Fn(&mut S, [f32; 2], &mut Tx<'_>) + 'static,
    ) -> Self {
        self.map(|el| el.on_secondary_press(move |s, p, tx| f(s, [p.x, p.y], &mut Tx::new(tx))))
    }
    pub fn on_layout<S: 'static>(self, f: impl Fn(&mut S, Rect) + 'static) -> Self {
        self.map(|el| el.on_layout(move |s, rect| f(s, Rect::from_array(rect))))
    }
    pub fn enter(self, e: Enter, s: tok::SpringSpec) -> Self {
        self.map(|el| el.transition(e.transition(s)))
    }
    pub fn enter_delay(self, seconds: f32) -> Self {
        self.map(|el| el.enter_delay(seconds))
    }
    pub fn animate(self, s: tok::SpringSpec) -> Self {
        self.map(|el| el.motion(crate::layout::spring(s)))
    }
    pub fn matched(self, id: impl Into<String>) -> Self {
        self.map(|el| el.matched(id))
    }
    #[cfg(test)]
    pub(crate) fn on_edit_internal<S: 'static>(
        self,
        f: impl for<'a> Fn(&'a mut S) -> &'a mut crate::TextEdit + 'static,
    ) -> Self {
        self.map(|el| el.on_edit(move |s| f(s).inner_mut()))
    }
}
pub fn col() -> Node {
    Node::from_el(r::col())
}
pub fn row() -> Node {
    Node::from_el(r::row())
}
pub fn layers() -> Node {
    Node::from_el(r::el())
}
pub fn spacer() -> Node {
    Node::from_el(r::spacer())
}
pub fn text(s: impl Into<String>) -> Node {
    let s = s.into();
    let text_len = s.len();
    Node {
        el: r::text(s).font(text_style(tok::TYPE.body)),
        text_len,
    }
}
pub fn icon(i: &'static Icon, size: f32) -> Node {
    Node::from_el(r::icon(i.rune_icon(), size))
}
impl Node {
    /// A catalogue icon at a token size, named by `Ic::label()` (an image in the tree). Ink it with
    /// `.color(role.color(tone))` and hide it with
    /// `.decorative()` when the control around it carries the name; `.label(..)` localizes it.
    pub fn icon(ic: Ic, size: IconSize) -> Node {
        icon(ic.icon(), size.px()).label(ic.label())
    }
}
