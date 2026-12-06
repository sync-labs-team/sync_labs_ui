//! Line 10 of the catalogue: EditableText (R3 option 3, "Linha de edição").
use crate::theme::{colour, kit, text_style};
use crate::{Button, Node, TextEdit, Theme, Tx, icons};
use rune as r;
use std::hash::Hash;
use std::rc::Rc;
use sync_labs_ui_core::autosave::{Autosave, DELAY, Draft};
use sync_labs_ui_tokens as tok;

/// Text edited in place that saves itself: a rounded field with an accent-text border while
/// focused, the label as a caption above and "Salvo" beside it. Keys: field (what
/// `tx.focused()` returns) = key; "{key}-label"; "{key}-saved"; "{key}-field" (padding and
/// line); several lines: "{key}-rows" (the growing viewport).
/// ```
/// use sync_labs_ui_rune::{Accent,EditableText,TextEdit,Theme};
/// let edit=TextEdit::new("Descrição");
/// let node=EditableText::new("description","description",&edit)
///     .label("Descrição").multiline().pending(true).build(&Theme::new(false,Accent::Blue));
/// let _=node;
/// ```
pub struct EditableText<K> {
    key: String,
    draft: K,
    edit: r::TextEdit,
    label: Option<String>,
    multiline: bool,
    rows: (usize, usize),
    style: tok::Text,
    saved: Option<(String, bool)>,
    pending: bool,
    error: Option<String>,
    retry: Option<Box<dyn FnOnce(Button) -> Button>>,
    // No `type` alias: `public_api_is_neutral` rejects any alias that names Rune.
    bind: Option<Box<dyn FnOnce(r::El, bool) -> r::El>>,
}
impl<K: Clone + Eq + Hash + 'static> EditableText<K> {
    pub fn new(key: impl Into<String>, draft: K, edit: &TextEdit) -> Self {
        EditableText {
            key: key.into(),
            draft,
            edit: edit.inner().clone(),
            label: None,
            multiline: false,
            // Accepted `textarea.editable`: 2 to 12 body lines.
            rows: (2, 12),
            style: tok::TYPE.body,
            saved: None,
            pending: false,
            error: None,
            retry: None,
            bind: None,
        }
    }
    /// The caption above the field, also its accessible name.
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    /// Several lines: Return breaks the line instead of sending.
    pub fn multiline(mut self) -> Self {
        self.multiline = true;
        self
    }
    /// With `multiline` only: grows from `min` to `max` lines, then scrolls (default 2 to 12).
    pub fn rows(mut self, min: usize, max: usize) -> Self {
        self.rows = (min.max(1), max.max(min.max(1)));
        self
    }
    /// Text style, `TYPE.body` by default.
    pub fn style(mut self, t: tok::Text) -> Self {
        self.style = t;
        self
    }
    /// `visible` = `Draft::saved_visible(now)`.
    pub fn saved(mut self, label: impl Into<String>, visible: bool) -> Self {
        self.saved = Some((label.into(), visible));
        self
    }
    /// Pass `Draft::pending()`; the editor remains editable, and its status is announced.
    pub fn pending(mut self, on: bool) -> Self {
        self.pending = on;
        self
    }
    /// Host-owned error message; retry remains explicit rather than a hidden automatic loop.
    pub fn error(mut self, message: impl Into<String>) -> Self {
        let message = message.into();
        self.error = (!message.trim().is_empty()).then_some(message);
        self
    }
    pub fn on_retry<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.retry = Some(Box::new(move |button| button.on_press(f)));
        self
    }
    /// A change edits the draft and wakes the app at the end of `DELAY` (its `poll` pushes
    /// `drafts.tick_all(now)` into the outbox). Return on one line, leaving the field and the
    /// window deactivating send at once into `outbox`, except that a failed draft requires an
    /// explicit retry. A missing draft does nothing.
    pub fn bind<S: 'static>(
        mut self,
        edit: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
        drafts: fn(&mut S) -> &mut Autosave<K>,
        outbox: fn(&mut S) -> &mut Vec<(K, String)>,
    ) -> Self {
        let k = self.draft.clone();
        self.bind = Some(Box::new(move |el: r::El, multiline: bool| {
            let edit = Rc::new(edit);
            let key = k.clone();
            let send = Rc::new(move |s: &mut S, submit: fn(&mut Draft) -> Option<String>| {
                if let Some(text) = drafts(s).drafts.get_mut(&key).and_then(submit) {
                    outbox(s).push((key.clone(), text));
                }
            });
            let e = edit.clone();
            let changed = Rc::new(move |s: &mut S, tx: &mut r::Tx| {
                let text = e(s).text().to_owned();
                if let Some(d) = drafts(s).drafts.get_mut(&k) {
                    d.edit(text, tx.clock());
                    tx.wake_at(tx.clock() + DELAY);
                }
            });
            let (e, c) = (edit.clone(), changed.clone());
            let el = el
                .on_edit(move |s| e(s).inner_mut())
                .on_input_change(move |s: &mut S, tx| c(s, tx));
            let el = if multiline {
                // Accepted: Return in the `textarea` breaks the line.
                el.on_submit(move |s: &mut S, tx| {
                    edit(s).inner_mut().insert("\n");
                    changed(s, tx)
                })
            } else {
                let send = send.clone();
                el.on_submit(move |s: &mut S, _| send(s, Draft::submit))
            };
            // Also fires when the window deactivates (accepted `window.onblur` saves all).
            el.on_focus_lost(move |s: &mut S, _| send(s, Draft::blur))
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key;
        let focused = self.edit.focused;
        let ink = colour(q.text);
        let mut field = r::text_input(&self.edit, text_style(self.style))
            .key(key.clone())
            .w_full()
            .color(ink)
            .caret(ink, kit(t).selection());
        if !self.multiline {
            field = field.single_line();
        }
        field = field.label(
            self.label
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("Texto editável"),
        );
        if let Some(bind) = self.bind {
            field = bind(field, self.multiline);
        }
        let inner = if self.multiline {
            r::col()
                .key(format!("{key}-rows"))
                .w_full()
                .child(r::auto_grow(field, self.rows.0, self.rows.1))
        } else {
            field
        };
        let paint = if focused {
            colour(q.accent_text)
        } else {
            r::Color::TRANSPARENT
        };
        let line = r::col()
            .key(format!("{key}-field"))
            .w_full()
            .padding(tok::SPACE.xxs)
            .radius(tok::RADIUS.check)
            .fill(colour(if focused { q.card } else { q.fill }))
            .border(1., paint)
            .border_layout()
            .child(
                r::col()
                    .w_full()
                    .px(tok::SPACE.s)
                    .py(tok::SPACE.xs)
                    .child(inner),
            );
        let small = tok::Text {
            line: tok::TYPE.body.line,
            ..tok::TYPE.callout
        };
        let mut top = r::row().w_full().justify_between().center_y();
        let mut shown = self.label.is_some();
        if let Some(l) = self.label {
            top = top.child(
                r::text(l)
                    .key(format!("{key}-label"))
                    .font(text_style(small))
                    .color(colour(q.text2))
                    .a11y_hidden(),
            );
        }
        if self.pending {
            shown = true;
            top = top.child(
                r::text("Salvando…")
                    .key(format!("{key}-pending"))
                    .role("status")
                    .font(text_style(small))
                    .color(colour(q.text2))
                    .live_region(r::LiveRegion::Polite),
            );
        } else if self.error.is_none()
            && let Some((words, true)) = self.saved
        {
            shown = true;
            let green = colour(q.green_text);
            let toggle = crate::theme::spring(tok::SPRING.toggle);
            // Accepted `@keyframes show-save { from { opacity: 0; scale(.8) } }`.
            let mut show = r::Transition::scale(0.8);
            show.insertion.opacity = 0.;
            top = top.child(
                r::row()
                    .key(format!("{key}-saved"))
                    .gap(tok::SPACE.xs)
                    .center_y()
                    .live_region(r::LiveRegion::Polite)
                    .child(
                        r::icon(icons::VISTO.rune_icon(), tok::ICON.md)
                            .color(green)
                            .a11y_hidden(),
                    )
                    .child(
                        r::text(words)
                            .key(format!("{key}-saved-text"))
                            .font(text_style(tok::Text {
                                weight: 600,
                                ..small
                            }))
                            .color(green),
                    )
                    .transition(show.springs(r::SpringPair::new(toggle, toggle))),
            );
        }
        let mut out = r::col().w_full().gap(tok::SPACE.m);
        if shown {
            out = out.child(top);
        }
        out = out.child(line);
        if !self.pending
            && let Some(error) = self.error
        {
            out = out.child(
                r::text(error.clone())
                    .key(format!("{key}-error"))
                    .role("alert")
                    .label(error)
                    .font(text_style(small))
                    .color(colour(q.red_text))
                    .wrap()
                    .live_region(r::LiveRegion::Polite),
            );
            if let Some(retry) = self.retry {
                out = out.child(
                    retry(Button::row(format!("{key}-retry"), "Tentar novamente"))
                        .build(t)
                        .el,
                );
            }
        }
        Node::from_el(out)
    }
}
