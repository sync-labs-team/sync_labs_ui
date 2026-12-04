//! Host-owned hover/focus/press state.
/// Intent from the joined anchor and preview surfaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewEvent {
    /// Whether pointer is over either surface.
    Hover(bool),
    /// A surface exit; other surface may remain hovered, but exit never opens.
    HoverExit(bool),
    /// Popup surface hover update; ignored after dismissal.
    PanelHover(bool),
    /// Whether keyboard focus is inside either surface.
    Focus(bool),
    /// A surface exit; other surface may remain focused, but exit never opens.
    FocusExit(bool),
    /// A noninteractive tooltip loses trigger focus, releasing a clicked pin.
    TooltipBlur,
    /// Popup surface focus update; ignored after dismissal.
    PanelFocus(bool),
    /// Explicit pointer, touch, or keyboard activation of the anchor.
    Press,
    /// Explicit Escape/close; blocks automatic reopening until a fresh entry.
    Dismiss,
}
/// Per-instance host-owned state. Visibility is a consequence of intent, never a stale
/// renderer snapshot. Exit updates cannot turn a closed preview open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PreviewState {
    showing: bool,
    hovered: bool,
    focused: bool,
    pinned: bool,
    hold_hover: bool,
    hold_focus: bool,
}
impl PreviewState {
    /// True while presentation is requested.
    pub fn showing(self) -> bool {
        self.showing
    }
    /// Apply one input event, preserving the independent hover/focus dismissal latches.
    pub fn apply(&mut self, event: PreviewEvent) {
        match event {
            PreviewEvent::Hover(inside) => {
                self.hovered = inside;
                if inside {
                    if !self.hold_hover {
                        self.showing = true;
                    }
                } else {
                    self.hold_hover = false;
                    self.close_if_idle();
                }
            }
            PreviewEvent::Focus(inside) => {
                self.focused = inside;
                if inside {
                    if !self.hold_focus {
                        self.showing = true;
                    }
                } else {
                    self.hold_focus = false;
                    self.close_if_idle();
                }
            }
            PreviewEvent::HoverExit(inside) => {
                self.hovered = inside;
                if !inside {
                    self.hold_hover = false;
                    self.close_if_idle();
                }
            }
            PreviewEvent::FocusExit(inside) => {
                self.focused = inside;
                if !inside {
                    self.hold_focus = false;
                    self.close_if_idle();
                }
            }
            PreviewEvent::TooltipBlur => {
                self.pinned = false;
                self.focused = false;
                self.hold_focus = false;
                self.close_if_idle();
            }
            PreviewEvent::PanelHover(inside) => {
                if self.showing {
                    self.apply(PreviewEvent::HoverExit(inside));
                }
            }
            PreviewEvent::PanelFocus(inside) => {
                if self.showing {
                    self.apply(PreviewEvent::FocusExit(inside));
                }
            }
            PreviewEvent::Press => {
                if self.pinned && self.showing {
                    self.dismiss();
                } else {
                    self.pinned = true;
                    self.showing = true;
                }
            }
            PreviewEvent::Dismiss => self.dismiss(),
        }
    }
    fn dismiss(&mut self) {
        self.showing = false;
        self.pinned = false;
        self.hold_hover = self.hovered;
        // Focus may immediately return from the panel to its trigger.
        self.hold_focus = true;
    }
    fn close_if_idle(&mut self) {
        if !self.pinned && !(self.hovered && !self.hold_hover || self.focused && !self.hold_focus) {
            self.showing = false;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escape_latches_until_new_intent_and_exit_never_reopens() {
        let mut s = PreviewState::default();
        s.apply(PreviewEvent::Hover(true));
        s.apply(PreviewEvent::Focus(true));
        assert!(s.showing());
        s.apply(PreviewEvent::Dismiss);
        s.apply(PreviewEvent::PanelFocus(false));
        s.apply(PreviewEvent::PanelHover(false));
        assert!(!s.showing());
        s.apply(PreviewEvent::HoverExit(true));
        assert!(!s.showing());
        s.apply(PreviewEvent::Hover(false));
        s.apply(PreviewEvent::Focus(true));
        assert!(!s.showing());
        s.apply(PreviewEvent::Focus(false));
        assert!(!s.showing());
        s.apply(PreviewEvent::Focus(true));
        assert!(s.showing());
    }
    #[test]
    fn tooltip_blur_releases_pin_but_hovercard_exit_preserves_it() {
        let mut tip = PreviewState::default();
        tip.apply(PreviewEvent::Hover(true));
        tip.apply(PreviewEvent::Focus(true));
        tip.apply(PreviewEvent::Press);
        tip.apply(PreviewEvent::HoverExit(false));
        assert!(tip.showing());
        let mut card = tip;
        card.apply(PreviewEvent::FocusExit(false));
        assert!(card.showing());
        tip.apply(PreviewEvent::TooltipBlur);
        assert!(!tip.showing());
        let mut hovered = PreviewState::default();
        hovered.apply(PreviewEvent::Hover(true));
        hovered.apply(PreviewEvent::Press);
        hovered.apply(PreviewEvent::TooltipBlur);
        assert!(hovered.showing());
        hovered.apply(PreviewEvent::HoverExit(false));
        assert!(!hovered.showing());
    }
    #[test]
    fn joined_surfaces_and_touch_pin_are_explicit() {
        let mut s = PreviewState::default();
        s.apply(PreviewEvent::Hover(true));
        s.apply(PreviewEvent::Hover(true));
        assert!(s.showing());
        s.apply(PreviewEvent::Focus(true));
        s.apply(PreviewEvent::Hover(false));
        assert!(s.showing());
        s.apply(PreviewEvent::Focus(false));
        assert!(!s.showing());
        s.apply(PreviewEvent::Press);
        assert!(s.showing());
        s.apply(PreviewEvent::Focus(false));
        assert!(s.showing());
        s.apply(PreviewEvent::Dismiss);
        s.apply(PreviewEvent::Focus(true));
        assert!(!s.showing());
        s.apply(PreviewEvent::Press);
        assert!(s.showing());
        s.apply(PreviewEvent::Press);
        assert!(!s.showing());
    }
}
