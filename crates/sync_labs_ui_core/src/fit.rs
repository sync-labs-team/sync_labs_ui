//! Column count and cell widths for a grid that fits its container width.

/// Return the column count and the width of each cell for `items` cells at least `min` wide,
/// `gap` apart, across `width`: `min(items, ⌊(width + gap) / (min + gap)⌋)`, at least one column.
/// No items still gives one column of the full width. Non-finite sizes never panic, and the cell
/// width is never negative.
pub fn auto_fit(width: f32, min: f32, gap: f32, items: usize) -> (usize, f32) {
    let (width, min, gap) = (nonnegative(width), nonnegative(min), nonnegative(gap));
    // The float-to-int cast saturates: NaN gives 0 and infinity gives `usize::MAX`, so no panic.
    let fit = ((width + gap) / (min + gap)).floor() as usize;
    let cols = fit.min(items).max(1);
    (cols, row_cell(width, gap, cols))
}

/// Layout size passed to the renderer: invalid and negative measures become zero.
pub fn nonnegative(value: f32) -> f32 {
    if value.is_finite() { value.max(0.) } else { 0. }
}

/// The minimum for an explicitly sized container cannot exceed that container.
pub fn bounded_min(width: f32, min: f32) -> f32 {
    nonnegative(width).min(nonnegative(min))
}

/// Width of each of `cells` cells spread across `width` with `gap` between them, never negative.
fn row_cell(width: f32, gap: f32, cells: usize) -> f32 {
    ((nonnegative(width) - (cells - 1) as f32 * nonnegative(gap)) / cells as f32).max(0.0)
}

/// Return how many cells sit in the last row and the width of each one there.
/// The last row stretches its cells to reach the full `width` (R4, "Última linha preenchida");
/// full rows keep the [`auto_fit`] width. No items, no last row.
pub fn last_row(width: f32, min: f32, gap: f32, items: usize) -> (usize, f32) {
    if items == 0 {
        return (0, 0.0);
    }
    let (cols, _) = auto_fit(width, min, gap, items);
    let cells = (items - 1) % cols + 1;
    (cells, row_cell(width, gap, cells))
}

#[cfg(test)]
mod tests {
    use super::{auto_fit, last_row};

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.001
    }

    #[test]
    fn auto_fit_fills_without_empty_columns() {
        for (width, min, gap, items, cols) in [
            (980.0, 170.0, 14.0, 3, 3),
            (1624.0, 240.0, 12.0, 2, 2),
            (300.0, 240.0, 12.0, 5, 1),
            (1624.0, 240.0, 12.0, 9, 6),
        ] {
            let (actual, cell) = auto_fit(width, min, gap, items);
            assert_eq!(actual, cols, "{width}/{min}/{gap}/{items}");
            assert!(near(cols as f32 * cell + (cols - 1) as f32 * gap, width));
        }
    }

    #[test]
    fn last_row_stretches_to_the_right_edge() {
        for (width, min, gap, items, cells) in [
            (1624.0, 240.0, 12.0, 9, 3),
            (980.0, 240.0, 12.0, 6, 3),
            (980.0, 240.0, 12.0, 5, 2),
            (980.0, 170.0, 14.0, 3, 3),
            (300.0, 240.0, 12.0, 5, 1),
        ] {
            let (actual, cell) = last_row(width, min, gap, items);
            assert_eq!(actual, cells, "{width}/{min}/{gap}/{items}");
            assert!(near(cells as f32 * cell + (cells - 1) as f32 * gap, width));
        }
        // A full last row keeps the regular cell width.
        assert!(near(
            last_row(980.0, 170.0, 14.0, 3).1,
            auto_fit(980.0, 170.0, 14.0, 3).1
        ));
        assert_eq!(last_row(980.0, 170.0, 14.0, 0), (0, 0.0));
    }

    #[test]
    fn auto_fit_survives_degenerate_sizes() {
        assert_eq!(auto_fit(500.0, 0.0, 0.0, 4), (4, 125.0));
        assert_eq!(auto_fit(-10.0, 170.0, 14.0, 3), (1, 0.0));
        assert_eq!(auto_fit(f32::NAN, 170.0, 14.0, 3), (1, 0.0));
        assert_eq!(auto_fit(980.0, 170.0, 14.0, 0), (1, 980.0));
    }

    #[test]
    fn v2_fit_bounds_explicit_min_and_rejects_nonfinite_geometry() {
        assert_eq!(super::bounded_min(120., 240.), 120.);
        assert_eq!(super::bounded_min(360., 240.), 240.);
        assert_eq!(super::bounded_min(f32::INFINITY, 240.), 0.);
        assert_eq!(auto_fit(f32::INFINITY, 240., 12., 3), (1, 0.));
        assert_eq!(auto_fit(300., 240., -20., 5), (1, 300.));
        assert_eq!(last_row(120., 240., 12., 3), (1, 120.));
    }
}
