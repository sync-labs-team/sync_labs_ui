use crate::button::{act, ring};
use crate::theme::{colour, spring, text_style};
use crate::{Node, Theme, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;

type Toggle<E> = Box<dyn FnOnce(E, Option<E>, bool, String) -> (E, Option<E>)>;

/// A single host-controlled section. Closed content is unmounted; the host can compose
/// exclusive sections using one_open. Escape in the body closes and returns focus.
/// ```
/// use sync_labs_ui_rune::{Accordion,Theme,Accent,text};
/// let _=Accordion::new("acc","Section",text("Content")).open(true).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Accordion {
    key: String,
    label: String,
    body: Node,
    open: bool,
    disabled: bool,
    reduced: bool,
    toggle: Option<Toggle<r::El>>,
}
impl Accordion {
    pub fn new(key: impl Into<String>, label: impl Into<String>, body: Node) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            body,
            open: false,
            disabled: false,
            reduced: false,
            toggle: None,
        }
    }
    pub fn open(mut self, on: bool) -> Self {
        self.open = on;
        self
    }
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    pub fn reduced_motion(mut self, on: bool) -> Self {
        self.reduced = on;
        self
    }
    pub fn on_toggle<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.toggle = Some(Box::new(move |head, body, open, key| {
            let g = f.clone();
            let k = key.clone();
            let heading = act(move |s, tx| {
                g(s, !open, tx);
                tx.focus_ring(&k, tx.by_keys());
            })
            .apply(head);
            let body = body.map(|el| {
                el.on_key(move |s: &mut S, ev, tx| {
                    if ev.key != r::Key::Escape {
                        return false;
                    }
                    f(s, false, &mut Tx::new(tx));
                    tx.focus(key.clone(), true);
                    true
                })
            });
            (heading, body)
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let heading = format!("{}-heading", self.key);
        let panel = format!("{}-body", self.key);
        let motion = if self.reduced {
            r::Spring::NONE
        } else {
            spring(tok::SPRING.slide)
        };
        let mut head = r::row()
            .key(heading.clone())
            .role("button")
            .label(self.label.clone())
            .expanded(self.open)
            .controls(panel.clone())
            .w_full()
            .min_h(44.)
            .padding(tok::SPACE.m)
            .radius(tok::RADIUS.control)
            .center_y()
            .gap(tok::SPACE.s)
            .child(
                r::text(self.label)
                    .font(text_style(tok::TYPE.section))
                    .color(colour(q.text))
                    .grow(1.)
                    .shrink()
                    .wrap()
                    .a11y_hidden(),
            )
            .child(
                r::text("›")
                    .color(colour(q.text2))
                    .rotate(if self.open {
                        std::f32::consts::FRAC_PI_2
                    } else {
                        0.
                    })
                    .motion(motion)
                    .a11y_hidden(),
            );
        let mut body = self.open.then(|| {
            r::col()
                .key(panel)
                .role("group")
                .label("Conteúdo da seção")
                .w_full()
                .padding(tok::SPACE.m)
                .child(self.body.el)
        });
        if self.disabled {
            head = head.disabled(true).layer_opacity(0.55);
        } else if let Some(f) = self.toggle {
            (head, body) = f(ring(head, t, -2.), body, self.open, heading);
        }
        let mut root = r::col()
            .key(self.key)
            .w_full()
            .radius(tok::RADIUS.card)
            .fill(colour(q.card))
            .border(1., colour(q.sep))
            .child(head);
        if let Some(body) = body {
            root = root.child(body);
        }
        Node::from_el(root)
    }
}
/// General-purpose alias for a collapsible section.
/// The expanded state and toggle callback use the same host-controlled contract as
/// [`Accordion`].
/// ```
/// use sync_labs_ui_rune::{Accordion, Accent, Collapsible, Theme, text};
/// let section: Accordion = Collapsible::new("help", "Help", text("Details")).open(true);
/// let _ = section.build(&Theme::new(false, Accent::Blue));
/// ```
pub type Collapsible = Accordion;
