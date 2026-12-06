//! Bounded fixed-height host-owned list; Rune performs the virtual mount and scroll.
use crate::button::{act, ring};
use crate::theme::{colour, text_style};
use crate::{Node, Spinner, Theme, Tx};
use rune as r;
use std::{borrow::Cow, collections::HashSet, ops::Range, rc::Rc};
use sync_labs_ui_tokens as tok;

/// Stable identity and accessible name supplied by the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VirtualListItem {
    pub id: String,
    pub label: String,
}
impl VirtualListItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}
type Factory<S> = Rc<dyn Fn(&S, &VirtualListItem) -> Node>;
type Pick<S> = Rc<dyn Fn(&mut S, String, &mut Tx<'_>)>;
type Visible<S> = Rc<dyn Fn(&mut S, Range<usize>, &[String]) -> bool>;

fn row_key(prefix: &str, id: &str) -> String {
    format!("{prefix}-item-{}-{id}", id.len())
}
fn bounded(value: f32, minimum: f32, default: f32) -> f32 {
    if value.is_finite() {
        value.clamp(minimum, 1200.)
    } else {
        default
    }
}

/// A virtual list (fixed row height unless [`VirtualList::auto_height`]) with a lazy, typed Node factory. Only mounted rows and overscan
/// have UI nodes; the host's IDs are validated in O(n) per builder. The host owns selection/data.
/// Choose adequate row height for content, or opt into [`VirtualList::auto_height`] (Rune keeps
/// the reader's row in place on insert/prepend). No retained focus promise for independent child
/// controls after their row leaves the mounted range.
///
/// Without on_pick the list preserves each row's own controls. With on_pick the list is a
/// listbox: the row's body is render-only and inert, its label is the accessible option name.
/// The stable listbox owns keyboard focus; host selection is the logical cursor, and an active
/// descendant is exposed only when actually mounted. Manual scroll does not select. Invalid or
/// absent selection uses the first item as cursor without changing the host model.
/// Keys: Up/Down, Home/End, PageUp/PageDown (one viewport of whole rows, at least one, clamped
/// at the ends), Enter/Space activate; a key that leaves the cursor where it is (Home or PageUp
/// on the first row) changes nothing. The set is one bordered surface; fixed rows are flush bands
/// with a hairline between them, `auto_height` rows are spaced without rules. An empty list shows a centred "Sem itens" status ("Carregando" while
/// the host reports `loading`) and is not a tab stop. `loading` with rows marks the set busy and
/// shows a polite "Carregando" status beside it (outside the set); the rows stay usable.
///
/// ```
/// use sync_labs_ui_rune::{Accent, Theme, VirtualList, VirtualListItem, text};
/// let rows = [VirtualListItem::new("one", "Record one")];
/// let list = VirtualList::new("records", "Records", &rows, 220., 44.,
///     |_: &(), row| text(row.label.clone()))
///     .build(&Theme::new(false, Accent::Blue));
/// # let _ = list;
/// ```
pub struct VirtualList<S: 'static> {
    key: String,
    label: String,
    rows: Vec<VirtualListItem>,
    viewport_height: f32,
    row_height: f32,
    factory: Factory<S>,
    selected: Option<String>,
    pick: Option<Pick<S>>,
    loading: bool,
    auto_height: bool,
    follow_end: bool,
    visible: Option<Visible<S>>,
}

