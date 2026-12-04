use crate::button::ring;
use crate::{Node, Theme, Tx};
use rune as r;
use std::rc::Rc;
pub use sync_labs_ui_core::preview::{PreviewEvent, PreviewState};
pub(crate) type Toggle<S> = Rc<dyn Fn(&mut S, PreviewEvent, &mut Tx<'_>)>;

pub(crate) struct AnchorWiring<'a, S> {
    pub(crate) key: &'a str,
    pub(crate) panel: &'a str,
    pub(crate) name: Option<String>,
    pub(crate) show: bool,
    pub(crate) interactive: bool,
    pub(crate) toggle: Option<&'a Toggle<S>>,
}
pub(crate) fn anchor<S: 'static>(anchor: Node, wiring: AnchorWiring<'_, S>, t: &Theme) -> Node {
    let AnchorWiring {
        key,
        panel,
        name,
        show,
        interactive,
        toggle,
    } = wiring;
    let mut el = anchor.el.key(key);
    if let Some(name) = name {
        el = el.label(name);
    }
    if interactive {
        el = el.expanded(show).controls(panel);
    } else if show {
        el = el.described_by(panel);
    }
    if let Some(f) = toggle {
        let hover = f.clone();
        let focus = f.clone();
        let press = f.clone();
        let escape = f.clone();
        let (p1, p2) = (panel.to_owned(), panel.to_owned());
        el = ring(el.role("button").min_w(32.).min_h(32.), t, 1.)
            .on_hover_change(move |s: &mut S, inside, tx| {
                hover(
                    s,
                    if inside {
                        PreviewEvent::Hover(true)
                    } else {
                        PreviewEvent::HoverExit(tx.is_hovered(&p1))
                    },
                    &mut Tx::new(tx),
                );
            })
            .on_focus_within_change(move |s: &mut S, inside, tx| {
                focus(
                    s,
                    if inside {
                        PreviewEvent::Focus(true)
                    } else {
                        if interactive {
                            PreviewEvent::FocusExit(tx.focus_within(&p2))
                        } else {
                            PreviewEvent::TooltipBlur
                        }
                    },
                    &mut Tx::new(tx),
                );
            })
            .on_press_tx(move |s: &mut S, tx| press(s, PreviewEvent::Press, &mut Tx::new(tx)))
            .press_on_return()
            .on_key(move |s: &mut S, ev, tx| {
                if ev.key == r::Key::Escape && show {
                    escape(s, PreviewEvent::Dismiss, &mut Tx::new(tx));
                    true
                } else {
                    false
                }
            });
    }
    Node::from_el(el)
}

pub(crate) fn panel<S: 'static>(mut el: r::El, anchor: &str, toggle: Option<&Toggle<S>>) -> r::El {
    if let Some(f) = toggle {
        let hover = f.clone();
        let focus = f.clone();
        let escape = f.clone();
        let (a1, a2, back) = (anchor.to_owned(), anchor.to_owned(), anchor.to_owned());
        el = el
            .on_hover_change(move |s: &mut S, inside, tx| {
                // Entry into the drawn popup is movement within an already-open pair, not a new request.
                hover(
                    s,
                    PreviewEvent::PanelHover(inside || tx.is_hovered(&a1)),
                    &mut Tx::new(tx),
                );
            })
            .on_focus_within_change(move |s: &mut S, inside, tx| {
                focus(
                    s,
                    PreviewEvent::PanelFocus(inside || tx.focus_within(&a2)),
                    &mut Tx::new(tx),
                );
            })
            .on_key(move |s: &mut S, ev, tx| {
                if ev.key == r::Key::Escape {
                    escape(s, PreviewEvent::Dismiss, &mut Tx::new(tx));
                    tx.focus(back.clone(), true);
                    true
                } else {
                    false
                }
            });
    }
    el
}
