//! The detail panel: which task it shows and whether it came from the task's card.

/// Where the panel was opened from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The task's card: the card becomes the panel and leaves its slot on the board.
    Card,
    /// Anywhere else (a list, the palette, a notification): it comes in from the edge.
    Elsewhere,
}

/// The open panel, if any: the task it shows and where it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetState<Id> {
    open: Option<(Id, Origin)>,
}

impl<Id> Default for SheetState<Id> {
    fn default() -> Self {
        Self { open: None }
    }
}

impl<Id: PartialEq> SheetState<Id> {
    /// Show `id`; returns the task shown before, if another, for the app to flush its drafts.
    pub fn open(&mut self, id: Id, origin: Origin) -> Option<Id> {
        match self.open.replace((id, origin)) {
            Some((old, _)) if Some(&old) != self.current() => Some(old),
            _ => None,
        }
    }
    /// Close it; returns the task it showed.
    pub fn close(&mut self) -> Option<Id> {
        self.open.take().map(|(id, _)| id)
    }
    /// The task shown.
    pub fn current(&self) -> Option<&Id> {
        self.open.as_ref().map(|(id, _)| id)
    }
    /// Where it came from.
    pub fn origin(&self) -> Option<Origin> {
        self.open.as_ref().map(|(_, o)| *o)
    }
    /// Whether the board draws `id`'s slot instead of its card (the card became the panel).
    pub fn placeholder(&self, id: &Id) -> bool {
        matches!(&self.open, Some((open, Origin::Card)) if open == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_open_switch_close_and_placeholder_only_from_card() {
        let mut s = SheetState::default();
        assert_eq!(s.current(), None);
        assert_eq!(s.open("ALF-15", Origin::Card), None);
        assert!(s.placeholder(&"ALF-15"), "the card became the panel");
        assert!(!s.placeholder(&"ALF-16"));
        assert_eq!(
            s.open("ALF-15", Origin::Card),
            None,
            "same task: nothing to flush"
        );
        // Switching hands back the one before, for the app to flush its drafts.
        assert_eq!(s.open("ALF-16", Origin::Elsewhere), Some("ALF-15"));
        assert_eq!(
            (s.current(), s.origin()),
            (Some(&"ALF-16"), Some(Origin::Elsewhere))
        );
        assert!(
            !s.placeholder(&"ALF-16"),
            "from elsewhere: no slot on the board"
        );
        assert!(!s.placeholder(&"ALF-15"), "the old card comes back");
        assert_eq!(s.close(), Some("ALF-16"));
        assert_eq!(s.current(), None);
        assert_eq!(s.close(), None);
    }
}
