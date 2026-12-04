//! Short notices with an undo, stacked and timed on the caller's clock (R5 toast 4), and the
//! agent notification (R7 banner 3): one at a time, errors fixed until a person acts.

/// Seconds a notice stays (1b:72-73).
pub const LIFE: f64 = 4.0;
/// Seconds the "undone" confirmation stays (R5 toast 4, accepted; not a token).
pub const UNDONE_LIFE: f64 = 2.0;
/// Notices shown at once; a new one past this drops the oldest that expires (R5 toast 4).
pub const MAX: usize = 3;
/// Seconds an activity stays in the notification (1b:458; not a token).
pub const BANNER_LIFE: f64 = 3.8;

/// One notice: the app's item, its time left and whether it was undone.
pub struct Notice<T> {
    id: u64,
    item: T,
    life: f64,
    remain: f64,
    /// Running since this clock; `None` while held.
    since: Option<f64>,
    undone: bool,
    /// An error: never expires, leaves only by [`Notices::dismiss`].
    fixed: bool,
}

impl<T> Notice<T> {
    /// Stable for the notice's life: key its view with it.
    pub fn id(&self) -> u64 {
        self.id
    }
    /// What the app showed it for.
    pub fn item(&self) -> &T {
        &self.item
    }
    /// After [`Notices::undo`]: show the confirmation, without undo or time line.
    pub fn undone(&self) -> bool {
        self.undone
    }
    /// An error shown with [`Notices::show_fixed`]: it has no time.
    pub fn fixed(&self) -> bool {
        self.fixed
    }
    /// Seconds left at `now` (frozen while held); infinite for a fixed notice.
    pub fn left(&self, now: f64) -> f64 {
        if self.fixed {
            return f64::INFINITY;
        }
        match self.since {
            Some(t0) => (self.remain - (now - t0)).max(0.0),
            None => self.remain,
        }
    }
    /// Time left as a share of its life, 1 to 0: the length of the time line (1 when fixed).
    pub fn fraction(&self, now: f64) -> f64 {
        if self.fixed {
            return 1.0;
        }
        self.left(now) / self.life
    }
}

/// The stack of notices, oldest first.
pub struct Notices<T> {
    list: Vec<Notice<T>>,
    next: u64,
}

impl<T> Default for Notices<T> {
    fn default() -> Self {
        Self {
            list: Vec::new(),
            next: 0,
        }
    }
}

impl<T> Notices<T> {
    /// Show `item` for [`LIFE`] from `now`, below the others; returns its id.
    pub fn show(&mut self, item: T, now: f64) -> u64 {
        self.push(item, now, Some(LIFE))
    }

    /// Show an error that never expires: it leaves only by [`dismiss`](Self::dismiss), a person's
    /// act. A full stack drops its oldest timed notice to make room, never a fixed one.
    pub fn show_fixed(&mut self, item: T, now: f64) -> u64 {
        self.push(item, now, None)
    }

    fn push(&mut self, item: T, now: f64, life: Option<f64>) -> u64 {
        if self.list.len() >= MAX
            && let Some(old) = self.list.iter().position(|n| !n.fixed)
        {
            self.list.remove(old);
        }
        self.next += 1;
        let span = life.unwrap_or(f64::INFINITY);
        self.list.push(Notice {
            id: self.next,
            item,
            life: span,
            remain: span,
            since: Some(now),
            undone: false,
            fixed: life.is_none(),
        });
        self.next
    }

    /// The close or the action on notice `id`: it goes now; returns its item.
    pub fn dismiss(&mut self, id: u64) -> Option<T> {
        let at = self.list.iter().position(|n| n.id == id)?;
        Some(self.list.remove(at).item)
    }

    /// The undo of notice `id`: returns its item once, for the app to revert, and turns the
    /// notice into the confirmation, running [`UNDONE_LIFE`] from `now`.
    pub fn undo(&mut self, id: u64, now: f64) -> Option<&T> {
        let n = self
            .list
            .iter_mut()
            .find(|n| n.id == id && !n.undone && n.left(now) > 0.0)?;
        n.undone = true;
        n.fixed = false;
        n.life = UNDONE_LIFE;
        n.remain = UNDONE_LIFE;
        n.since = Some(now);
        Some(&n.item)
    }

    /// Pointer over or focus inside notice `id` (`held`) stops its time; letting go resumes it.
    pub fn hold(&mut self, id: u64, held: bool, now: f64) {
        let Some(n) = self.list.iter_mut().find(|n| n.id == id) else {
            return;
        };
        match (held, n.since) {
            (true, Some(_)) => {
                n.remain = n.left(now);
                n.since = None;
            }
            (false, None) => n.since = Some(now),
            _ => {}
        }
    }

    /// Drops the notices whose time is up; true if any went.
    pub fn tick(&mut self, now: f64) -> bool {
        let before = self.list.len();
        self.list.retain(|n| n.left(now) > 0.0);
        self.list.len() != before
    }

