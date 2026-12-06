//! Line 19 of the catalogue: ContextMenu (R6 context-menu 3, "Vidro com status no topo e
//! ícones"). Built from `r::col` on `popover::anchored`: the kit's `context_menu` brings its own
//! frame (falta 13) and its arrows come from the kit's private `list_nav` (falta 24).
use crate::button::act;
use crate::theme::{colour, shadow, spring, text_style};
use crate::{Icon, Node, Segmented, Theme, Tx, icons};
use rune as r;
use rune_kit as rk;
use std::rc::Rc;
use sync_labs_ui_core::list_nav::ListNav;
use sync_labs_ui_tokens as tok;

/// Glass blur of the menu (v5:454): not a token.
pub(crate) const BLUR: f32 = 30.;
/// Entry scale on `SPRING.pop`, the accepted ChipMenu's (`chip_menu.rs`).
const POP_SCALE: f32 = 0.98;

/// The card focus goes back to after a pick (none when the row `leaves`).
struct Back(Option<String>);
/// The app's close, shared by the keys and the focus watch.
type Closer<S> = Rc<dyn Fn(&mut S, &mut Tx<'_>)>;

enum Lead {
    None,
    Icon(&'static Icon, bool),
    Dot(tok::Rgba),
}

/// A row of a [`ContextMenu`]. Keyed "{menu}-{key}", with "-label", "-hint" and "-check".
pub struct MenuItem {
    key: String,
    label: String,
    lead: Lead,
    checked: Option<bool>,
    hint: Option<String>,
    danger: bool,
    leaves: bool,
    // No `type` alias: `public_api_is_neutral` rejects any alias that names Rune.
    pick: Option<Box<dyn FnOnce(r::El, Back) -> r::El>>,
}
impl MenuItem {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> MenuItem {
        MenuItem {
            key: key.into(),
            label: label.into(),
            lead: Lead::None,
            checked: None,
            hint: None,
            danger: false,
            leaves: false,
            pick: None,
        }
    }
    /// A 16 icon at the left, in `text2`.
    pub fn icon(mut self, i: &'static Icon) -> Self {
        self.lead = Lead::Icon(i, false);
        self
    }
    /// The icon turned 45° (the "mais" read as ×, for "Cancelar tarefa").
    pub fn icon_turned(mut self, i: &'static Icon) -> Self {
        self.lead = Lead::Icon(i, true);
        self
    }
    /// An 8 dot at the left in `c` (Urgente's red, as the card's badge).
    pub fn dot(mut self, c: tok::Rgba) -> Self {
        self.lead = Lead::Dot(c);
        self
    }
    /// A menu checkbox: on, the label is heavier and the check shows at the right.
    pub fn checked(mut self, on: bool) -> Self {
        self.checked = Some(on);
        self
    }
    /// Shown and reached by the keys, with `hint` under the label, but it chooses nothing.
    pub fn disabled(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
    /// The label in `red_text`.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }
    /// The pick takes the card away ("Cancelar tarefa") or goes elsewhere: focus is dropped
    /// instead of going back to the card. Rune would otherwise hand it to the next card, which
    /// a second Return then acts on (the accepted `closeMenu(false)` leaves focus on nothing).
    pub fn leaves(mut self) -> Self {
        self.leaves = true;
        self
    }
    /// Pointer, Return or Space. The app closes the menu; focus goes back to the card the menu
    /// came `from`, unless the row [`leaves`](Self::leaves).
    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.pick = Some(Box::new(move |el: r::El, Back(back): Back| {
            act(move |s: &mut S, tx: &mut Tx<'_>| {
                f(s, tx);
                match &back {
                    Some(card) => {
                        let ring = tx.by_keys();
                        tx.focus_ring(card, ring)
                    }
                    None => tx.blur(),
                }
            })
            .apply(el)
        }));
        self
    }
}

/// The status row at the top of a [`ContextMenu`]: the caption and the current status's name
/// over a row of coloured dots (the accepted Segmented 2 with dots). Picking one moves the card
/// at once and keeps the menu open. Keyed "{menu}-status" (the Segmented), "-current".
pub struct MenuStatus {
    label: String,
    caption: String,
    current: usize,
    options: Vec<(String, tok::Rgba)>,
    // No `type` alias: `public_api_is_neutral` rejects any alias that names Rune.
    pick: Option<Box<dyn FnOnce(Segmented) -> Segmented>>,
}
impl MenuStatus {
    /// `label` names the group for a screen reader ("Status de ALF-15"); `caption` is shown.
    pub fn new(label: impl Into<String>, caption: impl Into<String>, current: usize) -> MenuStatus {
        MenuStatus {
            label: label.into(),
            caption: caption.into(),
            current,
            options: Vec::new(),
            pick: None,
        }
    }
    /// A status: its name (heard, and shown when current) and its colour.
    pub fn option(mut self, name: impl Into<String>, fill: tok::Rgba) -> Self {
        self.options.push((name.into(), fill));
        self
    }
    /// Pointer, Space, or Left and Right (which stop at the ends).
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, &mut Tx<'_>) + Clone + 'static,
    ) -> Self {
        self.pick = Some(Box::new(move |s: Segmented| s.on_pick(f)));
        self
    }
}