impl<S: 'static> VirtualList<S> {
    /// Height is clamped to 44–1200pt for viewport and 24–1200pt for rows;
    /// non-finite values use 320 and 44pt. Empty/duplicate IDs are discarded, first wins.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        items: &[VirtualListItem],
        viewport_height: f32,
        row_height: f32,
        factory: impl Fn(&S, &VirtualListItem) -> Node + 'static,
    ) -> Self {
        let mut seen = HashSet::new();
        let rows = items
            .iter()
            .filter(|item| !item.id.is_empty() && seen.insert(item.id.as_str()))
            .map(|item| {
                VirtualListItem::new(
                    &item.id,
                    if item.label.trim().is_empty() {
                        &item.id
                    } else {
                        &item.label
                    },
                )
            })
            .collect();
        Self {
            key: key.into(),
            label: label.into(),
            rows,
            viewport_height: bounded(viewport_height, 44., 320.),
            row_height: bounded(row_height, 24., 44.),
            factory: Rc::new(factory),
            selected: None,
            pick: None,
            loading: false,
            auto_height: false,
            follow_end: false,
            visible: None,
        }
    }
    /// Rows take their content's height; `row_height` becomes the estimate for rows not yet
    /// measured. Use for variable content such as messages. Rows keep their own motion (an
    /// expander inside a row still animates) unless the list also [`Self::follow_end`]s.
    pub fn auto_height(mut self) -> Self {
        self.auto_height = true;
        self
    }
    /// Open at the end and keep following new rows while the reader is there; scrolling away
    /// stops following (rows added then keep the reader's row in place) until the end is reached
    /// again, e.g. by [`Tx::scroll_to_bottom_instant`] from a host "jump to latest" action.
    /// With [`Self::auto_height`] (a chat) every change inside the list lands at once, so a new
    /// message never grows in from zero height under the followed end: layout, opacity,
    /// transforms and entrances of the rows and what they hold; hover colours keep their springs.
    /// A row's child that needs its own motion (an expander) opts back in with Rune's
    /// `El::animated_changes()` on that child.
    pub fn follow_end(mut self, on: bool) -> Self {
        self.follow_end = on;
        self
    }
    /// Report the logical range and the stable IDs of the rows actually visible, on first layout
    /// and whenever they change. Return `true` only when state the view reads changed. A last row
    /// partly visible does not mean the list is at its end.
    pub fn on_visible_rows(
        mut self,
        f: impl Fn(&mut S, Range<usize>, &[String]) -> bool + 'static,
    ) -> Self {
        self.visible = Some(Rc::new(f));
        self
    }
    /// Selection is only displayed in listbox mode and never changed by rendering.
    pub fn selected(mut self, id: Option<&str>) -> Self {
        self.selected = id.map(str::to_owned);
        self
    }
    /// Host-owned loading flag: exposed as busy; with no rows the status reads "Carregando".
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
    /// Opt in to one row action, receiving a stable ID. Use passive list mode for independent
    /// actionable children. The callback owns any selection changes in the application.
    pub fn on_pick(mut self, pick: impl Fn(&mut S, String, &mut Tx<'_>) + 'static) -> Self {
        self.pick = Some(Rc::new(pick));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let rows = Rc::new(self.rows);
        let keys = rows.clone();
        let select = self.selected;
        let cursor = select
            .as_ref()
            .and_then(|id| rows.iter().position(|item| &item.id == id))
            .or_else(|| (!rows.is_empty()).then_some(0));
        let q = t.tone();
        let prefix = self.key.clone();
        let key_prefix = prefix.clone();
        let mount_rows = rows.clone();
        let factory = self.factory;
        let row_height = self.row_height;
        let auto_height = self.auto_height;
        let page = ((self.viewport_height / row_height).floor() as usize).max(1);
        let has_rows = !rows.is_empty();
        // An empty listbox keeps its role; it only has nothing to focus or pick.
        let listbox = self.pick.is_some();
        let pick = self.pick.filter(|_| has_rows);
        let row_pick = pick.clone();
        let row_select = select.clone();
        let list = r::col()
            .w_full()
            .key(format!("{prefix}-items"))
            // Layout identity is not another accessible ordered-set container.
            .role("presentation")
            .growth(r::GrowthSpec::default())
            .virtual_rows::<S>(
                rows.len(),
                row_height,
                move |_, i| Cow::Owned(row_key(&key_prefix, &keys[i].id)),
                move |s, i| {
                    let item = &mount_rows[i];
                    let mut body = factory(s, item).el.w_full().min_w(0.).shrink();
                    let selectable = row_pick.is_some();
                    let selected = selectable && row_select.as_deref() == Some(item.id.as_str());
                    if selectable {
                        body = body.inert().a11y_hidden();
                    }
                    let mut row = r::row()
                        .key(row_key(&prefix, &item.id))
                        .role(if selectable { "option" } else { "listitem" })
                        .label(item.label.clone())
                        .position_in_set(i + 1, mount_rows.len())
                        .w_full()
                        .px(tok::SPACE.l)
                        .child(body);
                    if auto_height {
                        // Variable content (a message) is not a table row: air, no rule.
                        row = row.py(tok::SPACE.xs);
                    } else {
                        row = row.h(row_height).center_y();
                        if i + 1 < mount_rows.len() {
                            row = row.border_sides([0., 0., 1., 0.], colour(q.sep));
                        }
                    }
                    if let Some(pick) = &row_pick {
                        let pick = pick.clone();
                        let id = item.id.clone();
                        let owner = prefix.clone();
                        row = act(move |s: &mut S, tx| {
                            pick(s, id.clone(), tx);
                            tx.focus_ring(&owner, false);
                        })
                        .apply(if selected {
                            row.focus_selected(true).fill(colour(q.fill2))
                        } else {
                            row.hover_fill(colour(q.fill))
                        })
                        .focusable(false);
                    }
                    row
                },
            )
            .virtual_overscan(0.75, 0.5);
        // Variable rows land at full height in the commit that adds them: a growth-in would
        // leave a new message near zero height under a followed end for the first frames.
        // Only a followed (chat) list needs it; other variable lists keep their rows' motion.
        let list = if auto_height && self.follow_end {
            list.instant_changes()
        } else {
            list
        };
        let list = match self.visible {
            Some(visible) => {
                let ids = rows.clone();
                list.on_visible_rows(move |s: &mut S, range| {
                    let visible_ids: Vec<String> = ids
                        .get(range.clone())
                        .unwrap_or_default()
                        .iter()
                        .map(|item| item.id.clone())
                        .collect();
                    visible(s, range, &visible_ids)
                })
            }
            None => list,
        };
        // The ordered set itself is the scroll owner. A separate semantic
        // ScrollView between it and options would lose the logical set size.
        let mut root = r::col()
            .key(self.key.clone())
            .w_full()
            .h(self.viewport_height)
            .scroll(r::ScrollSpec {
                stick_bottom: self.follow_end,
            })
            .role(if listbox { "listbox" } else { "list" })
            .label(self.label)
            .busy(self.loading)
            .fill(colour(q.card))
            // Room for the edge drawn above the set (below): rows stay off it.
            .padding(1.)
            .radius(tok::RADIUS.field)
            .clip_rounded(tok::RADIUS.field);
        root = if has_rows {
            root.child(list)
        } else {
            // EmptyState's layout (glyph disc, headline, quiet line) without its card: the
            // set's own surface is the card.
            let (title, line) = if self.loading {
                ("Carregando", "Buscando os itens desta lista.")
            } else {
                ("Sem itens", "Nada para mostrar nesta lista.")
            };
            let glyph = if self.loading {
                Spinner::new(format!("{}-empty", self.key), title)
                    .size(24.)
                    .arc(t)
            } else {
                r::text("—").color(colour(q.text2))
            };
            root.child(
                r::col()
                    .w_full()
                    // The 1pt padding on each side of the fixed viewport.
                    .h(self.viewport_height - 2.)
                    .center()
                    .child(
                        r::col()
                            .key(format!("{}-empty", self.key))
                            .role("status")
                            .label(title)
                            .description(line)
                            .live_region(r::LiveRegion::Polite)
                            .items_center()
                            .gap(tok::SPACE.s)
                            .padding(tok::SPACE.l)
                            .child(
                                r::row()
                                    .key(format!("{}-empty-glyph", self.key))
                                    .size(52., 52.)
                                    .radius(tok::RADIUS.pill)
                                    .fill(colour(q.fill))
                                    .center()
                                    .child(glyph)
                                    .a11y_hidden(),
                            )
                            .child(
                                r::text(title)
                                    .font(text_style(tok::TYPE.headline))
                                    .color(colour(q.text))
                                    .a11y_hidden(),
                            )
                            .child(
                                r::text(line)
                                    .font(text_style(tok::TYPE.body))
                                    .color(colour(q.text2))
                                    .wrap()
                                    .a11y_hidden(),
                            ),
                    ),
            )
        };
        // Busy reaches the OS tree but not the JSON dump (docs/rune.md), and a busy flag is not
        // announced: with rows on screen a polite status says it, beside the set, not in it.
        let loading_status = (self.loading && has_rows).then(|| {
            r::row()
                .key(format!("{}-loading", self.key))
                .role("status")
                .label("Carregando")
                .live_region(r::LiveRegion::Polite)
                .pin(None, None, Some(tok::SPACE.m), Some(tok::SPACE.m))
                .items_center()
                .gap(tok::SPACE.xs)
                .px(tok::SPACE.m)
                .py(tok::SPACE.xs)
                .radius(tok::RADIUS.pill)
                .fill(colour(q.card))
                .border(1., colour(q.sep))
                .child(
                    Spinner::new(format!("{}-loading", self.key), "Carregando")
                        .size(16.)
                        .arc(t),
                )
                .child(
                    r::text("Carregando")
                        .font(text_style(tok::TYPE.caption))
                        .color(colour(q.text2))
                        .a11y_hidden(),
                )
        });
        let edge_key = format!("{}-edge", self.key);
        if let Some(pick) = pick {
            // Inside the set: its rounded clip (rows stay in the corners) would cut a ring outside.
            root = ring(root, t, -3.);
            if let Some(index) = cursor {
                root = root.active_descendant(row_key(&self.key, &rows[index].id));
            }
            let root_key = self.key;
            root = root.on_key(move |s: &mut S, ev, tx| {
                if ev.mods.ctrl || ev.mods.cmd || ev.mods.shift || ev.mods.alt {
                    return false;
                }
                let Some(index) = cursor else {
                    return false;
                };
                let activate = matches!(ev.key, r::Key::Enter)
                    || matches!(&ev.key, r::Key::Text(text) if text == " ");
                let destination = match ev.key {
                    r::Key::Up => index.checked_sub(1),
                    r::Key::Down => (index + 1 < rows.len()).then_some(index + 1),
                    r::Key::Home => Some(0),
                    r::Key::End => Some(rows.len() - 1),
                    r::Key::PageUp => Some(index.saturating_sub(page)),
                    r::Key::PageDown => Some((index + page).min(rows.len() - 1)),
                    _ if activate => Some(index),
                    _ => return false,
                };
                if let Some(to) = destination {
                    let item = &rows[to];
                    // Only a move or an activation reaches the host: Home/PageUp on the first row
                    // with an invalid selection must not select the fallback cursor.
                    if activate || to != index {
                        pick(s, item.id.clone(), &mut Tx::new(tx));
                    }
                    tx.scroll_into_view_in(root_key.clone(), row_key(&root_key, &item.id));
                }
                true
            });
        }
        // The scroll clip covers the border box, so a border of the set would be painted over by
        // rows scrolled under it. The edge is drawn above the set instead, inert to the pointer.
        let edge = r::col()
            .key(edge_key)
            .pin(Some(0.), Some(0.), Some(0.), Some(0.))
            .radius(tok::RADIUS.field)
            .border(1., colour(q.sep))
            .inert()
            .a11y_hidden();
        // The frame anchors the edge and the loading status over the set.
        let mut frame = r::col().w_full().child(root).child(edge);
        if let Some(status) = loading_status {
            frame = frame.child(status);
        }
        Node::from_el(frame)
    }
}
