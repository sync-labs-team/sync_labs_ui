//! Line 21 of the catalogue: CommandPalette (command-palette option 2).
//! Built from `r::col` on the layer: the kit has no palette (falta 26), its `Combobox` brings its
//! own frame, and its `list_nav` is private (falta 24), so the arrows come from the core
//! `list_nav`. The search is the kit's `Fold`, as it comes.
use crate::overlay::{self, Closer};
use crate::theme::{colour, kit, shadow, spring, text_style};
use crate::{Icon, Node, TextEdit, Theme, Tx, icons};
use rune as r;
use rune_kit as rk;
use std::any::Any;
use std::rc::Rc;
use sync_labs_ui_core::list_nav::ListNav;
use sync_labs_ui_tokens as tok;

/// Entry scale (1b:1275): not a token.
pub(crate) const POP_SCALE: f32 = 0.9;
/// Entry rise (1b:1275): not a token.
pub(crate) const POP_RISE: f32 = 4.;
/// The list's height before it scrolls inside (v5:472): not a token.
pub(crate) const LIST_MAX: f32 = 360.;
/// The status badge's text, 12/700 (v5:477): not a token.
pub(crate) const BADGE_TEXT: tok::Text = tok::Text {
    weight: 700,
    ..tok::TYPE.callout
};

/// Whether `text` holds `query` as a person expects: without accents or case ("revisao" finds
/// "Revisão"); an empty query matches everything. The comparison for `behavior::search::filter`.
pub fn fold_matches(text: &str, query: &str) -> bool {
    rk::search::Fold::default().contains(text, query)
}

enum Lead {
    None,
    Icon(&'static Icon),
    Badge(String, tok::Rgba),
}

/// A row of a [`CommandPalette`]. Keyed "{palette}-row-{key}", with "-title", "-keys", "-id",
/// "-status" and, when chosen, "-bar".
pub struct PaletteRow {
    key: String,
    title: String,
    lead: Lead,
    keys: Option<String>,
    id: Option<String>,
    status: Option<(String, tok::Rgba, tok::Rgba)>,
    // No `type` alias: `public_api_is_neutral` rejects any alias that names Rune.
    press: Option<Box<dyn FnOnce(r::El) -> r::El>>,
    pick: Option<Box<dyn Any>>,
}
impl PaletteRow {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> PaletteRow {
        PaletteRow {
            key: key.into(),
            title: title.into(),
            lead: Lead::None,
            keys: None,
            id: None,
            status: None,
            press: None,
            pick: None,
        }
    }
    /// A 16 icon in a 26 box on `fill` (an action).
    pub fn icon(mut self, i: &'static Icon) -> Self {
        self.lead = Lead::Icon(i);
        self
    }
    /// A letter in white on `fill` in the 26 box (the task's organisation).
    pub fn badge(mut self, letter: impl Into<String>, fill: tok::Rgba) -> Self {
        self.lead = Lead::Badge(letter.into(), fill);
        self
    }
    /// The shortcut at the right ("Ctrl N").
    pub fn keys(mut self, text: impl Into<String>) -> Self {
        self.keys = Some(text.into());
        self
    }
    /// The task's id before its status ("ALF-18"), `caption` in `text2`, tabular.
    pub fn id(mut self, text: impl Into<String>) -> Self {
        self.id = Some(text.into());
        self
    }
    /// The task's status at the right: a badge in its colour `fill` with `ink` (`on_status`, or
    /// `on_accent` on the accent).
    pub fn status(mut self, text: impl Into<String>, fill: tok::Rgba, ink: tok::Rgba) -> Self {
        self.status = Some((text.into(), fill, ink));
        self
    }
    /// A press on the row, or Return while it is the chosen one. The app closes the palette.
    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        let f: Closer<S> = Rc::new(f);
        let g = f.clone();
        self.press = Some(Box::new(move |el: r::El| {
            el.on_press_tx(move |s: &mut S, tx| g(s, &mut Tx::new(tx)))
        }));
        self.pick = Some(Box::new(f));
        self
    }
}