enum Entry {
    Status(MenuStatus),
    Item(MenuItem),
    Separator,
}

/// A menu of actions on a card, opened at a point: a right click (`Node::on_secondary_press`),
/// or the Menu key and Shift+F10 with focus on the card (Rune passes the card's bottom-left
/// corner). Glass: `glass` under a 30 blur; when the system asks for less transparency Rune drops
/// the blur and the glass is painted opaque, so text keeps 4.5:1 over whatever lies beneath. It
/// turns to stay inside the window near the right and bottom edges. The app keeps which card it
/// is for (one menu at a time) and closes it. Keys: `key` (the surface, `menu`), "{key}-title",
/// the status and the rows.
///
/// ```
/// use sync_labs_ui_rune::{ContextMenu, MenuItem, Accent, Theme};
/// let t = Theme::new(false, Accent::Blue);
/// let mut layer = Vec::new();
/// ContextMenu::new("menu", "Ações", [12.,12.]).item(MenuItem::new("open", "Abrir")).build(&t, &mut layer);
/// ```
pub struct ContextMenu {
    key: String,
    label: String,
    at: [f32; 2],
    from: Option<String>,
    title: Option<String>,
    entries: Vec<Entry>,
    reduced_transparency: bool,
    reduced: bool,
    by_keys: bool,
    // No `type` alias: `public_api_is_neutral` rejects any alias that names Rune.
    close: Option<Box<dyn FnOnce(r::El, Wiring) -> r::El>>,
}
impl ContextMenu {
    /// `label` names the menu ("Ações de ALF-15"); `at` is the window point it opens at.
    pub fn new(key: impl Into<String>, label: impl Into<String>, at: [f32; 2]) -> ContextMenu {
        ContextMenu {
            key: key.into(),
            label: label.into(),
            at,
            from: None,
            title: None,
            entries: Vec::new(),
            reduced_transparency: false,
            by_keys: false,
            reduced: false,
            close: None,
        }
    }
    /// The key of the card it acts on: focus goes back there on Escape, Tab and a pick.
    pub fn from(mut self, card: impl Into<String>) -> Self {
        self.from = Some(card.into());
        self
    }
    /// A small heading, one line ("ALF-15 · Revisar material…"), not read out (the menu's
    /// label says it).
    pub fn title(mut self, text: impl Into<String>) -> Self {
        self.title = Some(text.into());
        self
    }
    pub fn status(mut self, s: MenuStatus) -> Self {
        self.entries.push(Entry::Status(s));
        self
    }
    pub fn item(mut self, i: MenuItem) -> Self {
        self.entries.push(Entry::Item(i));
        self
    }
    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }
    /// Opened by the Menu key or Shift+F10: the first stop is lit even when the last click was a
    /// mouse one (a click clears Rune's keyboard mode before the menu mounts). The app reads
    /// [`Tx::by_keys`](crate::Tx::by_keys) in the handler that opens it and passes it here;
    /// without it the menu goes by the keyboard mode alone.
    pub fn opened_by_keys(mut self, on: bool) -> Self {
        self.by_keys = on;
        self
    }
    /// Pass `Ctx::reduced_motion` to remove the entrance movement.
    pub fn reduced_motion(mut self, on: bool) -> Self {
        self.reduced = on;
        self
    }
    /// Pass `Ctx::reduced_transparency`: the glass is opaque (Rune already drops the blur).
    pub fn reduced_transparency(mut self, on: bool) -> Self {
        self.reduced_transparency = on;
        self
    }
    /// Escape, Tab, a press outside or focus leaving the menu. May come more than once for one
    /// closing: the app closes, idempotently. With it the menu takes the keyboard: it focuses its
    /// first stop when opened from the keyboard (the surface when opened by the pointer), and
    /// Up, Down, Home, End, Left and Right move as the accepted `mkeys`.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        let f: Closer<S> = Rc::new(f);
        self.close = Some(Box::new(move |el: r::El, w: Wiring| wire(el, w, f)));
        self
    }
    /// The menu goes into `layer` (pass it to `root`).
    pub fn build(self, t: &Theme, layer: &mut Vec<Node>) {
        let q = t.tone();
        let s = tok::SPACE;
        let key = self.key;
        let say = |words: String, token: tok::Text, paint: tok::Rgba| {
            r::text(words).font(text_style(token)).color(colour(paint))
        };
        let mut stops = Vec::new();
        let mut children = Vec::new();
        if let Some(title) = self.title {
            children.push(
                // Accepted `.r6-mt`: caption_strong sizes, proportional digits ("ALF-15" keeps its hyphen).
                say(
                    title,
                    tok::Text {
                        tnum: false,
                        ..tok::TYPE.caption_strong
                    },
                    q.text2,
                )
                .key(format!("{key}-title"))
                .w_full()
                .pt(s.xs)
                .px(s.s)
                .pb(s.s)
                .truncate()
                .a11y_hidden(),
            );
        }
        for entry in self.entries {
            match entry {
                Entry::Separator => children.push(
                    r::el()
                        .h(1.)
                        .w_full()
                        .my(s.xs)
                        .px(s.s)
                        .child(r::el().w_full().h(1.).fill(colour(q.sep)))
                        .a11y_hidden(),
                ),
                Entry::Status(st) => {
                    let n = st.options.len();
                    if n == 0 {
                        continue;
                    }
                    let cur = st.current.min(n.saturating_sub(1));
                    let seg_key = format!("{key}-status");
                    stops.push(Stop::Status(seg_key.clone(), cur, n));
                    let (fill, name) = st
                        .options
                        .get(cur)
                        .map(|(name, c)| (*c, name.clone()))
                        .unwrap_or((q.accent, String::new()));
                    let ink = if fill == q.accent {
                        q.on_accent
                    } else {
                        q.on_status
                    };
                    let names: Vec<&str> = st.options.iter().map(|(n, _)| n.as_str()).collect();
                    let mut seg = Segmented::new(seg_key.clone(), &names, cur)
                        .label(st.label)
                        .tint(fill, ink)
                        .dots(st.options.iter().map(|(_, c)| *c).collect());
                    if let Some(pick) = st.pick {
                        seg = pick(seg);
                    }
                    let caption = tok::Text {
                        tnum: false,
                        ..tok::TYPE.caption
                    };
                    children.push(
                        r::col()
                            .key(format!("{key}-status-box"))
                            .w_full()
                            .gap(s.xs)
                            .px(s.s)
                            .pb(s.xs)
                            .child(
                                r::row()
                                    .w_full()
                                    .justify_between()
                                    .gap(s.s)
                                    .child(say(st.caption, caption, q.text2).a11y_hidden())
                                    .child(
                                        say(
                                            name,
                                            tok::Text {
                                                weight: 600,
                                                ..caption
                                            },
                                            q.text,
                                        )
                                        .key(format!("{seg_key}-current"))
                                        .a11y_hidden(),
                                    ),
                            )
                            .child(seg.build(t).el),
                    );
                }
                Entry::Item(it) => {
                    let row_key = format!("{key}-{}", it.key);
                    stops.push(Stop::Row(row_key.clone()));
                    let on = it.checked == Some(true);
                    let off = it.hint.is_some();
                    let ink = if it.danger {
                        q.red_text
                    } else if off {
                        q.text2
                    } else {
                        q.text
                    };
                    let token = if on {
                        tok::Text {
                            weight: 600,
                            ..tok::TYPE.ui
                        }
                    } else {
                        tok::TYPE.ui
                    };
                    let lead = match it.lead {
                        Lead::None => r::el(),
                        Lead::Icon(i, turned) => {
                            let icon = r::icon(i.rune_icon(), tok::ICON.md).color(colour(q.text2));
                            if turned {
                                icon.rotate(std::f32::consts::FRAC_PI_4)
                            } else {
                                icon
                            }
                        }
                        Lead::Dot(c) => r::el().size(s.s, s.s).radius(s.s / 2.).fill(colour(c)),
                    };
                    let mut text = r::col()
                        .grow(1.)
                        .shrink()
                        .child(say(it.label.clone(), token, ink).key(format!("{row_key}-label")));
                    if let Some(hint) = &it.hint {
                        text = text.child(
                            say(hint.clone(), tok::TYPE.callout, q.text2)
                                .key(format!("{row_key}-hint"))
                                .wrap(),
                        );
                    }
                    let mut row = r::row()
                        .key(row_key.clone())
                        .role(if it.checked.is_some() {
                            "menuitemcheckbox"
                        } else {
                            "menuitem"
                        })
                        .label(match &it.hint {
                            Some(h) => format!("{}, {h}", it.label),
                            None => it.label.clone(),
                        })
                        .aria_disabled(off)
                        .focusable(true)
                        .hover_fill(colour(q.fill))
                        .focus_fill(colour(q.fill))
                        // Accepted `.r6-mi:focus-visible { outline: 2px accent_text; offset -2px }`.
                        .focus_ring(2., -2., colour(q.accent_text))
                        .w_full()
                        .padding(s.s)
                        .gap(s.s)
                        .center_y()
                        .radius(tok::RADIUS.row)
                        .child(r::row().size(s.l, s.l).center().child(lead).a11y_hidden())
                        .child(text.a11y_hidden());
                    if let Some(c) = it.checked {
                        row = row.checked(c);
                    }
                    if on {
                        row = row.child(
                            r::icon(icons::VISTO.rune_icon(), tok::ICON.md)
                                .key(format!("{row_key}-check"))
                                .color(colour(q.accent_text))
                                .a11y_hidden(),
                        );
                    }
                    if let (Some(pick), false) = (it.pick, off) {
                        row = pick(row, Back(self.from.clone().filter(|_| !it.leaves)));
                    }
                    children.push(row);
                }
            }
        }
        let glass = if self.reduced_transparency {
            let tok::Rgba(r, g, b, _) = q.glass;
            tok::Rgba(r, g, b, 255)
        } else {
            q.glass
        };
        let mut surface = r::col()
            .key(key.clone())
            .role("menu")
            .label(self.label)
            // Focus held by the surface (a pointer open, the accepted `menu.focus()`): a press on
            // its padding keeps the menu.
            .focusable(true)
            .tab_index(-1)
            .preserve_focus_on_press(true)
            .no_focus_ring()
            .w(tok::SIZE.menu)
            .padding(s.xs)
            .backdrop_blur(BLUR)
            .fill(colour(glass))
            .radius(tok::RADIUS.menu)
            .children(children);
        surface = tok::SHADOW
            .menu
            .iter()
            .fold(surface, |el, l| el.box_shadow(shadow(q, l)));
        if let Some(close) = self.close {
            surface = close(
                surface,
                Wiring {
                    surface: key.clone(),
                    stops,
                    from: self.from.clone(),
                    by_keys: self.by_keys,
                },
            );
        }
        let point = format!("{key}-point");
        layer.push(Node::from_el(
            r::el()
                .key(point.clone())
                .absolute(self.at[0], self.at[1])
                .size(0., 0.)
                // A new point lands at once: the menu moves, it does not glide.
                .instant_changes()
                .a11y_hidden(),
        ));
        let pop = spring(tok::SPRING.pop);
        let mut enter = r::Transition::scale(POP_SCALE);
        enter.insertion.opacity = 0.;
        let surface = rk::popover::anchored(
            crate::theme::kit(t),
            surface,
            &point,
            rk::Placement::BottomStart,
            0.,
        )
        .transition(if self.reduced {
            r::Transition::none()
        } else {
            enter.springs(r::SpringPair::new(pop, pop))
        });
        layer.push(Node::from_el(surface));
    }
}

