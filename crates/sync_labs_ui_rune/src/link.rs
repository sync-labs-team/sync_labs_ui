use crate::button::{Act, act, ring};
use crate::theme::{colour, text_style};
use crate::{Node, Theme, Tx};
use rune as r;
use sync_labs_ui_tokens as tok;

/// A local activation link. The host owns its destination and navigation; no URL is accepted.
/// ```
/// use sync_labs_ui_rune::{Link,Theme,Accent};
/// let _=Link::new("local","Open context").on_activate(|opened:&mut bool,_|*opened=true).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Link {
    key: String,
    label: String,
    disabled: bool,
    activate: Option<Act>,
}
impl Link {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            disabled: false,
            activate: None,
        }
    }
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    pub fn on_activate<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.activate = Some(act(f));
        self
    }
    pub(crate) fn with_act(mut self, a: Option<Act>) -> Self {
        self.activate = a;
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let ink = if self.disabled {
            q.text2
        } else {
            q.accent_text
        };
        let mut el = r::row()
            .key(self.key)
            .role("link")
            .label(self.label.clone())
            .min_w(32.)
            .min_h(32.)
            .shrink()
            .radius(tok::RADIUS.check)
            .center_y()
            .child(
                r::rich(
                    self.label.clone(),
                    vec![r::Span::new(0, self.label.len()).underline(colour(ink))],
                )
                .font(text_style(tok::TYPE.body))
                .color(colour(ink))
                .wrap()
                .shrink()
                .a11y_hidden(),
            );
        if self.disabled {
            el = el.disabled(true);
        } else if let Some(a) = self.activate {
            el = a.apply(ring(el, t, 1.));
        }
        Node::from_el(el)
    }
}
