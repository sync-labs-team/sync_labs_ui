//! Deferred, once-only actions driven by the caller's clock.

/// Pending keyed actions, each with a deadline in seconds.
pub struct Delayed<K> {
    pending: Vec<(K, f64)>,
}

impl<K> Default for Delayed<K> {
    fn default() -> Self {
        Self {
            pending: Vec::new(),
        }
    }
}

impl<K: PartialEq + Clone> Delayed<K> {
    /// Whether the app has a deferred action for this key.
    pub fn is_pending(&self, key: &K) -> bool {
        self.pending.iter().any(|(pending, _)| pending == key)
    }

    /// Cancel a still-pending action; returns false after it has already fired or been cancelled.
    pub fn cancel(&mut self, key: &K) -> bool {
        let before = self.pending.len();
        self.pending.retain(|(pending, _)| pending != key);
        self.pending.len() != before
    }

    /// Schedule a key for `now + after`, in seconds. Returns false if it is already pending,
    /// leaving the existing deadline untouched.
    pub fn press(&mut self, key: K, now: f64, after: f64) -> bool {
        if self.is_pending(&key) {
            return false;
        }
        self.pending.push((key, now + after));
        true
    }

    /// Return and remove all keys whose deadlines are at or before `now`, once each.
    pub fn due(&mut self, now: f64) -> Vec<K> {
        let mut ready = Vec::new();
        self.pending.retain(|(key, deadline)| {
            if *deadline <= now {
                ready.push(key.clone());
                false
            } else {
                true
            }
        });
        ready
    }
}

#[cfg(test)]
mod tests {
    use super::Delayed;

    #[test]
    fn v2_04_cancel_before_deadline_and_rearm_once() {
        let mut delayed = Delayed::default();
        assert!(!delayed.is_pending(&"task"));
        assert!(delayed.press("task", 0.0, 2.0));
        assert!(delayed.is_pending(&"task"));
        assert!(delayed.due(1.9).is_empty());
        assert!(delayed.cancel(&"task"));
        assert!(!delayed.cancel(&"task"));
        assert!(!delayed.is_pending(&"task"));
        assert!(delayed.due(9.0).is_empty());
        assert!(delayed.press("task", 10.0, 2.0));
        assert!(delayed.due(11.99).is_empty());
        assert_eq!(delayed.due(12.0), vec!["task"]);
        assert!(!delayed.is_pending(&"task"));
        assert!(!delayed.cancel(&"task"));
        assert!(delayed.due(13.0).is_empty());
    }

    #[test]
    fn delayed_fires_once_after_0_9_s() {
        let mut delayed = Delayed::default();
        assert!(delayed.press("task", 0.0, 0.9));
        assert!(!delayed.press("task", 0.5, 0.9));
        assert!(delayed.due(0.89).is_empty());
        assert_eq!(delayed.due(0.9), vec!["task"]);
        assert!(delayed.due(1.0).is_empty());
        assert!(delayed.due(10.0).is_empty());
    }

    #[test]
    fn delayed_tracks_independent_deadlines_and_allows_rearming() {
        #[derive(Clone, PartialEq, Debug)]
        struct Key(u32);
        let mut delayed = Delayed::default();
        assert!(delayed.press(Key(1), 2.0, 1.0));
        assert!(delayed.press(Key(2), 2.0, 0.5));
        assert!(!delayed.press(Key(1), 2.4, 0.1));
        assert_eq!(delayed.due(2.5), vec![Key(2)]);
        assert!(delayed.press(Key(2), 2.5, 0.25));
        assert_eq!(delayed.due(2.75), vec![Key(2)]);
        assert_eq!(delayed.due(3.0), vec![Key(1)]);
        assert!(delayed.due(3.1).is_empty());
    }
}
