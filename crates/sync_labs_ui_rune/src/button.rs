//! Button v2 candidate 01: round, quiet icon and row action (R1 "Redondo e discreto").
use crate::theme::{colour, spring, text_style};
use crate::{Icon, Node, Theme, Tx};
use rune as r;
use sync_labs_ui_tokens as tok;

/// A press handler with its state type erased until `build`.
pub(crate) struct Act(Box<dyn FnOnce(r::El) -> r::El>);
impl Act {
    pub(crate) fn apply(self, el: r::El) -> r::El {
        (self.0)(el)
    }
}

/// Pointer press, Space and Return (as the accepted HTML button, ahead of a default button) run
/// `f` once.
pub(crate) fn act<S: 'static>(f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Act {
    Act(Box::new(move |el: r::El| {
        el.on_press_tx(move |s: &mut S, tx| f(s, &mut Tx::new(tx)))
            .press_on_return()
    }))
}

/// Keyboard focus as accepted in R1: a 3 pt ring in `accent_text`.
pub(crate) fn ring(el: r::El, t: &Theme, offset: f32) -> r::El {
    el.focusable(true)
        .focus_ring(3., offset, colour(t.tone().accent_text))
}

enum Kind {
    Round,
    Icon,
    Row,
    TaskRow,
    PrimaryRow,
}

