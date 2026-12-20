//! Public host-controlled, arbitrary-content anchored popover.
use crate::{Node, Theme, Tx, theme::kit};
use rune as r;
use rune_kit as rk;
use std::rc::Rc;

type Close<S> = Rc<dyn Fn(&mut S, &mut Tx<'_>)>;

/// An anchored floating surface with arbitrary host-rendered content and an independent name.
/// Host owns visibility and trigger actions. Provide `on_close` for outside and Escape requests.
/// The trigger and all content keep their application callbacks; the popover performs no I/O.
///
/// ```
/// use sync_labs_ui_rune::{Popover, Theme, Accent, text};
/// let mut layers = vec![];
/// let _ = Popover::<()>::new("p", "Details", text("Show"), text("Local content"))
///     .open(true).build(&Theme::new(false, Accent::Blue), &mut layers);
/// ```
pub struct Popover<S: 'static = ()> {
    key: String,
    label: String,
    trigger: Node,
    content: Node,
    open: bool,
    close: Option<Close<S>>,
}
impl<S: 'static> Popover<S> {
    /// Construct a named surface anchored below its trigger, flipping at viewport edges.
    /// Give the trigger its own key, distinct from the reserved `{key}-trigger` anchor.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        trigger: Node,
        content: Node,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            trigger,
            content,
            open: false,
            close: None,
        }
    }
    /// Mount the surface while the host says it is open.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
    /// Request dismissal by keyboard or outside press. The host updates visibility.
    pub fn on_close(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.close = Some(Rc::new(f));
        self
    }
    /// Return the inline trigger and append the native surface to the host root overlays.
    pub fn build(self, theme: &Theme, layer: &mut Vec<Node>) -> Node {
        let mut trigger = self.trigger.el.has_popup(r::HasPopup::Dialog);
        if self.open {
            trigger = trigger.controls(format!("{}-content", self.key));
        }
        let mut popover = rk::Popover::new(self.key)
            .label(self.label)
            .placement(rk::Placement::BottomStart)
            .trigger(trigger)
            .child(self.content.el)
            .open(self.open);
        if let Some(close) = self.close {
            popover = popover.on_close_tx(move |s: &mut S, tx| close(s, &mut Tx::new(tx)));
        }
        let mut overlays = Vec::new();
        // Escape is opt-in on the pinned Kit. Enable only this public popover.
        let mut popover_kit = kit(theme).clone();
        popover_kit.popover_escape = true;
        let node = popover.build(&popover_kit, &mut overlays);
        layer.extend(overlays.into_iter().map(Node::from_el));
        Node::from_el(node)
    }
}
