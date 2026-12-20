//! Draft persistence driven by the caller's clock.

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DRAFT_ORDER: AtomicU64 = AtomicU64::new(0);

/// Debounce duration in seconds.
pub const DELAY: f64 = 0.8;
/// Success indicator duration in seconds.
pub const SAVED_FOR: f64 = 1.5;

/// A draft that waits for its first server load before sending.
pub struct Draft {
    order: u64,
    text: String,
    structured: bool,
    loaded: bool,
    edited: bool,
    deadline: Option<f64>,
    sent: Option<String>,
    saved_until: Option<f64>,
    retry_needed: bool,
}

impl Draft {
    /// Create an unloaded draft; structured drafts require explicit submission or blur.
    pub fn new(structured: bool) -> Self {
        Self {
            order: NEXT_DRAFT_ORDER.fetch_add(1, Ordering::Relaxed),
            text: String::new(),
            structured,
            loaded: false,
            edited: false,
            deadline: None,
            sent: None,
            saved_until: None,
            retry_needed: false,
        }
    }

    /// Accept server text only when there are no local edits or pending requests.
    pub fn load(&mut self, server: String) {
        self.loaded = true;
        if !self.edited && self.sent.is_none() {
            self.text = server;
        }
    }

    /// Update the local text and restart the debounce.
    pub fn edit(&mut self, text: String, now: f64) {
        self.text = text;
        self.edited = true;
        self.deadline = Some(now + DELAY);
        self.saved_until = None;
        self.retry_needed = false;
    }

    /// Send an edited, loaded draft if no request is pending.
    pub fn submit(&mut self) -> Option<String> {
        if !self.loaded || !self.edited || self.sent.is_some() {
            return None;
        }
        self.deadline = None;
        self.sent = Some(self.text.clone());
        self.retry_needed = false;
        self.sent.clone()
    }

    /// Send immediately on leaving the field, except after a failure that requires explicit retry.
    pub fn blur(&mut self) -> Option<String> {
        if self.retry_needed {
            return None;
        }
        self.submit()
    }

    /// Send a non-structured draft when the debounce expires.
    pub fn tick(&mut self, now: f64) -> Option<String> {
        if !self.structured && self.deadline.is_some_and(|deadline| now >= deadline) {
            return self.submit();
        }
        None
    }

    /// Finish the pending request; show success or schedule the newer text.
    pub fn done(&mut self, now: f64) {
        if let Some(sent) = self.sent.take() {
            self.retry_needed = false;
            if self.text == sent {
                self.edited = false;
                self.deadline = None;
                self.saved_until = Some(now + SAVED_FOR);
            } else {
                self.deadline = Some(now + DELAY);
            }
        }
    }

    /// Keep local text and stop automatic retries after a failed request.
    pub fn failed(&mut self) {
        if self.sent.take().is_some() {
            self.deadline = None;
            self.saved_until = None;
            self.retry_needed = true;
        }
    }

    /// Whether the success indicator is still visible.
    pub fn saved_visible(&self, now: f64) -> bool {
        self.saved_until.is_some_and(|until| now < until)
    }

    /// Whether this draft alone has an in-flight request.
    pub fn pending(&self) -> bool {
        self.sent.is_some()
    }

    /// A host failure stopped automatic retries; show an explicit retry in the app.
    pub fn retry_needed(&self) -> bool {
        self.retry_needed
    }
}

/// Independent drafts keyed by the application.
pub struct Autosave<K> {
    /// Drafts managed by this collection.
    pub drafts: HashMap<K, Draft>,
}

impl<K> Default for Autosave<K> {
    fn default() -> Self {
        Self {
            drafts: HashMap::new(),
        }
    }
}

impl<K: Clone + Eq + Hash> Autosave<K> {
    /// Return all drafts due for automatic submission in draft creation order.
    pub fn tick_all(&mut self, now: f64) -> Vec<(K, String)> {
        let mut ready: Vec<_> = self
            .drafts
            .iter_mut()
            .filter_map(|(key, draft)| {
                draft
                    .tick(now)
                    .map(|text| (draft.order, (key.clone(), text)))
            })
            .collect();
        ready.sort_unstable_by_key(|(order, _)| *order);
        ready
            .into_iter()
            .map(|(_, submission)| submission)
            .collect()
    }

