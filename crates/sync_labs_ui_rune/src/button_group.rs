//! C03 ButtonGroup: related actions attached under one name, across or stacked.
use crate::button::{Act, act, ring};
use crate::icons::{IconRole, IconState, role_for};
use crate::theme::{colour, spring, text_style};
use crate::{Ic, IconSize, Node, Theme, Tx};
use rune as r;
use std::{collections::BTreeSet, rc::Rc};
use sync_labs_ui_tokens as tok;

/// One action of a [`ButtonGroup`]. The host owns its stable id and every state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupButton {
    id: String,
    label: String,
    icon: Option<Ic>,
    icon_only: bool,
    disabled: bool,
    pending: Option<String>,
    menu: Option<bool>,
    controls: Option<String>,
}
impl GroupButton {
    /// `label` is the visible text and the accessible name.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            icon_only: false,
            disabled: false,
            pending: None,
            menu: None,
            controls: None,
        }
    }
    /// A leading icon beside the label (decorative: the label names the action).
    pub fn icon(mut self, ic: Ic) -> Self {
        self.icon = Some(ic);
        self
    }
    /// Only the icon is shown, on a 32 pt square; the label stays the accessible name.
    pub fn icon_only(mut self, ic: Ic) -> Self {
        self.icon = Some(ic);
        self.icon_only = true;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// The action is running: a spinner replaces the icon, presses are ignored and `status`
    /// ("Salvando…") becomes the description read after the name.
    pub fn pending(mut self, status: impl Into<String>) -> Self {
        let status = status.into();
        self.pending = (!status.trim().is_empty()).then_some(status);
        self
    }
    /// The action opens a menu: a turning chevron, `hasPopup=menu` and the host's open state.
    /// Without an icon only the chevron shows, on a 32 pt square (the end of a split button);
    /// the label stays the accessible name. The host renders the menu itself.
    pub fn menu(mut self, expanded: bool) -> Self {
        self.menu = Some(expanded);
        self
    }
    /// The key of the element the menu action opens, exposed while expanded (`aria-controls`).
    pub fn controls(mut self, key: impl Into<String>) -> Self {
        self.controls = Some(key.into());
        self
    }
}

type GroupAction = Rc<dyn Fn(String) -> Act>;

/// One rounded ring for every item, middle ones included: the group's radius plus the offset.
const RING_RADIUS: f32 = tok::RADIUS.control + 2.;

/// A static 16 pt busy arc (track in `fill2`, a third in `accent_text`). It does not spin, so it
/// needs no host tick and holds under reduced motion; the description carries the state.
fn busy_arc(t: &Theme) -> r::El {
    use std::f32::consts::{FRAC_PI_2, TAU};
    let q = t.tone();
    let s = tok::ICON.md;
    let radius = s / 2. - 1.5;
    let points = |start: f32, sweep: f32, n: u16| {
        (0..=n)
            .map(|i| {
                let a = start + sweep * f32::from(i) / f32::from(n);
                [s / 2. + radius * a.cos(), s / 2. + radius * a.sin()]
            })
            .collect::<Vec<_>>()
    };
    let track = points(0., TAU, 32);
    r::canvas(
        r::Shape::new()
            .stroke_with(
                track[..32].to_vec(),
                true,
                2.,
                r::LineCap::Butt,
                colour(q.fill2),
            )
            .stroke_with(
                points(-FRAC_PI_2, TAU / 3., 12),
                false,
                2.,
                r::LineCap::Round,
                colour(q.accent_text),
            ),
    )
    .size(s, s)
    .a11y_hidden()
}