    /// Oldest first.
    pub fn visible(&self) -> &[Notice<T>] {
        &self.list
    }

    /// The clock at which the next running notice ends (for the app's wake).
    pub fn next_due(&self, now: f64) -> Option<f64> {
        self.list
            .iter()
            .filter(|n| n.since.is_some() && !n.fixed)
            .map(|n| now + n.left(now))
            .reduce(f64::min)
    }
}

/// The agent notification (R7 banner 3): one shown at a time. A new activity replaces the one
/// shown, restarts the time ([`BANNER_LIFE`]) and is counted ([`more`](Self::more), "+N"). An
/// error is fixed: it stays until a person closes it or acts, an activity that arrives under it is
/// not shown (the app lists it elsewhere), and a newer error goes in front, the ones behind
/// counted ([`errors_behind`](Self::errors_behind), "+N erro") and back in turn as each goes.
pub struct Feed<T> {
    list: Notices<T>,
    more: usize,
}

impl<T> Default for Feed<T> {
    fn default() -> Self {
        Self {
            list: Notices::default(),
            more: 0,
        }
    }
}

impl<T> Feed<T> {
    fn has_error(&self) -> bool {
        self.list.list.iter().any(|n| n.fixed)
    }
    /// An agent's or client's activity from `now`; `false` (not shown) while an error is up.
    pub fn activity(&mut self, item: T, now: f64) -> bool {
        if self.has_error() {
            return false;
        }
        let replaced = !self.list.list.is_empty();
        self.list.list.clear();
        self.more = if replaced { self.more + 1 } else { 0 };
        self.list.push(item, now, Some(BANNER_LIFE));
        true
    }
    /// An error: in front, fixed until a person acts; an activity shown goes. Errors are never
    /// dropped to make room.
    pub fn error(&mut self, item: T, now: f64) -> u64 {
        self.list.list.retain(|n| n.fixed);
        self.more = 0;
        self.list.next += 1;
        let id = self.list.next;
        self.list.list.push(Notice {
            id,
            item,
            life: f64::INFINITY,
            remain: f64::INFINITY,
            since: Some(now),
            undone: false,
            fixed: true,
        });
        id
    }
    /// The one shown.
    pub fn front(&self) -> Option<&Notice<T>> {
        self.list.list.last()
    }
    /// How many activities the one shown replaced ("+N"); 0 under an error.
    pub fn more(&self) -> usize {
        self.more
    }
    /// Errors waiting behind the one shown ("+N erro").
    pub fn errors_behind(&self) -> usize {
        self.list
            .list
            .iter()
            .filter(|n| n.fixed)
            .count()
            .saturating_sub(1)
    }
    /// The close or the action on the one shown: it goes, and the error behind it, if any, shows.
    pub fn dismiss(&mut self) -> Option<T> {
        let n = self.list.list.pop()?;
        if !n.fixed {
            self.more = 0;
        }
        Some(n.item)
    }
    /// Pointer over or focus inside the one shown stops its time; letting go resumes it.
    pub fn hold(&mut self, held: bool, now: f64) {
        if let Some(id) = self.front().map(Notice::id) {
            self.list.hold(id, held, now);
        }
    }
    /// Drops the activity whose time is up; true if it went.
    pub fn tick(&mut self, now: f64) -> bool {
        let gone = self.list.tick(now);
        if gone && !self.list.list.iter().any(|n| !n.fixed) {
            self.more = 0;
        }
        gone
    }
    /// The clock at which the activity shown ends (for the app's wake).
    pub fn next_due(&self, now: f64) -> Option<f64> {
        self.list.next_due(now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids<'a>(n: &Notices<&'a str>) -> Vec<&'a str> {
        n.visible().iter().map(|x| *x.item()).collect()
    }

    #[test]
    fn undo_rejects_expired_even_before_poll() {
        let mut n = Notices::default();
        let id = n.show("task", 0.0);
        assert_eq!(n.undo(id, LIFE), None);
        assert!(n.tick(LIFE));
        let id = n.show("held", 10.0);
        n.hold(id, true, 11.0);
        assert_eq!(n.undo(id, 100.0), Some(&"held"));
        assert_eq!(n.undo(id, 100.0), None);
    }

