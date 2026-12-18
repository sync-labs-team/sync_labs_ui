use crate::button::{Act, act, ring};
use crate::theme::{colour, text_style};
use crate::{Node, Theme, Tx};
use rune as r;
use std::{collections::BTreeSet, rc::Rc};
use sync_labs_ui_tokens as tok;

/// The source side of a selection or transfer operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferSide {
    Left,
    Right,
}

/// One host-owned item in either transfer list.
#[derive(Clone, Debug)]
pub struct TransferItem {
    id: String,
    label: String,
    selected: bool,
    disabled: bool,
}
impl TransferItem {
    /// Stable nonempty ID and visible, accessible label.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            selected: false,
            disabled: false,
        }
    }
    /// Host-selected item.
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }
    /// Item cannot be selected or moved.
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
}

type SelectAction = Rc<dyn Fn(TransferSide, String, bool) -> Act>;
type MoveAction = Rc<dyn Fn(TransferSide, Vec<String>) -> Act>;

/// Two named lists of independently checked items with explicit transfer actions.
/// The host owns both lists and all selection, and decides whether to apply each move.
/// Empty IDs and repeated IDs within or across sides are ignored, first occurrence wins.
/// Each enabled checkbox and move button accepts Tab, Space and Return.
/// The source side and eligible, selected IDs are supplied in visible order.
///
/// ```
/// use sync_labs_ui_rune::{Accent, Theme, TransferItem, TransferList};
/// let _ = TransferList::new("roles", "Roles", "Available", "Assigned",
///     &[TransferItem::new("read", "Read").selected(true)], &[])
///     .on_move(|ids: &mut Vec<String>, _, selected, _| ids.extend_from_slice(selected))
///     .build(&Theme::new(false, Accent::Blue));
/// ```
pub struct TransferList {
    key: String,
    label: String,
    labels: [String; 2],
    items: [Vec<TransferItem>; 2],
    disabled: bool,
    select: Option<SelectAction>,
    transfer: Option<MoveAction>,
}
impl TransferList {
    /// Named group with two host-provided lists.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        left_label: impl Into<String>,
        right_label: impl Into<String>,
        left: &[TransferItem],
        right: &[TransferItem],
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            labels: [left_label.into(), right_label.into()],
            items: [left.to_vec(), right.to_vec()],
            disabled: false,
            select: None,
            transfer: None,
        }
    }
    /// Disable all interactions while preserving the visible state.
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// Request a selection change for one item on one side.
    pub fn on_select<S: 'static>(
        mut self,
        f: impl Fn(&mut S, TransferSide, &str, bool, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.select = Some(Rc::new(move |side, id, selected| {
            let f = f.clone();
            act(move |s, tx| f(s, side, &id, selected, tx))
        }));
        self
    }
    /// Request moving selected, enabled IDs from the given source to the other side.
    pub fn on_move<S: 'static>(
        mut self,
        f: impl Fn(&mut S, TransferSide, &[String], &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.transfer = Some(Rc::new(move |side, ids| {
            let f = f.clone();
            act(move |s, tx| f(s, side, &ids, tx))
        }));
        self
    }
    /// Build with the current theme.
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let mut root = r::row()
            .key(self.key.clone())
            .role("group")
            .label(self.label)
            .disabled(self.disabled)
            .gap(tok::SPACE.m)
            .w_full();
        let mut seen = BTreeSet::new();
        for (index, items) in self.items.into_iter().enumerate() {
            let (side, name) = if index == 0 {
                (TransferSide::Left, "left")
            } else {
                (TransferSide::Right, "right")
            };
            let heading = &self.labels[index];
            let mut group = r::col()
                .key(format!("{}-{name}", self.key))
                .role("group")
                .label(heading.clone())
                .gap(tok::SPACE.s)
                .padding(tok::SPACE.m)
                .min_w(180.)
                .grow(1.)
                .radius(tok::RADIUS.card)
                .border(1., colour(q.sep))
                .fill(colour(q.card))
                .child(
                    r::text(heading.clone())
                        .wrap()
                        .shrink()
                        .min_w(0.)
                        .font(text_style(tok::TYPE.headline))
                        .color(colour(q.text)),
                );
            let mut selected = Vec::new();
            let mut count = 0;
            for item in items {
                if item.id.is_empty() || !seen.insert(item.id.clone()) {
                    continue;
                }
                count += 1;
                if item.selected && !item.disabled {
                    selected.push(item.id.clone());
                }
                let disabled = self.disabled || item.disabled || self.select.is_none();
                let mut row = r::row()
                    .key(format!("{}-{name}-{}", self.key, item.id))
                    .role("checkbox")
                    .label(item.label.clone())
                    .checked(item.selected)
                    .min_h(tok::SIZE.round_button)
                    .center_y()
                    .w_full()
                    .px(tok::SPACE.s)
                    .gap(tok::SPACE.s)
                    .radius(tok::RADIUS.control)
                    .border(
                        1.,
                        colour(if item.selected { q.accent_text } else { q.sep }),
                    )
                    .fill(colour(if item.selected { q.fill2 } else { q.card }))
                    .child(
                        r::row()
                            .size(tok::SIZE.check_box, tok::SIZE.check_box)
                            .center()
                            .radius(tok::RADIUS.control)
                            .fill(colour(if item.selected { q.live } else { q.card }))
                            .border(1., colour(if item.selected { q.live } else { q.text2 }))
                            .child(
                                r::icon(crate::icons::VISTO.rune_icon(), tok::ICON.md)
                                    .color(colour(if item.selected { q.on_status } else { q.card }))
                                    .opacity(if item.selected { 1. } else { 0. }),
                            )
                            .a11y_hidden(),
                    )
                    .child(
                        r::text(item.label)
                            .wrap()
                            .shrink()
                            .min_w(0.)
                            .font(text_style(tok::TYPE.callout_strong))
                            .color(colour(if disabled { q.text2 } else { q.text }))
                            .a11y_hidden(),
                    );
                if disabled {
                    row = row.disabled(true);
                } else if let Some(action) = &self.select {
                    row = action(side, item.id, !item.selected).apply(ring(row, t, 2.));
                }
                group = group.child(row);
            }
            if count == 0 {
                group = group.child(r::text("Nenhum item").color(colour(q.text2)));
            }
            let label = format!("Mover para {}", self.labels[1 - index]);
            let mut button = r::row()
                .key(format!("{}-move-{name}", self.key))
                .role("button")
                .label(label.clone())
                .min_h(tok::SIZE.round_button)
                .px(tok::SPACE.s)
                .center()
                .radius(tok::RADIUS.control)
                .fill(colour(q.fill2))
                .border(1., colour(q.sep))
                .child(
                    r::text(label)
                        .wrap()
                        .shrink()
                        .min_w(0.)
                        .font(text_style(tok::TYPE.callout_strong))
                        .color(colour(q.text))
                        .a11y_hidden(),
                );
            if self.disabled || selected.is_empty() || self.transfer.is_none() {
                button = button
                    .disabled(true)
                    .layer_opacity(crate::icons::DISABLED_OPACITY);
            } else if let Some(action) = &self.transfer {
                button = action(side, selected).apply(ring(button, t, 2.));
            }
            root = root.child(group.child(button));
        }
        Node::from_el(root).wrap_children()
    }
}
