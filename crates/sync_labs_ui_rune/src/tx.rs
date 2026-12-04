use rune as r;
pub struct Tx<'a> {
    tx: &'a mut r::Tx,
}
impl<'a> Tx<'a> {
    pub(crate) fn new(tx: &'a mut r::Tx) -> Self {
        Self { tx }
    }
    pub fn focus(&mut self, key: &str) {
        self.tx.focus(key, true)
    }
    /// Whether a key brought this change (Rune `Tx::by_keys`): in the handler that opens a
    /// [`ContextMenu`](crate::ContextMenu), whether the Menu key or Shift+F10 did.
    pub fn by_keys(&self) -> bool {
        self.tx.by_keys()
    }
    /// Focus `key` with the keyboard ring on or off: a pointer pick hands focus back without it.
    pub(crate) fn focus_ring(&mut self, key: &str, ring: bool) {
        self.tx.focus(key, ring)
    }
    pub fn focus_when_shown(&mut self, key: &str) {
        self.tx.focus_when_shown(key, true)
    }
    /// Drops keyboard focus (Rune `Tx::blur`): nothing is focused after the handler.
    pub(crate) fn blur(&mut self) {
        self.tx.blur()
    }
    pub fn focused(&self) -> Option<&str> {
        self.tx.focused()
    }
    pub fn clock(&self) -> f64 {
        self.tx.clock()
    }
    pub fn wake_at(&mut self, t: f64) {
        self.tx.wake_at(t)
    }
    pub fn wake_after(&mut self, seconds: f64) {
        self.tx
            .wake_after(std::time::Duration::from_secs_f64(seconds))
    }
    pub fn animated(&mut self) {
        self.tx.animated()
    }
    pub fn color_motion(&mut self, s: sync_labs_ui_tokens::SpringSpec) {
        self.tx.color_motion(crate::layout::spring(s))
    }
}
