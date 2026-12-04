//! Text submission with a single in-flight request.

/// Editable text and its submission lock.
#[derive(Default)]
pub struct Submit {
    /// Current input, preserved on failure.
    pub text: String,
    sent: Option<String>,
    retry_needed: bool,
}

impl Submit {
    /// Return the current text and lock, unless already locked or blank.
    pub fn submit(&mut self) -> Option<String> {
        if self.locked() || self.text.trim().is_empty() {
            return None;
        }
        self.sent = Some(self.text.clone());
        self.retry_needed = false;
        Some(self.text.clone())
    }

    /// Clear the submitted text if unchanged and unlock after success.
    pub fn done(&mut self) {
        if let Some(sent) = self.sent.take() {
            self.retry_needed = false;
            if sent == self.text {
                self.text.clear();
            }
        }
    }

    /// Unlock without losing the text after failure.
    pub fn failed(&mut self) {
        if self.sent.take().is_some() {
            self.retry_needed = true;
        }
    }

    /// Whether a submission is pending.
    pub fn locked(&self) -> bool {
        self.sent.is_some()
    }

    /// A host failure was received; the current input is available for an explicit retry.
    pub fn retry_needed(&self) -> bool {
        self.retry_needed
    }
}

#[cfg(test)]
mod tests {
    use super::Submit;

    #[test]
    fn submit_done_preserves_edits_during_lock() {
        let mut form = Submit {
            text: "first".into(),
            ..Default::default()
        };
        assert_eq!(form.submit().as_deref(), Some("first"));
        form.text = "second".into();
        form.done();
        assert!(!form.locked());
        assert_eq!(form.text, "second");
    }

    #[test]
    fn submit_locks_until_done_or_failed() {
        let mut form = Submit::default();
        assert_eq!(form.submit(), None);
        form.text = "  ".into();
        assert_eq!(form.submit(), None);
        form.text = " hello ".into();
        assert_eq!(form.submit().as_deref(), Some(" hello "));
        assert!(form.locked());
        assert_eq!(form.submit(), None);
        form.failed();
        assert!(!form.locked());
        assert_eq!(form.text, " hello ");
        assert_eq!(form.submit().as_deref(), Some(" hello "));
        form.done();
        assert!(!form.locked());
        assert!(form.text.is_empty());
    }

    #[test]
    fn v2_submit_failure_is_visible_and_retries_preserve_unicode() {
        let mut s = Submit {
            text: "Olá 世界".into(),
            ..Default::default()
        };
        assert!(!s.retry_needed());
        assert_eq!(s.submit().as_deref(), Some("Olá 世界"));
        s.failed();
        assert!(s.retry_needed());
        assert!(!s.locked());
        assert_eq!(s.text, "Olá 世界");
        assert_eq!(s.submit().as_deref(), Some("Olá 世界"));
        assert!(!s.retry_needed());
        assert_eq!(s.submit(), None);
        s.done();
        assert!(!s.retry_needed());
        assert!(s.text.is_empty());
    }
}
