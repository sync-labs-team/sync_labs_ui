//! Dragging a card between slots (a board's columns): where it is over and where it lands.

/// The slot whose rectangle `[x, y, w, h]` holds point `p` (edges included), if any.
pub fn slot_at(p: [f32; 2], slots: &[[f32; 4]]) -> Option<usize> {
    let [x, y] = p;
    slots
        .iter()
        .position(|&[sx, sy, w, h]| x >= sx && x <= sx + w && y >= sy && y <= sy + h)
}

/// Where the dragged card lands among the other cards of a slot: how many of their vertical
/// centres `centres` lie above `y`.
pub fn index_at(y: f32, centres: &[f32]) -> usize {
    centres.iter().filter(|&&c| c < y).count()
}

/// The slot a drop sends the card to: the one under the pointer, unless it is the one the card
/// came from. Outside every slot, or back on its own, nothing is sent.
pub fn drop_to(from: usize, over: Option<usize>) -> Option<usize> {
    over.filter(|&o| o != from)
}

#[cfg(test)]
mod tests {
    use super::{drop_to, index_at, slot_at};

    #[test]
    fn drag_slot_index_and_same_slot_is_nothing() {
        let cols = [[0., 50., 100., 300.], [110., 50., 100., 120.]];
        assert_eq!(slot_at([50., 60.], &cols), Some(0));
        assert_eq!(slot_at([210., 170.], &cols), Some(1), "edges count");
        assert_eq!(slot_at([105., 60.], &cols), None, "between columns");
        assert_eq!(slot_at([150., 200.], &cols), None, "below a short column");
        assert_eq!(slot_at([50., 10.], &cols), None, "above the board");
        assert_eq!(index_at(10., &[40., 120.]), 0);
        assert_eq!(index_at(80., &[40., 120.]), 1);
        assert_eq!(index_at(500., &[40., 120.]), 2);
        assert_eq!(index_at(80., &[]), 0);
        assert_eq!(drop_to(2, Some(3)), Some(3));
        assert_eq!(drop_to(2, Some(2)), None, "own column sends nothing");
        assert_eq!(drop_to(2, None), None, "outside sends nothing");
    }
}
