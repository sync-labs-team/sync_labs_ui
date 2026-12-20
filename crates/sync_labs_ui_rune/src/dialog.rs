use crate::button::act;
use crate::overlay::{self, Closer};
use crate::theme::{colour, shadow, text_style};
use crate::{Node, Theme, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;

type Close<E> = Box<dyn FnOnce(E, E, String, Option<String>) -> (E, E)>;

/// A centred modal with a fixed title/footer and a scrolling body. The host owns visibility.
/// With an `on_close` callback, Escape, outside press and the close control request dismissal
/// without activating a footer action. Without that callback, the modal traps focus and the host
/// must supply its own dismissal path, such as a footer action.
/// ```
/// use sync_labs_ui_rune::{Accent, Dialog, Theme, text};
/// let mut layer = vec![];
/// Dialog::new("detail", "Details").body(text("Sample")).build(&Theme::new(false, Accent::Blue), &mut layer);
/// ```
pub struct Dialog {
    key: String,
    label: String,
    opener: Option<String>,
    initial: Option<String>,
    body: Option<Node>,
    footer: Option<Node>,
    reduced: bool,
    max_height: f32,
    warning_mark: bool,
    alert_description: Option<String>,
    close: Option<Close<r::El>>,
}
impl Dialog {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            opener: None,
            initial: None,
            body: None,
            footer: None,
            reduced: false,
            max_height: 680.,
            warning_mark: false,
            alert_description: None,
            close: None,
        }
    }
    pub fn opener(mut self, key: impl Into<String>) -> Self {
        self.opener = Some(key.into());
        self
    }
    /// Focus a named child on mount; default remains the panel itself.
    pub fn initial_focus(mut self, key: impl Into<String>) -> Self {
        self.initial = Some(key.into());
        self
    }
    pub fn body(mut self, node: Node) -> Self {
        self.body = Some(node);
        self
    }
    pub fn footer(mut self, node: Node) -> Self {
        self.footer = Some(node);
        self
    }
    /// Cap the modal height in logical points. Finite values are bounded to 160–680;
    /// non-finite values retain the previous cap (680 by default). Smaller windows still shrink the panel.
    pub fn max_height(mut self, height: f32) -> Self {
        if height.is_finite() {
            self.max_height = height.clamp(160., 680.);
        }
        self
    }
    pub(crate) fn warning_mark(mut self) -> Self {
        self.warning_mark = true;
        self
    }
    /// Destructive confirmation uses the dialog's existing modal mechanics with an
    /// alert-dialog role and the host's exact consequence as its description.
    pub(crate) fn alert_description(mut self, description: String) -> Self {
        self.alert_description = Some(description);
        self
    }
    pub fn reduced_motion(mut self, reduced: bool) -> Self {
        self.reduced = reduced;
        self
    }
    /// Install the host's dismissal request handler and enable the built-in dismissal controls.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        let f: Closer<S> = Rc::new(f);
        self.close = Some(Box::new(move |panel, button, key, opener| {
            let g = f.clone();
            let to = opener.clone();
            let button = act(move |s: &mut S, tx| {
                g(s, tx);
                overlay::back(tx, to.as_deref());
            })
            .apply(button);
            let panel = panel.on_mount(move |_: &mut S, tx| tx.focus(key.clone(), false));
            (overlay::modal(panel, opener, f), button)
        }));
        self
    }
    pub fn build(self, t: &Theme, layer: &mut Vec<Node>) {
        let q = t.tone();
        let key = self.key;
        let s = tok::SPACE;
        layer.push(Node::from_el(overlay::scrim(
            format!("{key}-scrim"),
            q.scrim_dialog,
            self.reduced,
        )));
        let mut panel = r::col()
            .key(key.clone())
            .role(if self.alert_description.is_some() {
                "alertdialog"
            } else {
                "dialog"
            })
            .label(self.label.clone())
            .focusable(true)
            .tab_index(-1)
            .no_focus_ring()
            .w_frac(1.)
            .max_w(tok::SIZE.dialog)
            .h_frac(0.88)
            .max_h(self.max_height)
            .shrink()
            .min_h(0.)
            .radius(18.)
            .fill(colour(q.card))
            .clip_rounded(18.)
            .transition(r::Transition::none());
        if let Some(description) = self.alert_description {
            panel = panel.description(description);
        }
        panel = tok::SHADOW
            .dialog
            .iter()
            .fold(panel, |el, l| el.box_shadow(shadow(q, l)));
        let mut head = r::row()
            .key(format!("{key}-head"))
            .w_full()
            .border_sides([0., 0., 1., 0.], colour(q.sep))
            .padding(s.l)
            .gap(s.s)
            .center_y();
        if self.warning_mark {
            head = head.child(
                r::text("!")
                    .font(text_style(tok::TYPE.section))
                    .color(colour(q.text))
                    .a11y_hidden(),
            );
        }
        head = head.child(
            r::text(self.label)
                .font(text_style(tok::TYPE.section))
                .color(colour(q.text))
                .grow(1.)
                .shrink()
                .wrap(),
        );
        if let Some(close) = self.close {
            let button = overlay::close_button(
                format!("{key}-close"),
                "Close".into(),
                tok::SIZE.round_button,
                14.,
                q,
            )
            .radius(tok::RADIUS.control)
            .fill(colour(q.card))
            .border(1., colour(q.sep));
            let (p, b) = close(
                panel,
                button,
                self.initial.unwrap_or_else(|| key.clone()),
                self.opener,
            );
            panel = p;
            head = head.child(b);
        } else {
            panel = panel.modal_trap();
        }
        panel = panel.child(head);
        if let Some(body) = self.body {
            panel = panel.child(
                r::col()
                    .key(format!("{key}-body"))
                    .w_full()
                    .grow(1.)
                    .shrink()
                    .min_h(0.)
                    .padding(s.l)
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
                    .padding(s.l)
                    .border_sides([1., 0., 0., 0.], colour(q.sep))
                    .child(footer.el),
            );
        }
        layer.push(Node::from_el(
            r::row()
                .key(format!("{key}-layer"))
                .absolute(0., 0.)
                .w_full()
                .h_full()
                .padding(s.l)
                .center()
                .transition(r::Transition::none())
                .child(panel),
        ));
    }
}
