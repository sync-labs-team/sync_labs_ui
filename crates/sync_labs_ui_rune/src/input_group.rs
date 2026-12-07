//! C04 InputGroup: a text field with addons inside its surface.
use crate::button::{Act, act, ring};
use crate::icons::{IconRole, IconState, role_for};
use crate::theme::{colour, text_style};
use crate::{Ic, IconSize, Node, TextEdit, TextField, Theme, Tx};
use rune as r;
use sync_labs_ui_tokens as tok;

/// Side of the in-field action: 28 pt, above the 24 pt minimum target.
const ACTION: f32 = 28.;

/// A [`TextField`] with addons inside the same surface and focus ring: a start icon, start and
/// end text (a unit, a currency, a domain) and one end action (clear, search, copy). The start
/// and end text are read with the field as its description, so "R$" or ".com" is never lost to
/// a screen reader or an agent. The host owns the text, the pending and error states.
/// Tab order: the input, then the action. Keys: wrapper = key; "{key}-input", "{key}-prefix",
/// "{key}-suffix", "{key}-action", "{key}-sending", "{key}-error".
///
/// ```
/// use sync_labs_ui_rune::{Accent, Ic, InputGroup, TextEdit, Theme};
/// let edit = TextEdit::new("1250,00");
/// let _ = InputGroup::new("price", "Preço", &edit)
///     .prefix("R$")
///     .action("Limpar preço", Some(Ic::Close))
///     .on_action(|cleared: &mut u32, _| *cleared += 1)
///     .build(&Theme::new(false, Accent::Blue));
/// ```
pub struct InputGroup {
    field: TextField,
    key: String,
    icon: Option<Ic>,
    prefix: Option<String>,
    suffix: Option<String>,
    action: Option<(String, Option<Ic>)>,
    on_action: Option<Act>,
    pending: bool,
    error: Option<String>,
    disabled: bool,
}
impl InputGroup {
    /// `label` is the field's accessible name.
    pub fn new(key: impl Into<String>, label: impl Into<String>, edit: &TextEdit) -> Self {
        let key = key.into();
        Self {
            field: TextField::new(key.clone(), edit, false).label(label),
            key,
            icon: None,
            prefix: None,
            suffix: None,
            action: None,
            on_action: None,
            pending: false,
            error: None,
            disabled: false,
        }
    }
    pub fn placeholder(mut self, p: impl Into<String>) -> Self {
        self.field = self.field.placeholder(p);
        self
    }
    /// A decorative icon at the start.
    pub fn icon(mut self, ic: Ic) -> Self {
        self.icon = Some(ic);
        self
    }
    /// Text before the input ("R$", "https://"); part of the field's description.
    pub fn prefix(mut self, text: impl Into<String>) -> Self {
        self.prefix = Some(text.into()).filter(|s| !s.trim().is_empty());
        self
    }
    /// Text after the input ("kg", ".com"); part of the field's description.
    pub fn suffix(mut self, text: impl Into<String>) -> Self {
        self.suffix = Some(text.into()).filter(|s| !s.trim().is_empty());
        self
    }
    /// One action at the end: an icon button named `label`, or the label as text without `icon`.
    pub fn action(mut self, label: impl Into<String>, icon: Option<Ic>) -> Self {
        let label = label.into();
        // A button never goes unnamed, as `ButtonGroup` does for its group.
        let label = if label.trim().is_empty() {
            "Ação".to_owned()
        } else {
            label
        };
        self.action = Some((label, icon));
        self
    }
    /// Pointer, Space or Return on the action.
    pub fn on_action<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.on_action = Some(act(f));
        self
    }
    /// Several lines growing from `min` to `max`: Return sends, Shift+Return breaks the line.
    pub fn multiline(mut self, min: usize, max: usize) -> Self {
        self.field = self.field.multiline().rows(min, max);
        self
    }
    /// The host is checking or sending: read-only, `status` shown at the end and announced, the
    /// action disabled. Empty `status` clears it.
    pub fn pending(mut self, status: impl Into<String>) -> Self {
        let status = status.into();
        self.pending = !status.trim().is_empty();
        if self.pending {
            self.field = self.field.sending(status);
        }
        self
    }
    /// A host-supplied failure: an alert under the field, `invalid` on the input and the message
    /// in its description. It never clears the text. Always shown, also while `pending` or
    /// `disabled`: the host decides when to clear it.
    pub fn error(mut self, message: impl Into<String>) -> Self {
        let message = message.into();
        self.error = (!message.trim().is_empty()).then_some(message);
        self
    }
    /// Not editable, not a Tab stop, the action disabled; the whole group dimmed once, at the
    /// disabled `Button` alpha (the action is not dimmed again).
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    pub fn on_edit<S: 'static>(
        mut self,
        f: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    ) -> Self {
        self.field = self.field.on_edit(f);
        self
    }
    /// Return, while neither pending nor disabled.
    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.field = self.field.on_submit(f);
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key;
        let off = self.disabled;
        let busy = self.pending;
        // The host owns the error: shown in every state, the host decides when to clear it.
        let error = self.error;
        let addon = |text: &str, which: &str| {
            r::text(text.to_owned())
                .key(format!("{key}-{which}"))
                .font(text_style(tok::Text {
                    line: tok::TYPE.body.line,
                    ..tok::TYPE.callout
                }))
                .color(colour(q.text2))
                .a11y_hidden()
        };
        let mut lead = Vec::new();
        if let Some(ic) = self.icon {
            lead.push(
                Node::icon(ic, IconSize::Md)
                    .color(role_for(IconState::Rest, IconRole::Text2).color(q))
                    .decorative()
                    .el
                    .key(format!("{key}-icon"))
                    .mt(2.),
            );
        }
        if let Some(p) = &self.prefix {
            lead.push(addon(p, "prefix"));
        }
        let mut trail = Vec::new();
        let mut ring_input = false;
        if let Some(s) = &self.suffix {
            trail.push(addon(s, "suffix"));
        }
        if let Some((label, icon)) = self.action {
            let mut b = r::row()
                .key(format!("{key}-action"))
                .role("button")
                .label(label.clone())
                .min_w(ACTION)
                .h(ACTION)
                // Centred on the 21 pt text line, so the field keeps its height.
                .my(-(ACTION - tok::TYPE.body.line) / 2.)
                .center()
                .radius(tok::RADIUS.pill)
                .hover(colour(q.fill2));
            b = match icon {
                Some(ic) => b.child(
                    Node::icon(ic, IconSize::Md)
                        .color(role_for(IconState::Rest, IconRole::Text2).color(q))
                        .decorative()
                        .el,
                ),
                None => b.px(tok::SPACE.s).child(
                    r::text(label)
                        .font(text_style(tok::Text {
                            line: tok::TYPE.body.line,
                            ..tok::TYPE.callout_strong
                        }))
                        .color(colour(q.accent_text))
                        .a11y_hidden(),
                ),
            };
            if off || busy {
                // The whole group is dimmed once (below, and the field's lock): dimming the
                // action as well would multiply the two.
                b = b.disabled(true);
            } else if self.on_action.is_none() {
                b = b
                    .disabled(true)
                    .layer_opacity(crate::icons::DISABLED_OPACITY);
            } else if let Some(a) = self.on_action {
                ring_input = true;
                // Offset 0: inside the field's own focus-within ring, never on top of it.
                b = a.apply(ring(b, t, 0.));
            }
            trail.push(b);
        }
        let description = [self.prefix, self.suffix, error.clone()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · ");
        let mut field = self.field.slots(lead, trail);
        if ring_input {
            field = field.ring_on_input();
        }
        if let Some(e) = &error {
            field = field.error(e.clone());
        }
        let invalid = error.is_some();
        field = field.map_input(move |el| {
            let mut el = if description.is_empty() {
                el
            } else {
                el.description(description)
            };
            if invalid {
                el = el.invalid(true);
            }
            if busy {
                el = el.busy(true);
            }
            if off {
                el = el.disabled(true).read_only(true).focusable(false);
            }
            el
        });
        // TextField locks (read-only, 65%) exactly while pending.
        field.locked = busy;
        let node = field.build(t);
        if off {
            node.opacity(crate::icons::DISABLED_OPACITY)
        } else {
            node
        }
    }
}
