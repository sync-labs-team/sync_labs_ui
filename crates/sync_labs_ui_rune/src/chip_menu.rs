//! Line 8 of the catalogue: ChipMenu (R3 option 2, "Chip com contorno").
use crate::button::{Act, act};
use crate::theme::{colour, shadow, spring, text_style};
use crate::{Node, Theme, Tx, icons};
use rune as r;
use rune_kit as rk;
use std::rc::Rc;
use sync_labs_ui_core::choice::{Choice, valid_index};
use sync_labs_ui_tokens as tok;

/// A chip naming its current value; it opens a menu of radio rows under it. The app owns which
/// chip is open (`OneOpen`) and the choice. Keys: chip = key; "{key}-label", "{key}-value",
/// "{key}-arrow"; the open surface "{key}-menu"; rows "{key}-item-{i}" with "-label" and
/// "-mark" children.
/// ```
/// use sync_labs_ui_rune::{Accent, ChipMenu, Theme};
/// let mut overlays=Vec::new();
/// let chip=ChipMenu::new("filter", "Projeto", &["A", "B"])
///     .current(Some(0)).build(&Theme::new(false, Accent::Blue), &mut overlays);
/// let _=chip;
/// ```
pub struct ChipMenu {
    key: String,
    label: String,
    items: Vec<String>,
    current: Option<usize>,
    open: bool,
    toggle: Option<Act>,
    // No `type` alias: `public_api_is_neutral` rejects any alias that names Rune.
    pick: Option<Box<dyn Fn(r::El, usize) -> r::El>>,
    close: Option<Box<dyn FnOnce(r::El, String) -> r::El>>,
}
impl ChipMenu {
    pub fn new<T: AsRef<str>>(
        key: impl Into<String>,
        label: impl Into<String>,
        items: &[T],
    ) -> ChipMenu {
        ChipMenu {
            key: key.into(),
            label: label.into(),
            items: items.iter().map(|i| i.as_ref().to_owned()).collect(),
            current: None,
            open: false,
            toggle: None,
            pick: None,
            close: None,
        }
    }
    /// The value shown on the chip and the checked row; `None` shows only the label.
    pub fn current(mut self, i: Option<usize>) -> Self {
        self.current = i;
        self
    }
    /// Pass `OneOpen::is_open(&key)`.
    pub fn open(mut self, o: bool) -> Self {
        self.open = o;
        self
    }
    /// Pointer, Return and Space on the chip.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.toggle = Some(act(f));
        self
    }
    /// Pointer, Return or Space on row `i`. The app closes the menu.
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, &mut Tx<'_>) + Clone + 'static,
    ) -> Self {
        self.pick = Some(Box::new(move |el: r::El, i: usize| {
            let f = f.clone();
            el.on_press_tx(move |s: &mut S, tx| f(s, i, &mut Tx::new(tx)))
        }));
        self
    }
    /// Escape, or focus leaving the menu for anything but its own chip (whose toggle closes it).
    /// May come more than once for one closing: the app closes, idempotently. With it, the menu
    /// focuses its checked row (else the first) whenever it appears, however the app opened it.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        let chip = self.key.clone();
        self.close = Some(Box::new(move |el: r::El, row: String| {
            let f = Rc::new(f);
            let g = f.clone();
            // Accepted `buttons[chosen].focus()`, shown: Rune's menu rows ignore Return and Space
            // and spend the first arrow on revealing an unseen highlight (AppKit), while the
            // accepted HTML acts on the first key.
            el.on_mount(move |_: &mut S, tx| tx.focus(row.clone(), true))
                .on_key(move |s: &mut S, ev: &r::KeyEvent, tx| {
                    let esc = ev.key == r::Key::Escape;
                    if esc {
                        f(s, &mut Tx::new(tx));
                    }
                    esc
                })
                .on_focus_within_change(move |s: &mut S, within, tx| {
                    if !within && tx.focused() != Some(chip.as_str()) {
                        g(s, &mut Tx::new(tx))
                    }
                })
        }));
        self
    }
    /// The chip; while open, its menu goes into `layer` (pass it to `root`).
    pub fn build(self, t: &Theme, layer: &mut Vec<Node>) -> Node {
        let q = t.tone();
        let key = self.key;
        let current = valid_index(self.items.len(), self.current);
        let empty = self.items.is_empty();
        let open = self.open && !empty;
        let value = current.and_then(|i| self.items.get(i));
        // Accepted `.caption`: callout size on the body's 21 line.
        let small = tok::Text {
            line: tok::TYPE.body.line,
            ..tok::TYPE.callout
        };
        let strong = tok::Text {
            weight: 600,
            ..tok::TYPE.body
        };
        let say = |words: &str, token: tok::Text, paint: tok::Rgba| {
            r::text(words.to_owned())
                .font(text_style(token))
                .color(colour(paint))
                .a11y_hidden()
        };
        // Accepted `⌄` turning 180°, drawn (the glyph may be missing from the bundled Inter).
        let arrow = r::canvas(r::Shape::new().stroke(
            [[4., 6.], [8., 10.], [12., 6.]],
            1.5,
            colour(q.text),
        ))
        .key(format!("{key}-arrow"))
        .size(16., 16.)
        .rotate(if open { std::f32::consts::PI } else { 0. })
        .rotate_motion(spring(tok::SPRING.toggle))
        .a11y_hidden();
        let mut chip = r::col()
            .key(key.clone())
            .role("button")
            .label(match value {
                Some(v) => format!("{} {v}", self.label),
                None => self.label.clone(),
            })
            .a11y_value(value.map(String::as_str).unwrap_or(if empty {
                "Sem opções"
            } else {
                "Sem seleção"
            }))
            .has_popup(r::HasPopup::Menu)
            .expanded(open)
            .fill(colour(q.card))
            .border(1., colour(q.text2))
            .border_layout()
            .radius(tok::RADIUS.control)
            .px(tok::SPACE.m)
            .py(tok::SPACE.s)
            .gap(1.) // A one-point vertical gap, smaller than the spacing scale.
            .child(
                say(&self.label, small, q.text2)
                    .key(format!("{key}-label"))
                    .w_full(),
            );
        let mut values = r::row().w_full().gap(tok::SPACE.s).center_y();
        if let Some(v) = value {
            values = values.child(say(v, strong, q.text).key(format!("{key}-value")).grow(1.));
        } else if empty {
            values = values.child(
                say("Sem opções", small, q.text2)
                    .key(format!("{key}-empty"))
                    .grow(1.),
            );
        } else {
            values = values.child(r::el().grow(1.));
        }
        if open {
            chip = chip.controls(format!("{key}-menu"));
        }
        chip = chip.child(values.child(arrow));
        if empty {
            chip = chip.disabled(true);
        } else {
            chip = crate::button::ring(chip, t, 2.);
            if let Some(toggle) = self.toggle {
                chip = toggle.apply(chip);
            }
        }
        if open {
            let n = self.items.len();
            let rows = self.items.iter().enumerate().map(|(i, item)| {
                let on = current == Some(i);
                let row_key = format!("{key}-item-{i}");
                let weight = if on { strong } else { tok::TYPE.body };
                let mut row = r::row()
                    .key(row_key.clone())
                    .role("menuitemradio")
                    .checked(on)
                    .label(item.clone())
                    .focusable(true)
                    .focus_highlight(colour(q.fill))
                    .w_full()
                    .padding(tok::SPACE.s)
                    .gap(tok::SPACE.s)
                    .justify_between()
                    .center_y()
                    .border_sides([0., 0., 1., 0.], colour(q.sep))
                    .border_layout()
                    // Accepted `onkeydown`: Up and Down wrap over the rows; Tab walks them natively.
                    .on_key_any({
                        let key = key.clone();
                        move |ev: &r::KeyEvent, tx| {
                            let mut choice = Choice {
                                len: n,
                                selected: i,
                            };
                            match ev.key {
                                r::Key::Down => choice.step(1),
                                r::Key::Up => choice.step(-1),
                                r::Key::Home => choice.selected = 0,
                                r::Key::End => choice.selected = n.saturating_sub(1),
                                _ => return false,
                            }
                            tx.focus(format!("{key}-item-{}", choice.selected), true);
                            true
                        }
                    })
                    .child(
                        say(item, weight, q.text)
                            .key(format!("{row_key}-label"))
                            .truncate()
                            .grow(1.)
                            .shrink(),
                    );
                if on {
                    row = row.child(
                        r::icon(icons::VISTO.rune_icon(), tok::ICON.md)
                            .key(format!("{row_key}-mark"))
                            .color(colour(q.accent_text))
                            .a11y_hidden(),
                    );
                }
                match &self.pick {
                    Some(pick) => pick(row, i),
                    None => row,
                }
            });
            let mut surface = r::col()
                .key(format!("{key}-menu"))
                .role("menu")
                .label(self.label.clone())
                // The padding is part of the accepted `.chip-wrap`: a press there keeps the menu (an unfocusable
                // padding is no press target, so the press would blur; this one never takes
                // focus on click or Tab).
                .focusable(true)
                .tab_index(-1)
                .preserve_focus_on_press(true)
                .w(tok::SIZE.menu)
                .padding(tok::SPACE.s)
                .fill(colour(q.menu))
                .radius(tok::RADIUS.group)
                .focus_return(key.clone())
                .children(rows);
            surface = tok::SHADOW
                .menu
                .iter()
                .fold(surface, |el, l| el.box_shadow(shadow(q, l)));
            if let Some(close) = self.close {
                let row = format!("{key}-item-{}", current.unwrap_or(0));
                surface = close(surface, row);
            }
            // Accepted `@keyframes pop`: opacity 0 -> 1, scale .98 -> 1.
            let pop = spring(tok::SPRING.pop);
            let mut enter = r::Transition::scale(0.98);
            enter.insertion.opacity = 0.;
            let surface = rk::popover::anchored(
                crate::theme::kit(t),
                surface,
                &key,
                rk::Placement::BottomStart,
                tok::SPACE.xs,
            )
            .transition(enter.springs(r::SpringPair::new(pop, pop)));
            layer.push(Node::from_el(surface));
        }
        Node::from_el(chip)
    }
}