    #[test]
    fn notices_stack_undo_pause_expire() {
        assert_eq!((LIFE, UNDONE_LIFE, MAX), (4.0, 2.0, 3));
        let mut n = Notices::default();
        let a = n.show("a", 0.0);
        assert_eq!(n.next_due(0.0), Some(4.0));
        assert!(!n.tick(3.99));
        assert!((n.visible()[0].fraction(1.0) - 0.75).abs() < 1e-9);
        assert!(n.tick(4.0), "gone at 4 s");
        assert!(n.visible().is_empty() && n.undo(a, 4.0).is_none());

        // Up to three, newest last; a fourth drops the oldest.
        for (i, k) in ["a", "b", "c", "d"].into_iter().enumerate() {
            n.show(k, 10.0 + i as f64 * 0.1);
        }
        assert_eq!(ids(&n), ["b", "c", "d"]);

        // Undo: the item comes back once, and "done" stays 2 s without another undo.
        let b = n.visible()[0].id();
        assert_eq!(n.undo(b, 11.0), Some(&"b"));
        assert!(n.visible()[0].undone());
        assert_eq!(n.undo(b, 11.0), None);
        assert!((n.visible()[0].fraction(11.0) - 1.0).abs() < 1e-9);
        assert!(!n.tick(12.99));
        assert!(n.tick(13.0));
        assert_eq!(ids(&n), ["c", "d"]);

        // Pointer or focus holds the time left; letting go resumes it.
        let mut n = Notices::default();
        let x = n.show("x", 0.0);
        n.hold(x, true, 1.0);
        assert_eq!(n.next_due(1.0), None);
        assert!(!n.tick(50.0), "held: never expires");
        assert!((n.visible()[0].left(50.0) - 3.0).abs() < 1e-9);
        n.hold(x, false, 50.0);
        assert!((n.visible()[0].fraction(51.5) - 0.375).abs() < 1e-9);
        assert!(!n.tick(52.99));
        assert!(n.tick(53.0));
    }

    #[test]
    fn fixed_notice_never_expires_and_leaves_by_dismiss() {
        let mut n = Notices::default();
        let e = n.show_fixed("erro", 0.0);
        assert!(n.visible()[0].fixed());
        assert_eq!(n.next_due(0.0), None, "nothing to wake for");
        assert!(!n.tick(1e9), "an error never expires");
        assert_eq!(ids(&n), ["erro"]);
        // A full stack drops the oldest timed notice, never the error.
        for k in ["a", "b", "c"] {
            n.show(k, 1.0);
        }
        assert_eq!(ids(&n), ["erro", "b", "c"]);
        assert!(n.tick(5.0));
        assert_eq!(ids(&n), ["erro"], "the timed ones went, the error stays");
        assert_eq!(n.dismiss(e), Some("erro"), "only a person's act takes it");
        assert!(n.visible().is_empty() && n.dismiss(e).is_none());
    }

    fn front<'a>(f: &Feed<&'a str>) -> Option<&'a str> {
        f.front().map(|n| *n.item())
    }

    #[test]
    fn feed_one_at_a_time_counts_and_restarts() {
        assert_eq!(BANNER_LIFE, 3.8);
        let mut f = Feed::default();
        assert!(f.activity("a", 0.0));
        assert_eq!((front(&f), f.more()), (Some("a"), 0));
        assert!(!f.tick(3.79));
        assert!(f.tick(3.8), "gone at 3.8 s");
        assert_eq!(front(&f), None);
        // A new one before 3.8 s replaces the old, counts it and restarts the time.
        f.activity("a", 10.0);
        f.activity("b", 12.0);
        f.activity("c", 13.0);
        assert_eq!((front(&f), f.more()), (Some("c"), 2), "the last, +2");
        assert_eq!(f.next_due(13.0), Some(16.8));
        assert!(!f.tick(16.79));
        assert!(f.tick(16.8));
        assert_eq!((front(&f), f.more()), (None, 0), "the count goes with it");
        // Pointer or focus holds it.
        f.activity("d", 20.0);
        f.hold(true, 21.0);
        assert!(!f.tick(99.0));
        f.hold(false, 99.0);
        assert!(!f.tick(101.7));
        assert!(f.tick(101.81), "2.8 s left after the hold");
        // X: gone at once.
        f.activity("e", 200.0);
        assert_eq!(f.dismiss(), Some("e"));
        assert_eq!(front(&f), None);
    }

    #[test]
    fn feed_errors_stay_stack_and_come_back() {
        let mut f = Feed::default();
        f.activity("a", 0.0);
        f.activity("b", 1.0);
        f.error("e1", 2.0);
        assert_eq!((front(&f), f.more(), f.errors_behind()), (Some("e1"), 0, 0));
        assert!(!f.tick(1e9), "an error does not go by itself");
        assert!(
            !f.activity("c", 3.0),
            "activity under an error is not shown"
        );
        assert_eq!(front(&f), Some("e1"));
        f.error("e2", 4.0);
        assert_eq!((front(&f), f.errors_behind()), (Some("e2"), 1), "+1 erro");
        assert!(!f.tick(1e9));
        // Closing or acting on the front brings the one before back.
        assert_eq!(f.dismiss(), Some("e2"));
        assert_eq!((front(&f), f.errors_behind()), (Some("e1"), 0));
        assert_eq!(f.dismiss(), Some("e1"));
        assert_eq!(front(&f), None);
        assert!(f.activity("d", 5.0), "with no error, activity shows again");
    }
}
