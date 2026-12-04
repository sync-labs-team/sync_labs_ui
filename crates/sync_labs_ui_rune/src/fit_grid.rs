//! Line 13 of the catalogue: FitGrid (R4 option 2 "Última linha preenchida"). Rune has no
//! auto-fit grid (`docs/rune.md`): a wrapping row picks the columns in the same layout pass,
//! without measuring the width a frame late.
use crate::Node;
use rune as r;
use sync_labs_ui_core::fit::{bounded_min, nonnegative};

pub struct FitGrid {
    key: String,
    min: f32,
    gap: f32,
    cells: Vec<Node>,
    available_width: Option<f32>,
}
impl FitGrid {
    /// Cells at least `min` wide, wrapped and sharing each row's width (CSS `flex-wrap` with
    /// `flex: 1 1 0; min-width: min`): columns as `behavior::fit::auto_fit`, the last row
    /// stretched to the right edge as `behavior::fit::last_row`, cells of a row share its
    /// height. Decided by the layout itself, so a sidebar glide that widens the grid moves the
    /// cells in the same commit (R4c). Narrower than `min`, a cell stays `min` wide, as CSS
    /// `minmax(min, 1fr)` does.
    pub fn new(key: impl Into<String>, min: f32, gap: f32) -> FitGrid {
        FitGrid {
            key: key.into(),
            min,
            gap,
            cells: Vec::new(),
            available_width: None,
        }
    }
    /// If the app knows the container width, bound the requested minimum to it. This keeps a
    /// single cell within narrow panels without a measurement-and-rebuild frame.
    /// ```
    /// use sync_labs_ui_rune::{FitGrid,text};
    /// let grid=FitGrid::new("grid",240.,12.).available_width(120.)
    ///     .cells([text("One"),text("Two")]).build();
    /// let _=grid;
    /// ```
    pub fn available_width(mut self, width: f32) -> Self {
        self.available_width = Some(nonnegative(width));
        self
    }
    pub fn cells(mut self, cells: impl IntoIterator<Item = Node>) -> Self {
        self.cells.extend(cells);
        self
    }
    pub fn build(self) -> Node {
        let min = self
            .available_width
            .map_or(nonnegative(self.min), |w| bounded_min(w, self.min));
        let row = r::row().key(self.key);
        let row = if let Some(width) = self.available_width {
            row.w(width)
        } else {
            row.w_full()
        };
        Node::from_el(
            row.gap(nonnegative(self.gap))
                .flex_wrap()
                .items_stretch()
                // Basis 0: rows break where the cells reach `min` and split their width evenly.
                .children(self.cells.into_iter().map(|n| n.el.grow(1.).min_w(min))),
        )
    }
}
