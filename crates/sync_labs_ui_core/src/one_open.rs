//! Exclusive popover state.

/// Holds at most one open key.
pub struct OneOpen<K>(Option<K>);

impl<K> Default for OneOpen<K> {
    fn default() -> Self {
        Self(None)
    }
}

impl<K: PartialEq> OneOpen<K> {
    /// Open a different key, or close the currently open key.
    pub fn toggle(&mut self, key: K) {
        self.0 = if self.is_open(&key) { None } else { Some(key) };
    }

    /// Close any open key.
    pub fn close(&mut self) {
        self.0 = None;
    }

    /// Whether this key is open.
    pub fn is_open(&self, key: &K) -> bool {
        self.0.as_ref() == Some(key)
    }
}

#[cfg(test)]
mod tests {
    use super::OneOpen;

    #[test]
    fn one_popover_at_a_time() {
        let mut state = OneOpen::default();
        state.toggle("A");
        assert!(state.is_open(&"A"));
        state.toggle("B");
        assert!(!state.is_open(&"A"));
        assert!(state.is_open(&"B"));
        state.toggle("B");
        assert!(!state.is_open(&"B"));
        state.toggle("A");
        state.close();
        assert!(!state.is_open(&"A"));
    }
}
