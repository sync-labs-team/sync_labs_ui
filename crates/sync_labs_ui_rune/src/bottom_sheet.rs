use crate::button::{act, ring};
use crate::overlay;
use crate::theme::{colour, spring, text_style};
use crate::{Node, Theme, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;
type Close<S> = Rc<dyn Fn(&mut S, &mut Tx<'_>)>;
/// Modal bottom sheet: fixed header and footer, scrolling body, host-owned dismissal.
/// With an `on_close` callback, Escape and the close control request dismissal; outside presses
/// also request dismissal by default. Without that callback, the modal traps focus and the host
/// must supply its own dismissal path, such as a footer action. The decorative handle is passive.
/// ```
/// use sync_labs_ui_rune::{BottomSheet,Theme,Accent,text};
/// let mut layer=vec![];
/// BottomSheet::<()>::new("sheet","Details").body(text("Sample")).build(&Theme::new(false,Accent::Blue),&mut layer);
/// ```
pub struct BottomSheet<S: 'static = ()> {
    key: String,
    label: String,
    body: Option<Node>,
    footer: Option<Node>,
    opener: Option<String>,
    close: Option<Close<S>>,
    outside: bool,
    reduced: bool,
    floating: bool,
    max_height: f32,
}
impl<S: 'static> BottomSheet<S> {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            body: None,
            footer: None,
            opener: None,
            close: None,
            outside: true,
            reduced: false,
            floating: false,
            max_height: 640.,
        }
    }
    pub fn body(mut self, node: Node) -> Self {
        self.body = Some(node);
        self
    }
    pub fn footer(mut self, node: Node) -> Self {
        self.footer = Some(node);
        self
    }
    pub fn opener(mut self, k: impl Into<String>) -> Self {
        self.opener = Some(k.into());
        self
    }
    /// Install the host's dismissal request handler and enable the built-in dismissal controls.
    pub fn on_close(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.close = Some(Rc::new(f));
        self
    }
    pub fn dismiss_outside(mut self, on: bool) -> Self {
        self.outside = on;
        self
    }
    pub fn reduced_motion(mut self, on: bool) -> Self {
        self.reduced = on;
        self
    }
    /// Opt into a floating sheet with margins on the sides and bottom.
    pub fn floating(mut self, on: bool) -> Self {
        self.floating = on;
        self
    }
    /// Cap the height in logical points (160–640). Non-finite values retain the previous cap.
    pub fn max_height(mut self, height: f32) -> Self {
        if height.is_finite() {
            self.max_height = height.clamp(160., 640.);
        }
        self
    }
    pub fn build(self, t: &Theme, layer: &mut Vec<Node>) {
        let q = t.tone();
        let key = self.key;
        layer.push(Node::from_el(overlay::scrim(
            format!("{key}-scrim"),
            q.scrim_dialog,
            self.reduced,
        )));
        let mut panel = r::col()
            .key(key.clone())
            .role("dialog")
            .label(self.label.clone())
            .focusable(true)
            .tab_index(-1)
            .no_focus_ring()
            .w_full()
            .max_w(if self.floating { 580. } else { 560. })
            .h_frac(0.75)
            .max_h(self.max_height)
            .min_h(0.)
            .shrink()
            .corners([tok::RADIUS.sheet, tok::RADIUS.sheet, 0., 0.])
            .fill(colour(q.sheet))
            .clip_rounded(tok::RADIUS.sheet)
            .gap(tok::SPACE.s);
        if self.floating {
            panel = panel.radius(tok::RADIUS.sheet);
        }
        let mut head = r::row()
            .w_full()
            .center_y()
            .padding(tok::SPACE.m)
            .gap(tok::SPACE.s)
            .child(
                r::text(self.label)
                    .font(text_style(tok::TYPE.section))
                    .color(colour(q.text))
                    .grow(1.)
                    .shrink()
                    .wrap(),
            );
        if self.floating {
            head = head.border_sides([0., 0., 1., 0.], colour(q.sep));
        }
        if let Some(close) = self.close {
            let f = close.clone();
            let to = self.opener.clone();
            let close_button =
                overlay::close_button(format!("{key}-close"), "Fechar".into(), 32., 14., q);
            let close_button = if self.floating {
                close_button
                    .radius(tok::RADIUS.control)
                    .fill(colour(q.sheet))
                    .border(1., colour(q.sep))
            } else {
                close_button
            };
            let button = act(move |s, tx| {
                f(s, tx);
                overlay::back(tx, to.as_deref());
            })
            .apply(ring(close_button, t, -2.));
            head = head.child(button);
            let mount = key.clone();
            panel = panel.on_mount(move |_: &mut S, tx| tx.focus(mount.clone(), false));
            if self.outside {
                panel = overlay::modal(panel, self.opener, close);
            } else {
                let to = self.opener.clone();
                panel = panel.modal_tx(false, move |s: &mut S, tx| {
                    close(s, &mut Tx::new(tx));
                    overlay::back(&mut Tx::new(tx), to.as_deref());
                });
                if let Some(to) = self.opener {
                    panel = panel.focus_return(to);
                }
            }
        } else {
            panel = panel.modal_trap();
        }
        panel = panel
            .child(
                r::row().w_full().center().pt(tok::SPACE.s).child(
                    r::el()
                        .size(if self.floating { 40. } else { 32. }, 4.)
                        .radius(tok::RADIUS.pill)
                        .fill(colour(if self.floating { q.text2 } else { q.sep }))
                        .a11y_hidden(),
                ),
            )
            .child(head);
        if let Some(body) = self.body {
            panel = panel.child(
                r::col()
                    .key(format!("{key}-body"))
                    .w_full()
                    .grow(1.)
                    .min_h(0.)
                    .shrink()
                    .padding(tok::SPACE.m)
                    .scroll(r::ScrollSpec {
                        stick_bottom: false,
                    })
                    .child(body.el),
            );
        }
        if let Some(footer) = self.footer {
            panel = panel.child(
                r::col()
                    .key(format!("{key}-foot"))
                    .w_full()
                    .padding(tok::SPACE.m)
                    .border_sides([1., 0., 0., 0.], colour(q.sep))
                    .child(footer.el),
            );
        }
        let transition = if self.reduced {
            r::Transition::none()
        } else {
            let s = spring(tok::SPRING.sheet);
            r::Transition::move_edge(r::Edge::Bottom).springs(r::SpringPair::new(s, s))
        };
        let mut anchor = r::col()
            .key(format!("{key}-layer"))
            .absolute(0., 0.)
            .w_full()
            .h_full()
            .justify_end()
            .items_center()
            .transition(transition);
        if self.floating {
            anchor = anchor.px(10.).pb(10.);
        }
        layer.push(Node::from_el(anchor.child(panel)));
    }
}