/// A keyboard stop: the status (its key, the checked option and the count) or a row.
#[derive(Clone)]
enum Stop {
    Status(String, usize, usize),
    Row(String),
}
impl Stop {
    fn focus_key(&self) -> String {
        match self {
            Stop::Status(k, cur, _) => format!("{k}-option-{cur}"),
            Stop::Row(k) => k.clone(),
        }
    }
    fn holds(&self, focused: &str) -> bool {
        match self {
            Stop::Status(k, ..) => focused
                .strip_prefix(k.as_str())
                .is_some_and(|rest| rest.starts_with("-option-")),
            Stop::Row(k) => focused == k,
        }
    }
}

/// What the keyboard of a built menu needs.
pub(crate) struct Wiring {
    surface: String,
    stops: Vec<Stop>,
    from: Option<String>,
    by_keys: bool,
}

/// What a key does in the menu, the accepted `mkeys`: Up and Down wrap over the status and the
/// rows (core `list_nav`), Home and End go to the ends, Left and Right stop at the status's ends
/// (inside, Rune's radio group moves and picks), Escape and Tab close (Tab back to the card).
enum Move {
    Focus(String),
    Close { to_card: bool },
    Swallow,
}
fn step(w: &Wiring, key: &r::Key, focused: Option<&str>) -> Option<Move> {
    let at = focused.and_then(|f| w.stops.iter().position(|s| s.holds(f)));
    if let Some(Stop::Status(_, cur, n)) = at.map(|i| &w.stops[i])
        && ((*key == r::Key::Left && *cur == 0) || (*key == r::Key::Right && cur + 1 >= *n))
    {
        return Some(Move::Swallow);
    }
    let mut nav = ListNav::new(vec![true; w.stops.len()], at.unwrap_or(0));
    match key {
        r::Key::Escape => return Some(Move::Close { to_card: true }),
        r::Key::Tab => return Some(Move::Close { to_card: true }),
        r::Key::Down if at.is_none() => nav.first(),
        r::Key::Up if at.is_none() => nav.last(),
        r::Key::Down => nav.down(),
        r::Key::Up => nav.up(),
        r::Key::Home => nav.first(),
        r::Key::End => nav.last(),
        _ => return None,
    }
    w.stops.get(nav.at).map(|s| Move::Focus(s.focus_key()))
}