/// The app's choice of row, shared by the keys, the edit and the pointer.
type Select<S> = Rc<dyn Fn(&mut S, usize, &mut Tx<'_>)>;

/// The field and the rows, as the keys and the pointer get wired.
struct Parts {
    input: r::El,
    rows: Vec<r::El>,
}

/// What the panel's mount needs: who opened it and the field to focus.
struct Mount {
    opener: Option<String>,
    input: String,
}

/// What the keys of a built palette need: each row's key, its pick and the chosen one.
struct Rows {
    keys: Vec<String>,
    picks: Vec<Option<Box<dyn Any>>>,
    selected: usize,
}

/// The Ctrl K palette: a search field over the app's groups of rows, in a solid `menu` panel
/// `min(SIZE.palette, W − 32)` wide and vertically centered over a `scrim_dialog` scrim. Rows in
/// groups split by a rule (each group named for the reader only); the chosen row on `card` with an
/// accent border is the field's active descendant (what a reader hears). The letters the query found are bold. Up and Down stop at the ends (core `list_nav`),
/// the pointer chooses, Return or a press opens the row, Escape and the scrim close, and focus
/// goes back to the [`opener`](Self::opener). The app filters (`behavior::search::filter` with
/// [`fold_matches`]), keeps the chosen index and the query, and opens it from its shell (Ctrl K).
/// Keys: `key` (the panel), "{key}-scrim", "{key}-field", "{key}-input", "{key}-list",
/// "{key}-more", "{key}-empty", "{key}-foot" and the rows.
///
/// ```
/// use sync_labs_ui_rune::{CommandPalette, TextEdit, Accent, Theme};
/// let t = Theme::new(false, Accent::Blue);
/// let mut layer = Vec::new();
/// CommandPalette::new("palette", "Buscar", &TextEdit::default(), "Consulta").loading("Carregando").build(&t, &mut layer);
/// ```
pub struct CommandPalette {
    key: String,
    label: String,
    edit: r::TextEdit,
    placeholder: String,
    groups: Vec<(String, Vec<PaletteRow>)>,
    more: Option<String>,
    empty: Option<String>,
    loading: Option<String>,
    selected: usize,
    esc_key: Option<String>,
    hints: Vec<(Vec<String>, String)>,
    opener: Option<String>,
    reduced: bool,
    // No `type` alias: `public_api_is_neutral` rejects any alias that names Rune.
    edit_with: Option<Box<dyn FnOnce(r::El) -> r::El>>,
    select: Option<Box<dyn FnOnce(Parts, Rows) -> Parts>>,
    close: Option<Box<dyn FnOnce(r::El, Mount) -> r::El>>,
}
impl CommandPalette {
    /// `label` names the dialog and the field ("Buscar ou agir"); `query` is the app's text.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        query: &TextEdit,
        placeholder: impl Into<String>,
    ) -> CommandPalette {
        CommandPalette {
            key: key.into(),
            label: label.into(),
            edit: query.inner().clone(),
            placeholder: placeholder.into(),
            groups: Vec::new(),
            more: None,
            empty: None,
            loading: None,
            selected: 0,
            esc_key: None,
            hints: Vec::new(),
            opener: None,
            reduced: false,
            edit_with: None,
            select: None,
            close: None,
        }
    }
    /// A group of rows; `name` is heard, not shown (a rule splits the groups).
    pub fn group(mut self, name: impl Into<String>, rows: Vec<PaletteRow>) -> Self {
        self.groups.push((name.into(), rows));
        self
    }
    /// Under the last group, when the app found more than it shows ("e mais 2 tarefas · …").
    pub fn more(mut self, text: impl Into<String>) -> Self {
        self.more = Some(text.into());
        self
    }
    /// Shown when there is no row ("Nada encontrado para “qwz”.").
    pub fn empty(mut self, text: impl Into<String>) -> Self {
        self.empty = Some(text.into());
        self
    }
    /// A pending data request: old results cannot be selected while loading.
    pub fn loading(mut self, text: impl Into<String>) -> Self {
        self.loading = Some(text.into());
        self
    }
    /// The chosen row, counting across the groups (the app keeps it).
    pub fn selected(mut self, i: usize) -> Self {
        self.selected = i;
        self
    }
    /// The key cap at the end of the field ("Esc").
    pub fn esc_key(mut self, text: impl Into<String>) -> Self {
        self.esc_key = Some(text.into());
        self
    }
    /// One entry of the foot: key caps and what they do (["↑", "↓"], "escolher").
    pub fn hint(mut self, keys: &[&str], text: impl Into<String>) -> Self {
        self.hints
            .push((keys.iter().map(|k| (*k).to_owned()).collect(), text.into()));
        self
    }
    /// The key focus goes back to when the palette goes.
    pub fn opener(mut self, key: impl Into<String>) -> Self {
        self.opener = Some(key.into());
        self
    }
    /// Pass `Ctx::reduced_motion`.
    pub fn reduced_motion(mut self, on: bool) -> Self {
        self.reduced = on;
        self
    }
    /// The query's editor in the app state.
    pub fn on_edit<S: 'static>(
        mut self,
        f: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    ) -> Self {
        self.edit_with = Some(Box::new(move |el: r::El| {
            el.on_edit(move |s: &mut S| f(s).inner_mut())
        }));
        self
    }
    /// The chosen row changes: Up, Down, the pointer, and back to 0 as the query changes. With it,
    /// Return opens the chosen row.
    pub fn on_select<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f: Select<S> = Rc::new(f);
        self.select = Some(Box::new(move |parts: Parts, w: Rows| {
            wire_select(parts, w, f)
        }));
        self
    }
    /// Escape or a press on the scrim. The app closes it.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        let f: Closer<S> = Rc::new(f);
        self.close = Some(Box::new(move |panel: r::El, m: Mount| {
            let Mount { opener, input } = m;
            // The field takes focus as the palette opens.
            let panel = panel.on_mount(move |_: &mut S, tx| tx.focus(input.clone(), false));
            overlay::modal(panel, opener, f)
        }));
        self
    }
    /// The scrim and the panel go into `layer` (pass it to `root`).
    pub fn build(self, t: &Theme, layer: &mut Vec<Node>) {
        let q = t.tone();
        let s = tok::SPACE;
        let key = self.key;
        let still = self.reduced;
        layer.push(Node::from_el(overlay::scrim(
            format!("{key}-scrim"),
            q.scrim_dialog,
            still,
        )));
        let cap = |words: String, key: Option<String>| {
            let mut words = r::text(words)
                .font(text_style(tok::TYPE.badge))
                .color(colour(q.text2));
            if let Some(k) = key {
                words = words.key(k);
            }
            r::row()
                .px(s.xs)
                .py(s.xxs)
                .radius(tok::RADIUS.check)
                .border(1., colour(q.sep))
                .child(words)
                .a11y_hidden()
        };
        let query = self.edit.text.clone();
        let fold = rk::search::Fold::default();

        // Rows, in order across the groups.
        let groups_in = if self.loading.is_some() {
            Vec::new()
        } else {
            self.groups
        };
        let n: usize = groups_in.iter().map(|(_, r)| r.len()).sum();
        let chosen = self.selected.min(n.saturating_sub(1));
        let mut row_keys = Vec::new();
        let mut picks = Vec::new();
        let mut built: Vec<(String, Vec<r::El>)> = Vec::new();
        let mut index = 0;
        for (name, rows) in groups_in {
            let mut els = Vec::new();
            for row in rows {
                let rk_ = format!("{key}-row-{}", row.key);
                let on = index == chosen;
                let lead = match &row.lead {
                    Lead::None => None,
                    Lead::Icon(i) => Some(
                        r::row()
                            .size(26., 26.)
                            .radius(tok::RADIUS.control)
                            .fill(colour(q.fill))
                            .center()
                            .child(r::icon(i.rune_icon(), tok::ICON.md).color(colour(q.text2))),
                    ),
                    Lead::Badge(letter, fill) => Some(
                        r::row()
                            .size(26., 26.)
                            .radius(tok::RADIUS.control)
                            .fill(colour(*fill))
                            .center()
                            .child(
                                r::text(letter.clone())
                                    .font(text_style(BADGE_TEXT))
                                    // White letter, literal in the accepted HTML (`.pa-org`), as Avatar.
                                    .color(r::Color::WHITE),
                            ),
                    ),
                };
                let hits: Vec<r::Span> = if query.trim().is_empty() {
                    Vec::new()
                } else {
                    fold.find(&row.title, query.trim())
                        .into_iter()
                        .map(|h| {
                            r::Span::new(h.start, h.end)
                                .weight(f32::from(tok::TYPE.body_strong.weight))
                        })
                        .collect()
                };
                let mut el = r::row()
                    .key(rk_.clone())
                    .role("option")
                    .label(match &row.status {
                        Some((st, ..)) => format!("{}, {st}", row.title),
                        None => row.title.clone(),
                    })
                    .focus_selected(on)
                    .w_full()
                    .items_center()
                    .gap(s.m)
                    .py(s.s)
                    .px(s.m)
                    .radius(tok::RADIUS.row);
                if on {
                    el = el
                        .fill(colour(q.card))
                        // Reserve the intentional 1 px border inside the row.
                        .px(s.m + 1.)
                        .py(s.s + 1.)
                        .border(1., colour(q.accent_text));
                }
                if let Some(l) = lead {
                    el = el.child(l.a11y_hidden());
                }
                el = el.child(
                    r::text(row.title.clone())
                        .key(format!("{rk_}-title"))
                        .font(text_style(tok::TYPE.body))
                        .color(colour(q.text))
                        .spans(hits)
                        .grow(1.)
                        .shrink()
                        .truncate()
                        .a11y_hidden(),
                );
                if let Some(k) = row.keys {
                    el = el.child(cap(k, Some(format!("{rk_}-keys"))));
                }
                if let Some(id) = row.id {
                    el = el.child(
                        r::text(id)
                            .key(format!("{rk_}-id"))
                            .font(text_style(tok::TYPE.caption))
                            .color(colour(q.text2))
                            .a11y_hidden(),
                    );
                }
                if let Some((st, fill, ink)) = row.status {
                    el = el.child(
                        r::text(st)
                            .key(format!("{rk_}-status"))
                            .font(text_style(BADGE_TEXT))
                            .color(colour(ink))
                            .fill(colour(fill))
                            .px(s.s)
                            .py(s.xxs)
                            .radius(tok::RADIUS.pill)
                            .a11y_hidden(),
                    );
                }
                if let Some(press) = row.press {
                    el = press(el);
                }
                row_keys.push(rk_);
                picks.push(row.pick);
                els.push(el);
                index += 1;
            }
            built.push((name, els));
        }

        // The field: icon, the query, the Esc cap; a 2 accent line under it (it holds focus).
        let mut input = r::text_input(&self.edit, text_style(tok::TYPE.palette_input))
            .key(format!("{key}-input"))
            .grow(1.)
            .shrink()
            .color(colour(q.text))
            .placeholder(self.placeholder.clone(), colour(q.text2))
            .caret(colour(q.text), kit(t).selection())
            .label(self.label.clone())
            .auto_complete(r::AutoComplete::List)
            .controls(format!("{key}-list"));
        if let Some(active) = row_keys.get(chosen) {
            input = input.active_descendant(active.clone());
        }
        if let Some(f) = self.edit_with {
            input = f(input);
        }
        let counts: Vec<usize> = built.iter().map(|(_, els)| els.len()).collect();
        let flat: Vec<r::El> = built
            .iter_mut()
            .flat_map(|(_, els)| els.drain(..))
            .collect();
        let parts = Parts { input, rows: flat };
        let Parts {
            input,
            rows: mut flat,
        } = match self.select {
            Some(f) => f(
                parts,
                Rows {
                    keys: row_keys,
                    picks,
                    selected: chosen,
                },
            ),
            None => parts,
        };
        let mut field = r::row()
            .key(format!("{key}-field"))
            .w_full()
            .items_center()
            .gap(s.m)
            .px(s.xl)
            .py(s.l)
            .border_sides([0., 0., 1., 0.], colour(q.sep))
            .child(
                r::icon(icons::BUSCAR.rune_icon(), tok::ICON.lg)
                    .color(colour(q.text2))
                    .a11y_hidden(),
            )
            .child(input)
            .child(
                r::el()
                    .pin(Some(0.), None, Some(0.), Some(0.))
                    .h(s.xxs)
                    .fill(colour(q.accent))
                    .a11y_hidden(),
            );
        if let Some(esc) = self.esc_key {
            field = field.child(cap(esc, None));
        }

        // The list: groups split by a rule, named for the reader only.
        let mut list = r::col()
            .key(format!("{key}-list"))
            .role("listbox")
            .label(self.label.clone())
            .w_full()
            .max_h(LIST_MAX)
            .padding(s.s)
            .scroll(r::ScrollSpec {
                stick_bottom: false,
            });
        let groups = built.len();
        let mut rest = flat.drain(..);
        for (gi, ((name, _), count)) in built.into_iter().zip(counts).enumerate() {
            let mut g = r::col().role("group").label(name).w_full();
            if gi > 0 {
                g = g
                    .mt(s.s)
                    .pt(s.s)
                    .border_sides([1., 0., 0., 0.], colour(q.sep));
            }
            g = g.children(rest.by_ref().take(count));
            if gi + 1 == groups
                && let Some(more) = self.more.clone()
            {
                g = g.child(
                    r::text(more)
                        .key(format!("{key}-more"))
                        .font(text_style(tok::TYPE.callout))
                        .color(colour(q.text2))
                        .py(s.s)
                        .px(s.m),
                );
            }
            list = list.child(g);
        }
        if n == 0
            && let Some(empty) = self.loading.clone().or(self.empty)
        {
            list = list.child(
                r::text(empty)
                    .key(format!(
                        "{key}-{}",
                        if self.loading.is_some() {
                            "loading"
                        } else {
                            "empty"
                        }
                    ))
                    .live_region(r::LiveRegion::Polite)
                    .role("status")
                    .font(text_style(tok::TYPE.body))
                    .color(colour(q.text2))
                    .py(s.s)
                    .px(s.m)
                    .wrap(),
            );
        }

        let mut panel = r::col()
            .key(key.clone())
            .role("dialog")
            .label(self.label)
            .w(tok::SIZE.palette)
            .shrink()
            .radius(tok::RADIUS.field)
            .fill(colour(q.menu))
            .clip_rounded(tok::RADIUS.field)
            // The layer carries the motion; the panel adds no fade of its own.
            .transition(r::Transition::none())
            .child(field)
            .child(list);
        if !self.hints.is_empty() {
            panel = panel.child(
                r::row()
                    .key(format!("{key}-foot"))
                    .w_full()
                    .flex_wrap()
                    .gap(s.l)
                    .py(s.s)
                    .px(s.xl)
                    .border_sides([1., 0., 0., 0.], colour(q.sep))
                    .a11y_hidden()
                    .children(self.hints.into_iter().map(|(keys, words)| {
                        r::row()
                            .gap(s.xs)
                            .items_center()
                            .children(keys.into_iter().map(|k| cap(k, None)))
                            .child(
                                r::text(words)
                                    .font(text_style(tok::TYPE.callout))
                                    .color(colour(q.text2)),
                            )
                    })),
            );
        }
        panel = overlay::MODAL_SHADOW
            .iter()
            .fold(panel, |el, l| el.box_shadow(shadow(q, l)));
        panel = match self.close {
            Some(close) => close(
                panel,
                Mount {
                    opener: self.opener,
                    input: format!("{key}-input"),
                },
            ),
            None => panel.modal_trap(),
        };
        // Rune plays the transition of the element that mounts: the layer's. Accepted
        // `scale(.9) translateY(-4px)` from the top centre, fading in.
        let travel = if still {
            r::Transition::none()
        } else {
            let pop = spring(tok::SPRING.pop);
            let mut enter = r::Transition::scale_anchor(POP_SCALE, r::Vec2::new(0.5, 0.))
                .combined(r::Transition::offset(0., -POP_RISE));
            enter.insertion.opacity = 0.;
            enter.removal.opacity = 0.;
            enter.springs(r::SpringPair::new(pop, pop))
        };
        layer.push(Node::from_el(
            r::row()
                .key(format!("{key}-layer"))
                .absolute(0., 0.)
                .w_full()
                .h_full()
                .px(s.l)
                .justify_center()
                .items_center()
                .transition(travel)
                .child(panel),
        ));
    }
}