/// Named group of attached actions, as a toolbar segment or a split button. Unlike
/// [`ToggleGroup`](crate::ToggleGroup) it keeps no selection: each item is a plain button.
/// Every enabled item is its own Tab stop and takes pointer, Space and Return. The group never
/// clips, so each focus ring follows its own item's corners and is never cut by the group's.
/// Empty or repeated IDs are ignored (first occurrence wins).
/// Keys: group = key; items "{key}-{id}" with "-icon", "-label", "-spinner" and "-chevron".
///
/// ```
/// use sync_labs_ui_rune::{Accent, ButtonGroup, GroupButton, Ic, Theme};
/// let _ = ButtonGroup::new("view", "Layout", &[
///     GroupButton::new("grid", "Grade").icon(Ic::LayoutGrid),
///     GroupButton::new("split", "Dividir").icon_only(Ic::SplitColumns),
///     GroupButton::new("more", "Mais opções").menu(false),
/// ])
/// .on_press(|pressed: &mut Vec<String>, id, _| pressed.push(id.to_owned()))
/// .build(&Theme::new(false, Accent::Blue));
/// ```
pub struct ButtonGroup {
    key: String,
    label: String,
    items: Vec<GroupButton>,
    vertical: bool,
    disabled: bool,
    action: Option<GroupAction>,
}
impl ButtonGroup {
    /// `label` names the group (`role=group`); a group never goes unnamed.
    pub fn new(key: impl Into<String>, label: impl Into<String>, items: &[GroupButton]) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            items: items.to_vec(),
            vertical: false,
            disabled: false,
            action: None,
        }
    }
    /// Stack the items, as a tool rail (`orientation=vertical`); items share the widest width.
    pub fn vertical(mut self, on: bool) -> Self {
        self.vertical = on;
        self
    }
    /// Disable every item and the group itself.
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// Pointer, Space or Return on an enabled item, with its id.
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx<'_>) + 'static) -> Self {
        let f = Rc::new(f);
        self.action = Some(Rc::new(move |id| {
            let f = f.clone();
            act(move |state: &mut S, tx| f(state, &id, tx))
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let name = if self.label.trim().is_empty() {
            "Grupo de botões".to_owned()
        } else {
            self.label
        };
        let mut seen = BTreeSet::new();
        let items: Vec<GroupButton> = self
            .items
            .into_iter()
            .filter(|i| !i.id.is_empty() && seen.insert(i.id.clone()))
            .collect();
        let mut group = if self.vertical {
            r::col().items_stretch()
        } else {
            r::row().items_stretch()
        }
        .key(self.key.clone())
        .role("group")
        .label(name)
        .orientation(if self.vertical {
            r::Orientation::Vertical
        } else {
            r::Orientation::Horizontal
        })
        .w_fit()
        .fill(colour(q.card))
        .border(1., colour(q.sep))
        .border_layout()
        .radius(tok::RADIUS.control);
        if self.disabled {
            group = group.disabled(true);
        }
        // Inside the 1 pt border, concentric with the group's corner.
        let inner = tok::RADIUS.control - 1.;
        let last = items.len().saturating_sub(1);
        for (i, item) in items.into_iter().enumerate() {
            let (first, end) = (i == 0, i == last);
            let corners = match (self.vertical, first, end) {
                (_, true, true) => [inner; 4],
                (false, true, _) => [inner, 0., 0., inner],
                (false, _, true) => [0., inner, inner, 0.],
                (true, true, _) => [inner, inner, 0., 0.],
                (true, _, true) => [0., 0., inner, inner],
                _ => [0.; 4],
            };
            let key = format!("{}-{}", self.key, item.id);
            let pending = item.pending.is_some();
            let bare = item.icon_only || (item.menu.is_some() && item.icon.is_none());
            let off = self.disabled || item.disabled || self.action.is_none();
            // Disabled dims the whole item as `Button` does, so the inks stay at rest.
            let ink = colour(q.text);
            let mut el = r::row()
                .key(key.clone())
                .role("button")
                .label(item.label.clone())
                .min_h(tok::SIZE.round_button)
                .min_w(tok::SIZE.round_button)
                .gap(tok::SPACE.xs)
                .center()
                .corners(corners)
                .hover(colour(q.fill));
            if !bare {
                el = el.px(tok::SPACE.m);
            }
            if !first {
                // A hairline between neighbours: start side across, top side stacked.
                let sides = if self.vertical {
                    [1., 0., 0., 0.]
                } else {
                    [0., 0., 0., 1.]
                };
                el = el.border_sides(sides, colour(q.sep)).border_layout();
            }
            if pending {
                el = el.child(busy_arc(t).key(format!("{key}-spinner")));
            } else if let Some(ic) = item.icon {
                el = el.child(
                    Node::icon(ic, IconSize::Md)
                        .color(role_for(IconState::Rest, IconRole::Text2).color(q))
                        .decorative()
                        .el
                        .key(format!("{key}-icon")),
                );
            }
            if !bare {
                el = el.child(
                    r::text(item.label.clone())
                        .key(format!("{key}-label"))
                        .font(text_style(tok::TYPE.callout_strong))
                        .color(ink)
                        .a11y_hidden(),
                );
            }
            if let Some(open) = item.menu {
                el = el.has_popup(r::HasPopup::Menu).expanded(open).child(
                    r::canvas(r::Shape::new().stroke([[4., 6.], [8., 10.], [12., 6.]], 1.5, ink))
                        .key(format!("{key}-chevron"))
                        .size(16., 16.)
                        .rotate(if open { std::f32::consts::PI } else { 0. })
                        .rotate_motion(spring(tok::SPRING.toggle))
                        .a11y_hidden(),
                );
                if open && let Some(c) = &item.controls {
                    el = el.controls(c.clone());
                }
            }
            if let Some(status) = item.pending {
                el = el.busy(true).description(status);
            }
            if off {
                el = el
                    .disabled(true)
                    .layer_opacity(crate::icons::DISABLED_OPACITY);
            } else if pending {
                // Still a Tab stop, so focus does not jump while the action runs.
                el = ring(el, t, 2.).focus_ring_radius(RING_RADIUS);
            } else if let Some(action) = &self.action {
                el = action(item.id).apply(ring(el, t, 2.).focus_ring_radius(RING_RADIUS));
            }
            group = group.child(el);
        }
        Node::from_el(group)
    }
}
