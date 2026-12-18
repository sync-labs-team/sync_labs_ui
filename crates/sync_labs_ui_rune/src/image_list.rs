use crate::theme::{colour, text_style};
use crate::{FitGrid, Node, Role, Theme, col};
use std::collections::BTreeSet;
use sync_labs_ui_tokens as tok;

/// Host-owned read-only visual and its caption/accessibility label.
pub struct ImageItem {
    id: String,
    label: String,
    image: Node,
}

impl ImageItem {
    /// Provide a stable ID and descriptive caption. A blank caption falls back to the ID.
    /// The image Node must be presentation-only. It can be a `CpuPixelSurface` or a
    /// host-rendered image composed via the bridge. Its height is chosen by the host.
    pub fn new(id: impl Into<String>, label: impl Into<String>, image: Node) -> Self {
        let id = id.into();
        let label = label.into();
        let label = if label.trim().is_empty() {
            id.clone()
        } else {
            label
        };
        Self { id, label, image }
    }
}

/// Read-only responsive image gallery. The host supplies image Nodes and metadata;
/// there is no network, selection or loading state. Captions name the list items
/// and the image visuals are decorative, so they are not announced twice.
/// Blank and duplicate IDs are ignored; the first occurrence wins.
///
/// ```
/// use sync_labs_ui_rune::{Accent, CpuPixelSurface, ImageItem, ImageList, Theme};
/// let surface = CpuPixelSurface::new(16, 12).unwrap();
/// let _ = ImageList::new("photos", "Photos", 320., 140.)
///     .items([ImageItem::new("a", "Preview", surface.node("preview", "Preview"))])
///     .build(&Theme::new(false, Accent::Blue));
/// ```
pub struct ImageList {
    key: String,
    label: String,
    width: f32,
    min_width: f32,
    items: Vec<ImageItem>,
}

impl ImageList {
    /// Available width and preferred minimum tile width, in logical points.
    /// A cell shrinks to fit when the available width is below the preferred minimum.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        width: f32,
        min_width: f32,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            width,
            min_width,
            items: Vec::new(),
        }
    }

    /// Append host-provided items in reading order.
    pub fn items(mut self, items: impl IntoIterator<Item = ImageItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Build the gallery using theme spacing, typography and surface tokens.
    pub fn build(self, theme: &Theme) -> Node {
        let tone = theme.tone();
        let mut seen = BTreeSet::new();
        let cells = self.items.into_iter().filter_map(|item| {
            if item.id.trim().is_empty() || !seen.insert(item.id.clone()) {
                return None;
            }
            Some(
                col()
                    .key(format!("{}-{}", self.key, item.id))
                    .role(Role::ListItem)
                    .label(item.label.clone())
                    .gap(tok::SPACE.s)
                    .child(
                        col()
                            .w_full()
                            .min_w(0.)
                            .clip(tok::RADIUS.card)
                            .child(item.image.w_full().min_w(0.).decorative()),
                    )
                    .child(Node::from_el(
                        rune::text(item.label)
                            .font(text_style(tok::TYPE.body))
                            .color(colour(tone.text))
                            .wrap_anywhere()
                            .shrink()
                            .min_w(0.)
                            .a11y_hidden(),
                    )),
            )
        });
        FitGrid::new(&self.key, self.min_width, tok::SPACE.m)
            .available_width(self.width)
            .cells(cells)
            .build()
            .role(Role::List)
            .label(self.label)
    }
}