/// A named action with state and press callback owned by the application.
///
/// ```
/// use sync_labs_ui_rune::{Accent, Button, Theme, icons};
/// let _node = Button::accent_round("create", &icons::MAIS, "Criar tarefa")
///     .on_press(|count: &mut u32, _| *count += 1)
///     .build(&Theme::new(false, Accent::Blue));
/// ```
pub struct Button {
    key: String,
    kind: Kind,
    icon: Option<&'static Icon>,
    label: String,
    disabled: bool,
    expanded: Option<bool>,
    controls: Option<String>,
    chevron: bool,
    fit_row: bool,
    ink: Option<tok::Rgba>,
    act: Option<Act>,
}
impl Button {
    fn new(key: String, kind: Kind, icon: Option<&'static Icon>, label: String) -> Button {
        Button {
            key,
            kind,
            icon,
            label,
            disabled: false,
            expanded: None,
            controls: None,
            chevron: false,
            fit_row: false,
            ink: None,
            act: None,
        }
    }
    /// 32, pill, accent fill.
    pub fn accent_round(
        key: impl Into<String>,
        icon: &'static Icon,
        label: impl Into<String>,
    ) -> Button {
        Button::new(key.into(), Kind::Round, Some(icon), label.into())
    }
    /// 32, pill, neutral fill and border.
    pub fn icon(key: impl Into<String>, icon: &'static Icon, label: impl Into<String>) -> Button {
        Button::new(key.into(), Kind::Icon, Some(icon), label.into())
    }
    /// A full-width row (menu, list).
    pub fn row(key: impl Into<String>, label: impl Into<String>) -> Button {
        Button::new(key.into(), Kind::Row, None, label.into())
    }
    /// A filled accent action with a visible text label.
    ///
    /// ```
    /// use sync_labs_ui_rune::{Button, Theme, Accent};
    /// let _ = Button::primary_row("send", "Send")
    ///     .on_press(|sent: &mut bool, _| *sent = true)
    ///     .build(&Theme::new(false, Accent::Blue));
    /// ```
    pub fn primary_row(key: impl Into<String>, label: impl Into<String>) -> Button {
        Button::new(key.into(), Kind::PrimaryRow, None, label.into())
    }
    /// A highlighted task row, with a card fill and accent start border.
    pub fn task_row(key: impl Into<String>, label: impl Into<String>) -> Button {
        Button::new(key.into(), Kind::TaskRow, None, label.into())
    }
    /// The row's leading icon.
    pub fn leading_icon(mut self, i: &'static Icon) -> Self {
        self.icon = Some(i);
        self
    }
    /// Show a decorative trailing disclosure mark on a row action. It is not a second control.
    pub fn chevron(mut self, on: bool) -> Self {
        self.chevron = on;
        self
    }
    pub(crate) fn fit_row(mut self, on: bool) -> Self {
        self.fit_row = on;
        self
    }
    /// The round or icon button's glyph ink, from an `IconRole` in a state (`role_for`).
    pub(crate) fn ink(mut self, c: tok::Rgba) -> Self {
        self.ink = Some(c);
        self
    }
    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }
    /// Exposes the expanded/collapsed state (a button that opens or closes something).
    pub fn expanded(mut self, e: bool) -> Self {
        self.expanded = Some(e);
        self
    }
    /// The key of the element this button opens or closes (`aria-controls`).
    pub fn controls(mut self, key: impl Into<String>) -> Self {
        self.controls = Some(key.into());
        self
    }
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.act = Some(act(f));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let size = tok::SIZE.round_button;
        let glyph = |i: &'static Icon, s: f32, c: tok::Rgba| {
            r::icon(i.rune_icon(), s)
                .key(format!("{}-icon", self.key))
                .color(colour(c))
                .a11y_hidden()
        };
        let mut el = match self.kind {
            Kind::Round | Kind::Icon => {
                let round = matches!(self.kind, Kind::Round);
                let ink = self.ink.unwrap_or(if round { q.on_accent } else { q.text });
                let mut el = r::row()
                    .size(size, size)
                    .center()
                    .radius(tok::RADIUS.pill)
                    .hover(if round {
                        // R1 brightness(.93): approximate with a black overlay in linear sRGB.
                        r::Color::BLACK.alpha(0.15)
                    } else {
                        colour(q.fill)
                    });
                if let Some(i) = self.icon {
                    el = el.child(glyph(i, tok::ICON.lg, ink));
                }
                if round {
                    el = el.fill(colour(q.accent));
                } else {
                    el = el.fill(colour(q.fill)).border(1., colour(q.sep));
                }
                el
            }
            Kind::Row | Kind::TaskRow | Kind::PrimaryRow => {
                let primary = matches!(self.kind, Kind::PrimaryRow);
                let mut el = r::row()
                    .min_h(size)
                    .padding(tok::SPACE.s)
                    .gap(tok::SPACE.s)
                    .center_y()
                    .radius(tok::RADIUS.row)
                    .hover(colour(q.fill));
                el = if self.fit_row {
                    el.w_fit().min_w(size).shrink()
                } else {
                    el.w_full()
                };
                if primary {
                    el = el
                        .center()
                        .radius(tok::RADIUS.control)
                        .fill(colour(q.accent))
                        .hover(r::Color::BLACK.alpha(0.15));
                }
                if matches!(self.kind, Kind::TaskRow) {
                    el = el
                        .radius(tok::RADIUS.check)
                        .fill(colour(q.card))
                        .border_sides([0., 0., 0., 3.], colour(q.accent_text))
                        .border_layout();
                }
                if let Some(i) = self.icon {
                    el = el.child(glyph(i, tok::ICON.md, q.text));
                }
                let label = r::text(self.label.clone())
                    .font(text_style(if primary {
                        tok::TYPE.body_strong
                    } else {
                        tok::TYPE.body
                    }))
                    .color(colour(if primary { q.on_accent } else { q.text }))
                    .a11y_hidden();
                let label = if self.fit_row {
                    label.wrap_anywhere().shrink().min_w(0.)
                } else {
                    label.truncate()
                };
                if self.chevron {
                    el.child(label.grow(1.).shrink()).child(
                        r::text("›")
                            .key(format!("{}-chevron", self.key))
                            .font(text_style(tok::TYPE.body))
                            .color(colour(q.text2))
                            .a11y_hidden(),
                    )
                } else {
                    el.child(label)
                }
            }
        };
        el = el.key(self.key).role("button").label(self.label);
        if let Some(e) = self.expanded {
            el = el.expanded(e);
        }
        if let Some(c) = self.controls {
            el = el.controls(c);
        }
        if self.disabled {
            el = el.disabled(true).layer_opacity(0.55);
        } else {
            let calm = spring(tok::SPRING.press);
            el = ring(el, t, 2.).press_scale(0.95).press_motion(calm, calm);
            if let Some(a) = self.act {
                el = a.apply(el);
            }
        }
        Node::from_el(el)
    }
}