/// Up and Down (stopping at the ends), Return and the pointer, as the accepted `setSel`/`runSel`.
fn wire_select<S: 'static>(parts: Parts, w: Rows, select: Select<S>) -> Parts {
    let Parts { input, rows } = parts;
    let n = w.keys.len();
    let at = w.selected;
    let picks: Vec<Option<Closer<S>>> = w
        .picks
        .into_iter()
        .map(|p| p.and_then(|p| p.downcast_ref::<Closer<S>>().cloned()))
        .collect();
    let (on_key, on_change) = (select.clone(), select.clone());
    let input = input
        .on_input_key(move |s: &mut S, ev: &r::KeyEvent, tx| {
            let mut nav = ListNav::new(vec![true; n], at);
            match ev.key {
                r::Key::Down => nav.down_stop(),
                r::Key::Up => nav.up_stop(),
                r::Key::Enter => {
                    if let Some(Some(pick)) = picks.get(at) {
                        pick(s, &mut Tx::new(tx));
                    }
                    return true;
                }
                _ => return false,
            }
            if n > 0 {
                on_key(s, nav.at, &mut Tx::new(tx));
            }
            true
        })
        .on_input_change(move |s: &mut S, tx| on_change(s, 0, &mut Tx::new(tx)));
    let rows = rows
        .into_iter()
        .enumerate()
        .map(|(i, el)| {
            let f = select.clone();
            el.on_hover_change(move |s: &mut S, inside, tx| {
                if inside {
                    f(s, i, &mut Tx::new(tx))
                }
            })
        })
        .collect();
    Parts { input, rows }
}
