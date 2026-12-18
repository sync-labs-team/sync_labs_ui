use crate::{Node, Role, col, layers};
use std::collections::BTreeSet;
use sync_labs_ui_core::fit::{auto_fit, nonnegative};
use sync_labs_ui_tokens as tok;

/// An application-owned tile with a stable ID, accessible label, and declared height.
pub struct MasonryItem {
    id: String,
    label: String,
    height: f32,
    content: Node,
}

impl MasonryItem {
    /// Create a tile in logical points. Blank labels fall back to the ID.
    /// The host supplies content that fits the tile's declared dimensions.
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        height: f32,
        content: Node,
    ) -> Self {
        let id = id.into();
        let label = label.into();
        let label = if label.trim().is_empty() {
            id.clone()
        } else {
            label
        };
        Self {
            id,
            label,
            height: nonnegative(height),
            content,
        }
    }
}

/// Variable-height grid packed into the shortest column, with ties going to the leading column.
/// The app supplies its available width and tile heights; rebuild with a changed width to reflow.
/// Semantic and keyboard traversal order follows the host's item order, independent of placement.
/// Blank and repeated IDs are skipped (first occurrence wins).
///
/// ```
/// use sync_labs_ui_rune::{Masonry, MasonryItem, text};
/// let _ = Masonry::new("cards", "Cards", 420., 180.)
///     .items([MasonryItem::new("a", "First", 120., text("First")),
///         MasonryItem::new("b", "Second", 80., text("Second"))]).build();
/// ```
pub struct Masonry {
    key: String,
    label: String,
    width: f32,
    min_width: f32,
    items: Vec<MasonryItem>,
}

impl Masonry {
    /// Named grid with available and preferred minimum column widths in logical points.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        width: f32,
        min_width: f32,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            width: nonnegative(width),
            min_width,
            items: Vec::new(),
        }
    }

    /// Append tiles in reading order.
    pub fn items(mut self, items: impl IntoIterator<Item = MasonryItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Build the bounded geometry with the library's standard grid gap.
    pub fn build(self) -> Node {
        let mut seen = BTreeSet::new();
        let items: Vec<_> = self
            .items
            .into_iter()
            .filter(|item| !item.id.trim().is_empty() && seen.insert(item.id.clone()))
            .collect();
        let gap = tok::SPACE.m;
        let (count, width) = auto_fit(self.width, self.min_width, gap, items.len());
        let mut heights = vec![0_f32; count];
        let mut extent = 0_f32;
        let mut grid = layers()
            .key(self.key.clone())
            .role(Role::List)
            .label(self.label)
            .w(self.width);
        for item in items {
            let (column, &y) = heights
                .iter()
                .enumerate()
                .min_by(|a, b| a.1.total_cmp(b.1))
                .unwrap();
            let x = column as f32 * (width + gap);
            let bottom = (y + item.height).min(f32::MAX);
            heights[column] = (bottom + gap).min(f32::MAX);
            extent = extent.max(bottom);
            grid = grid.child(
                col()
                    .key(format!("{}-{}", self.key, item.id))
                    .role(Role::ListItem)
                    .label(item.label)
                    .w(width)
                    .h(item.height)
                    .at(x, y)
                    .child(item.content),
            );
        }
        grid.h(extent)
    }
}