fn wire<S: 'static>(el: r::El, w: Wiring, close: Closer<S>) -> r::El {
    let w = Rc::new(w);
    let (keys, mount, c2) = (w.clone(), w, close.clone());
    el.on_mount(move |_: &mut S, tx| {
        // A keyboard open lights the first stop; a pointer open holds focus on the surface (the
        // accepted `menu.focus()`), so Escape and the arrows still work and no row is lit.
        match mount.stops.first() {
            Some(first) if mount.by_keys || tx.focus_visible() => tx.focus(first.focus_key(), true),
            _ => tx.focus(mount.surface.clone(), false),
        }
    })
    .on_key(move |s: &mut S, ev: &r::KeyEvent, tx| {
        let focused = tx.focused().map(str::to_owned);
        match step(&keys, &ev.key, focused.as_deref()) {
            None => false,
            Some(Move::Swallow) => true,
            Some(Move::Focus(k)) => {
                tx.focus(k, true);
                true
            }
            Some(Move::Close { to_card }) => {
                close(s, &mut Tx::new(tx));
                if let (true, Some(card)) = (to_card, &keys.from) {
                    tx.focus(card.clone(), true);
                }
                true
            }
        }
    })
    .on_focus_within_change(move |s: &mut S, within, tx| {
        if !within {
            c2(s, &mut Tx::new(tx))
        }
    })
}
