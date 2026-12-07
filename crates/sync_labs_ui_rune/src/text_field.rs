//! Line 9 of the catalogue: TextField (R3 option 1, "Campo suave").
use crate::theme::{colour, kit, text_style};
use crate::{Button, Icon, Node, TextEdit, Theme, Tx};
use rune as r;
use sync_labs_ui_tokens as tok;

/// A soft field that sends its text: `fill`, radius 12, icon at the start; Return sends.
/// While `locked` (a send in flight) it is read-only at 65% with the `sending` text.
/// Keys: wrapper = key; "{key}-input"; "{key}-icon"; "{key}-sending"; several lines: "{key}-rows".
/// ```
/// use sync_labs_ui_rune::{Accent,TextEdit,TextField,Theme};
/// let edit=TextEdit::new("Mensagem");
/// let node=TextField::new("message",&edit,false).label("Mensagem")
///     .error("Envio não concluído").build(&Theme::new(false,Accent::Blue));
/// let _=node;
/// ```
pub struct TextField {
    key: String,
    edit: r::TextEdit,
    pub(crate) locked: bool,
    icon: Option<&'static Icon>,
    placeholder: String,
    label: Option<String>,
    sending: Option<String>,
    multiline: bool,
    rows: (usize, usize),
    error: Option<String>,
    retry: Option<Box<dyn FnOnce(Button) -> Button>>,
    // No `type` alias: `public_api_is_neutral` rejects any alias that names Rune.
    on_edit: Option<Box<dyn FnOnce(r::El) -> r::El>>,
    on_submit: Option<Box<dyn FnOnce(r::El) -> r::El>>,
    input_map: Option<Box<dyn FnOnce(r::El) -> r::El>>,
    // InputGroup's addons, inside the field surface and its focus-within ring.
    lead: Vec<r::El>,
    trail: Vec<r::El>,
    // InputGroup with a focusable action: the ring follows the input, never the action.
    ring_on_input: bool,
}
impl TextField {
    /// `locked` = `Submit::locked()`.
    pub fn new(key: impl Into<String>, edit: &TextEdit, locked: bool) -> TextField {
        TextField {
            key: key.into(),
            edit: edit.inner().clone(),
            locked,
            icon: None,
            placeholder: String::new(),
            label: None,
            sending: None,
            multiline: false,
            rows: (1, 6),
            error: None,
            retry: None,
            on_edit: None,
            on_submit: None,
            input_map: None,
            lead: Vec::new(),
            trail: Vec::new(),
            ring_on_input: false,
        }
    }
    /// 16, `text2`, at the start.
    pub fn icon(mut self, i: &'static Icon) -> Self {
        self.icon = Some(i);
        self
    }
    pub fn placeholder(mut self, p: impl Into<String>) -> Self {
        self.placeholder = p.into();
        self
    }
    /// Accessible name (without it, the placeholder names the field).
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    /// The app's text shown at the end while locked (e.g. "Enviando…").
    pub fn sending(mut self, l: impl Into<String>) -> Self {
        self.sending = Some(l.into());
        self
    }
    /// Several lines: Return sends, Shift+Return breaks the line.
    pub fn multiline(mut self) -> Self {
        self.multiline = true;
        self
    }
    /// With `multiline` only: grows from `min` to `max` lines, then scrolls (default 1 to 6).
    pub fn rows(mut self, min: usize, max: usize) -> Self {
        self.rows = (min.max(1), max.max(min.max(1)));
        self
    }
    /// A host-supplied failure message. It never clears the editor's text.
    pub fn error(mut self, message: impl Into<String>) -> Self {
        let message = message.into();
        self.error = (!message.trim().is_empty()).then_some(message);
        self
    }
    /// Retry the app's submission explicitly; the button is absent while locked.
    pub fn on_retry<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.retry = Some(Box::new(move |button| button.on_press(f)));
        self
    }
    pub fn on_edit<S: 'static>(
        mut self,
        f: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    ) -> Self {
        self.on_edit = Some(Box::new(move |field| {
            field.on_edit(move |s| f(s).inner_mut())
        }));
        self
    }
    /// Return, while unlocked. The app sends through `Submit` and locks the field.
    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.on_submit = Some(Box::new(move |field| {
            field.on_submit(move |s: &mut S, tx| f(s, &mut Tx::new(tx)))
        }));
        self
    }
    pub(crate) fn map_input(mut self, f: impl FnOnce(r::El) -> r::El + 'static) -> Self {
        let previous = self.input_map.take();
        self.input_map = Some(Box::new(move |el| {
            f(if let Some(map) = previous {
                map(el)
            } else {
                el
            })
        }));
        self
    }
    /// Addons before and after the input, inside the surface (InputGroup).
    pub(crate) fn slots(mut self, lead: Vec<r::El>, trail: Vec<r::El>) -> Self {
        self.lead = lead;
        self.trail = trail;
        self
    }
    /// The field ring shows while the input has the keyboard focus, not while an addon does.
    // shortcut: Rune's focus-within is path-prefix only, so a pointer click on the input draws
    // no ring in this mode (caret only); switch back to `focus_within_ring` when Rune can
    // exclude a child from it.
    pub(crate) fn ring_on_input(mut self) -> Self {
        self.ring_on_input = true;
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let body = text_style(tok::TYPE.body);
        let name = self
            .label
            .clone()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| (!self.placeholder.trim().is_empty()).then(|| self.placeholder.clone()))
            .unwrap_or_else(|| "Campo de texto".into());
        let mut field = r::text_input(&self.edit, body)
            .key(format!("{}-input", self.key))
            .w_full()
            .color(colour(q.text))
            .placeholder(self.placeholder.clone(), colour(q.text2))
            .caret(colour(q.text), kit(t).selection())
            .read_only(self.locked)
            .label(name);
        if !self.multiline {
            field = field.single_line().h(tok::TYPE.body.line);
        }
        // Read-only keeps focus and caret moves; only sending waits for the unlock.
        if let Some(f) = self.on_edit {
            field = f(field);
        }
        if !self.locked
            && let Some(f) = self.on_submit
        {
            field = f(field);
        }
        if let Some(map) = self.input_map {
            field = map(field);
        }
        let input = if self.multiline {
            r::col()
                .key(format!("{}-rows", self.key))
                .grow(1.)
                .shrink()
                .child(r::auto_grow(field, self.rows.0, self.rows.1))
        } else {
            field.grow(1.).shrink().min_w(0.)
        };
        let mut wrap = r::row()
            .key(self.key.clone())
            .fill(colour(q.fill))
            .radius(tok::RADIUS.field)
            .py(tok::SPACE.s)
            .px(tok::SPACE.m)
            .gap(tok::SPACE.s)
            .items_start()
            .focus_ring_radius(tok::RADIUS.field);
        // Accepted `:focus-within { outline: 2px solid accent_text; outline-offset: 1px }`.
        wrap = if self.ring_on_input {
            wrap.focus_ring_for(format!("{}-input", self.key), 2., 1., colour(q.accent_text))
        } else {
            wrap.focus_within_ring(2., 1., colour(q.accent_text))
        };
        if let Some(i) = self.icon {
            wrap = wrap.child(
                r::icon(i.rune_icon(), tok::ICON.md)
                    .key(format!("{}-icon", self.key))
                    .color(colour(q.text2))
                    .mt(2.)
                    .a11y_hidden(),
            );
        }
        wrap = wrap.children(self.lead).child(input).children(self.trail);
        if self.locked {
            if let Some(s) = self.sending {
                let small = tok::Text {
                    line: tok::TYPE.body.line,
                    ..tok::TYPE.callout
                };
                wrap = wrap.child(
                    r::text(s)
                        .key(format!("{}-sending", self.key))
                        .font(text_style(small))
                        // The whole locked wrapper is dimmed; the status still needs readable ink.
                        .color(colour(q.text))
                        .live_region(r::LiveRegion::Polite),
                );
            }
            // Accepted `[data-lock=true] { opacity: .65 }` on the whole wrapper.
            wrap = wrap.layer_opacity(LOCKED_OPACITY);
        }
        if let Some(error) = self.error {
            let mut group = r::col().w_full().gap(tok::SPACE.xs).child(wrap).child(
                r::text(error.clone())
                    .key(format!("{}-error", self.key))
                    .role("alert")
                    .label(error)
                    .font(text_style(tok::TYPE.callout))
                    .color(colour(q.red_text))
                    .wrap()
                    .live_region(r::LiveRegion::Polite),
            );
            if let Some(retry) = self.retry.filter(|_| !self.locked) {
                group = group.child(
                    retry(Button::row(
                        format!("{}-retry", self.key),
                        "Tentar novamente",
                    ))
                    .build(t)
                    .el,
                );
            }
            return Node::from_el(group);
        }
        Node::from_el(wrap)
    }
}

/// Accepted `[data-lock=true] { opacity: .65 }`; the Harness cannot read layer opacity (rune#2524).
pub(crate) const LOCKED_OPACITY: f32 = 0.65;
