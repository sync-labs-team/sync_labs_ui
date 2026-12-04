//! Arrow keys over a list of rows (a menu, a palette's results): which row comes next. A menu's
//! arrows wrap round the ends; a palette's stop there (`down_stop`, `up_stop`).

/// The highlighted row of a list whose rows may be turned off. Moving wraps round the ends, as
/// the accepted menus do; a row that is off still takes the highlight (its hint is read), but
/// choosing it gives nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListNav {
    /// One entry per row: `false` for a row that is shown but cannot be chosen.
    pub enabled: Vec<bool>,
    /// The highlighted row.
    pub at: usize,
}

impl ListNav {
    /// A list of `enabled.len()` rows with row `at` highlighted.
    pub fn new(enabled: Vec<bool>, at: usize) -> ListNav {
        ListNav { enabled, at }
    }
    /// Down arrow: the next row, the first after the last.
    pub fn down(&mut self) {
        let n = self.enabled.len();
        if n > 0 {
            self.at = (self.at + 1) % n;
        }
    }
    /// Up arrow: the previous row, the last before the first.
    pub fn up(&mut self) {
        let n = self.enabled.len();
        if n > 0 {
            self.at = (self.at.min(n - 1) + n - 1) % n;
        }
    }
    /// Down arrow that stops at the last row (the accepted palette's `setSel`).
    pub fn down_stop(&mut self) {
        self.at = (self.at + 1).min(self.enabled.len().saturating_sub(1));
    }
    /// Up arrow that stops at the first row.
    pub fn up_stop(&mut self) {
        self.at = self.at.saturating_sub(1);
    }
    /// Home: the first row.
    pub fn first(&mut self) {
        self.at = 0;
    }
    /// End: the last row.
    pub fn last(&mut self) {
        self.at = self.enabled.len().saturating_sub(1);
    }
    /// The pointer rests on row `i`.
    pub fn hover(&mut self, i: usize) {
        self.at = i;
    }
    /// Return: the highlighted row, unless it is off.
    pub fn enter(&self) -> Option<usize> {
        (*self.enabled.get(self.at)?).then_some(self.at)
    }
}

#[cfg(test)]
mod tests {
    use super::ListNav;

    #[test]
    fn list_nav_wraps_and_disabled_is_reached_but_not_chosen() {
        let mut n = ListNav::new(vec![true, false, true], 0);
        n.down();
        assert_eq!(n.at, 1, "the row that is off takes the highlight");
        assert_eq!(n.enter(), None, "and is not chosen");
        n.down();
        n.down();
        assert_eq!(n.at, 0, "down wraps past the last row");
        n.up();
        assert_eq!(
            (n.at, n.enter()),
            (2, Some(2)),
            "up wraps past the first row"
        );
        n.first();
        assert_eq!(n.at, 0);
        n.last();
        assert_eq!(n.at, 2);
        n.hover(1);
        assert_eq!((n.at, n.enter()), (1, None));
        let mut empty = ListNav::new(Vec::new(), 0);
        empty.down();
        empty.up();
        empty.last();
        assert_eq!((empty.at, empty.enter()), (0, None), "no rows, no choice");
    }

    #[test]
    fn list_nav_stop_variants_stop_at_the_ends() {
        let mut n = ListNav::new(vec![true; 3], 0);
        n.up_stop();
        assert_eq!(n.at, 0, "up stops at the first row");
        n.down_stop();
        n.down_stop();
        n.down_stop();
        assert_eq!(n.at, 2, "down stops at the last row");
        let mut empty = ListNav::new(Vec::new(), 0);
        empty.down_stop();
        empty.up_stop();
        assert_eq!(empty.at, 0);
    }
}