    /// Submit all edited drafts that are ready, including structured drafts.
    /// A failed draft requires an explicit [Draft::submit] and is not flushed.
    pub fn flush_all(&mut self) -> Vec<(K, String)> {
        self.drafts
            .iter_mut()
            .filter_map(|(key, draft)| draft.blur().map(|text| (key.clone(), text)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{Autosave, Draft};

    fn loaded(structured: bool) -> Draft {
        let mut draft = Draft::new(structured);
        draft.load("server".into());
        draft
    }

    #[test]
    fn autosave_delay_and_saved_visibility() {
        let mut draft = loaded(false);
        draft.edit("new".into(), 0.0);
        assert_eq!(draft.tick(0.79), None);
        assert_eq!(draft.tick(0.8).as_deref(), Some("new"));
        assert_eq!(draft.tick(1.0), None);
        draft.done(1.0);
        assert!(draft.saved_visible(1.0));
        assert!(draft.saved_visible(2.49));
        assert!(!draft.saved_visible(2.5));
        assert_eq!(draft.tick(3.0), None);
    }

    #[test]
    fn autosave_debounces_continuous_edits() {
        let mut draft = loaded(false);
        for i in 0..=10 {
            let now = f64::from(i) * 0.3;
            assert_eq!(draft.tick(now), None);
            draft.edit(i.to_string(), now);
        }
        assert_eq!(draft.tick(3.79), None);
        assert_eq!(draft.tick(3.8).as_deref(), Some("10"));
    }

    #[test]
    fn autosave_edits_during_pending_and_late_load() {
        let mut draft = loaded(false);
        draft.edit("first".into(), 0.0);
        assert_eq!(draft.tick(0.8).as_deref(), Some("first"));
        draft.edit("second".into(), 0.9);
        draft.load("stale".into());
        assert_eq!(draft.submit(), None);
        assert_eq!(draft.tick(2.0), None);
        draft.done(2.0);
        assert!(!draft.saved_visible(2.0));
        assert_eq!(draft.tick(2.79), None);
        assert_eq!(draft.tick(2.8).as_deref(), Some("second"));
        draft.done(3.0);
        assert!(draft.saved_visible(3.0));
    }

    #[test]
    fn autosave_failure_waits_for_next_edit() {
        let mut draft = loaded(false);
        draft.edit("first".into(), 0.0);
        assert_eq!(draft.submit().as_deref(), Some("first"));
        draft.failed();
        assert_eq!(draft.text, "first");
        assert_eq!(draft.tick(20.0), None);
        draft.edit("next".into(), 20.0);
        assert_eq!(draft.tick(20.8).as_deref(), Some("next"));
    }

    #[test]
    fn v2_autosave_failure_is_per_draft_and_retry_explicit() {
        let mut title = loaded(false);
        let mut description = loaded(false);
        title.edit("Título".into(), 0.);
        description.edit("Descrição".into(), 0.);
        assert_eq!(title.submit().as_deref(), Some("Título"));
        assert!(title.pending());
        title.failed();
        assert!(title.retry_needed());
        assert!(!title.pending());
        assert!(!description.retry_needed());
        assert_eq!(title.tick(10.), None);
        assert_eq!(description.tick(0.8).as_deref(), Some("Descrição"));
        assert_eq!(title.submit().as_deref(), Some("Título"));
        assert!(!title.retry_needed());
        assert!(title.pending());
        title.done(11.);
        assert!(title.saved_visible(11.));
        assert!(!title.pending());
    }

    #[test]
    fn autosave_blur_and_submit_immediately() {
        let mut draft = loaded(false);
        assert_eq!(draft.blur(), None);
        draft.edit("blurred".into(), 0.0);
        assert_eq!(draft.blur().as_deref(), Some("blurred"));
        assert_eq!(draft.blur(), None);
        draft.done(0.1);
        draft.edit("submitted".into(), 0.2);
        assert_eq!(draft.submit().as_deref(), Some("submitted"));
    }

    #[test]
    fn autosave_failed_submission_does_not_retry_on_blur() {
        let mut draft = loaded(false);
        draft.edit("keep this text".into(), 0.);
        assert_eq!(draft.submit().as_deref(), Some("keep this text"));
        draft.failed();
        assert_eq!(draft.blur(), None);
        assert!(draft.retry_needed());
        assert_eq!(draft.submit().as_deref(), Some("keep this text"));
        assert!(!draft.retry_needed());
    }

    #[test]
    fn autosave_flush_all_sends_each_edited_draft_once() {
        let mut autosave = Autosave::default();
        let mut a = loaded(false);
        a.edit("A".into(), 0.0);
        let mut b = loaded(true);
        b.edit("B".into(), 0.0);
        autosave.drafts.insert((1, 0), a);
        autosave.drafts.insert((1, 1), b);
        autosave.drafts.insert((1, 2), loaded(false));
        let mut sent = autosave.flush_all();
        sent.sort();
        assert_eq!(sent, vec![((1, 0), "A".into()), ((1, 1), "B".into())]);
        assert!(autosave.flush_all().is_empty());
        assert!(autosave.tick_all(2.0).is_empty());
    }

    #[test]
    fn autosave_structured_only_on_submit_or_blur() {
        let mut draft = loaded(true);
        draft.edit("enter".into(), 0.0);
        assert_eq!(draft.tick(8.0), None);
        assert_eq!(draft.submit().as_deref(), Some("enter"));
        draft.done(8.0);
        draft.edit("leave".into(), 9.0);
        assert_eq!(draft.tick(10.0), None);
        assert_eq!(draft.blur().as_deref(), Some("leave"));
    }

    #[test]
    fn autosave_waits_for_load_and_preserves_early_edits() {
        let mut draft = Draft::new(false);
        draft.edit("local".into(), 0.0);
        assert_eq!(draft.tick(1.0), None);
        assert_eq!(draft.submit(), None);
        assert_eq!(draft.blur(), None);
        draft.load("server".into());
        assert_eq!(draft.tick(1.0).as_deref(), Some("local"));
    }

    #[test]
    fn autosave_tick_all_returns_due_keys() {
        let mut autosave = Autosave::default();
        let mut draft = loaded(false);
        draft.edit("value".into(), 0.0);
        autosave.drafts.insert(7, draft);
        assert!(autosave.tick_all(0.79).is_empty());
        assert_eq!(autosave.tick_all(0.8), vec![(7, "value".into())]);
        assert!(autosave.tick_all(1.0).is_empty());
    }

    #[test]
    fn autosave_tick_all_orders_due_keys_by_draft_creation() {
        #[derive(Clone, Debug, Eq, Hash, PartialEq)]
        struct Key(u8);

        let mut autosave = Autosave::default();
        let mut expected = Vec::new();
        for key in 0..12 {
            let mut draft = loaded(false);
            draft.edit("value".into(), 0.0);
            autosave.drafts.insert(Key(key), draft);
            expected.push((Key(key), "value".into()));
        }
        assert_eq!(autosave.tick_all(0.8), expected);
    }

    #[test]
    fn flush_all_preserves_failed_drafts_for_explicit_retry_and_sends_only_ready() {
        let mut autosave = Autosave::default();
        let mut failed = loaded(false);
        failed.edit("  failed local  ".into(), 0.);
        assert_eq!(failed.submit().as_deref(), Some("  failed local  "));
        failed.failed();
        let mut structured = loaded(true);
        structured.edit("structured".into(), 0.);
        let mut pending = loaded(false);
        pending.edit("already sent".into(), 0.);
        assert_eq!(pending.submit().as_deref(), Some("already sent"));
        let mut unloaded = Draft::new(false);
        unloaded.edit("waiting for load".into(), 0.);
        autosave.drafts.insert("failed", failed);
        autosave.drafts.insert("structured", structured);
        autosave.drafts.insert("pending", pending);
        autosave.drafts.insert("unloaded", unloaded);
        autosave.drafts.insert("clean", loaded(false));
        assert_eq!(
            autosave.flush_all(),
            vec![("structured", "structured".into())]
        );
        let failed = &autosave.drafts["failed"];
        assert!(failed.retry_needed());
        assert!(!failed.pending());
        assert_eq!(failed.text, "  failed local  ");
        assert!(autosave.drafts["pending"].pending());
        assert!(autosave.drafts["structured"].pending());
        assert!(!autosave.drafts["unloaded"].pending());
        assert!(autosave.flush_all().is_empty());
        assert!(autosave.tick_all(100.).is_empty());
        assert_eq!(
            autosave
                .drafts
                .get_mut("failed")
                .unwrap()
                .submit()
                .as_deref(),
            Some("  failed local  ")
        );
        assert!(autosave.flush_all().is_empty());
    }
}
