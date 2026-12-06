//! Read-only code with syntax colours from the theme's accents. It never runs, parses or sends
//! the code, and it never touches the clipboard: Copy hands the text to the host.
use crate::button::Button;
use crate::theme::{colour, text_style};
use crate::{Accent, Node, Theme, Tx, icons};
use rune as r;
use rune_kit as rk;
use std::ops::Range;
use sync_labs_ui_tokens as tok;

/// shortcut: lines past this draw as a count instead of rows (no virtualization yet); move to the
/// VirtualList (ID 84) when a host needs whole long files on screen. Copy still hands the full code.
pub(crate) const MAX_LINES: usize = 1000;

/// A line state the host marks. Each one is also written, not only coloured (WCAG 1.4.1): a
/// visible `+`/`−` sign or start bar, and the word in the line's accessible label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineMark {
    Highlighted,
    Added,
    Removed,
}

impl LineMark {
    fn word(self) -> &'static str {
        match self {
            Self::Highlighted => "destacada",
            Self::Added => "adicionada",
            Self::Removed => "removida",
        }
    }
}

type CopyHook = Box<dyn FnOnce(Button, String) -> Button>;

/// A named, read-only block of code. The code, language, marks, wrap and "copied" state come
/// from the host on every build; there is no hidden state. Highlighting is Rune's built-in
/// lexer set (80 languages, in Rust, offline); an unknown or missing language stays plain.
///
/// In the tree: a `group` named by `label`, described as "language · N linhas"; one row per
/// line keyed `{key}-line-{n}` and named "Linha n[, destacada|adicionada|removida]"; the Copy
/// button `{key}-copy` (the only tab stop). Text selection across lines is Rune's own read-only
/// selection, not app state. Code draws in the app's monospace family (`AppSpec::families`).
///
/// ```
/// use sync_labs_ui_rune::{Accent, CodeBlock, LineMark, Theme};
/// struct Host { copied: Option<String> }
/// let _ = CodeBlock::new("snippet", "Exemplo", "fn main() {\n    println!(\"oi\");\n}")
///     .language(Some("rust"))
///     .line_numbers(1)
///     .line_marks(&[(2, LineMark::Added)])
///     .on_copy(|h: &mut Host, code, _| h.copied = Some(code))
///     .build(&Theme::new(false, Accent::Blue));
/// ```
pub struct CodeBlock {
    key: String,
    label: String,
    code: String,
    language: Option<String>,
    start: Option<usize>,
    marks: Vec<(usize, LineMark)>,
    wrap: bool,
    title: Option<String>,
    copied: bool,
    copy: Option<CopyHook>,
}

impl CodeBlock {
    pub fn new(key: impl Into<String>, label: impl Into<String>, code: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            code: code.into(),
            language: None,
            start: None,
            marks: Vec::new(),
            wrap: false,
            title: None,
            copied: false,
            copy: None,
        }
    }
    /// The language name or alias (`rust`, `ts`, `py`, `diff`...); `None` draws plain text.
    pub fn language(mut self, lang: Option<&str>) -> Self {
        self.language = lang.map(str::to_owned).filter(|l| !l.trim().is_empty());
        self
    }
    /// Show line numbers, the first one being `start` (0 counts as 1).
    pub fn line_numbers(mut self, start: usize) -> Self {
        self.start = Some(start.max(1));
        self
    }
    /// Marks by displayed line number (the `line_numbers` start applies, 1 without it).
    pub fn line_marks(mut self, marks: &[(usize, LineMark)]) -> Self {
        self.marks = marks.to_vec();
        self
    }
    /// Wrap long lines in the width; off (default), long lines scroll sideways.
    pub fn wrap(mut self, on: bool) -> Self {
        self.wrap = on;
        self
    }
    pub fn title(mut self, title: impl Into<String>) -> Self {
        let title = title.into();
        self.title = (!title.trim().is_empty()).then_some(title);
        self
    }
    /// Host state: the Copy action reads "Copiado" until the host clears it.
    pub fn copied(mut self, on: bool) -> Self {
        self.copied = on;
        self
    }
    /// Shows a Copy action that hands the whole code to `f`; the host writes the clipboard.
    pub fn on_copy<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.copy = Some(Box::new(move |b: Button, code: String| {
            b.on_press(move |s: &mut S, tx| f(s, code.clone(), tx))
        }));
        self
    }

    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let lines = split_lines(&self.code);
        let known = self.language.as_deref().is_some_and(rk::syntax::known);
        let shown = lines.len().min(MAX_LINES);
        let first = self.start.unwrap_or(1);
        let lang = match (&self.language, known) {
            (Some(l), true) => l.clone(),
            (Some(l), false) => format!("{l} (sem realce)"),
            (None, _) => "Texto".into(),
        };
        let description = if lines.is_empty() {
            format!("{lang} · vazio")
        } else if lines.len() == 1 {
            format!("{lang} · 1 linha")
        } else {
            format!("{lang} · {} linhas", lines.len())
        };

        let mut root = r::col()
            .key(self.key.clone())
            .role("group")
            .label(self.label.clone())
            .description(description)
            .w_full()
            .min_w(0.)
            .fill(colour(q.card))
            .border(1., colour(q.sep))
            // No clip: it would cut the Copy button's focus ring at the corner.
            .radius(tok::RADIUS.field);

        if self.title.is_some() || self.language.is_some() || self.copy.is_some() {
            let mut head = r::row()
                .w_full()
                .min_w(0.)
                .gap(tok::SPACE.s)
                .center_y()
                .pl(tok::SPACE.m)
                .pr(tok::SPACE.s)
                .py(tok::SPACE.xs)
                .border_sides([0., 0., 1., 0.], colour(q.sep));
            if let Some(title) = &self.title {
                head = head.child(
                    r::text(title.clone())
                        .font(text_style(tok::TYPE.callout_strong))
                        .color(colour(q.text))
                        .truncate()
                        .a11y_hidden(),
                );
            }
            if let Some(l) = &self.language {
                head = head.child(
                    r::text(l.clone())
                        .font(text_style(tok::TYPE.caption))
                        .color(colour(q.text2))
                        .truncate()
                        .a11y_hidden(),
                );
            }
            head = head.child(r::spacer());
            if let Some(hook) = self.copy {
                // shortcut: text action until the shared `Ic::Copy`/`Ic::Check` icons land (icones-base).
                let mut b = Button::row(
                    format!("{}-copy", self.key),
                    if self.copied { "Copiado" } else { "Copiar" },
                )
                .fit_row(true)
                .disabled(lines.is_empty());
                if self.copied {
                    b = b.leading_icon(&icons::VISTO);
                }
                head = head.child(
                    r::row()
                        .live_region(r::LiveRegion::Polite)
                        .child(hook(b, self.code.clone()).build(t).el),
                );
            } else {
                head = head.child(r::row().min_h(tok::SIZE.round_button));
            }
            root = root.child(head);
        }

        if lines.is_empty() {
            return Node::from_el(
                root.child(
                    r::text("Sem código")
                        .font(text_style(tok::TYPE.callout))
                        .color(colour(q.text2))
                        .px(tok::SPACE.m)
                        .py(tok::SPACE.s),
                ),
            );
        }

        let lang = if known {
            self.language.as_deref()
        } else {
            None
        };
        let highlights = rk::syntax::highlight(lang, &self.code);
        let digits = (first + shown - 1).to_string().len() as f32;
        let has_sign = self
            .marks
            .iter()
            .any(|(_, m)| matches!(m, LineMark::Added | LineMark::Removed));
        let font = code_font();
        let mut next = 0;
        let mut rows = Vec::with_capacity(shown);
        for (i, range) in lines.iter().take(shown).enumerate() {
            let n = first + i;
            let mark = self
                .marks
                .iter()
                .rev()
                .find(|(m, _)| *m == n)
                .map(|(_, m)| *m);
            let spans = line_spans(t, &highlights, range.clone(), &mut next);
            let mut row = r::row()
                .key(format!("{}-line-{n}", self.key))
                .label(match mark {
                    Some(m) => format!("Linha {n}, {}", m.word()),
                    None => format!("Linha {n}"),
                })
                .w_full()
                .min_w(0.)
                .px(tok::SPACE.m)
                .gap(tok::SPACE.s);
            row = match mark {
                Some(LineMark::Highlighted) => row
                    .fill(colour(q.selected))
                    .border_sides([0., 0., 0., 2.], colour(q.accent_text)),
                Some(LineMark::Added) => row.fill(colour(tint(q.live))),
                Some(LineMark::Removed) => row.fill(colour(tint(q.red))),
                None => row,
            };
            if self.start.is_some() {
                row = row.child(
                    r::row()
                        .w(digits * 8.)
                        .min_w(digits * 8.)
                        .justify_end()
                        .child(
                            r::text(n.to_string())
                                .font(font)
                                .color(colour(q.text2))
                                .a11y_hidden(),
                        ),
                );
            }
            if has_sign {
                let (sign, ink) = match mark {
                    Some(LineMark::Added) => ("+", q.green_text),
                    Some(LineMark::Removed) => ("−", q.red_text),
                    _ => ("", q.text2),
                };
                row = row.child(
                    r::row()
                        .w(10.)
                        .min_w(10.)
                        .child(r::text(sign).font(font).color(colour(ink)).a11y_hidden()),
                );
            }
            let mut code = r::text(self.code[range.clone()].to_owned())
                .font(font)
                .color(colour(q.text))
                .spans(spans)
                .selectable(true);
            if self.wrap {
                code = code.wrap_anywhere().grow(1.).shrink().min_w(0.);
            }
            rows.push(row.child(code));
        }
        let mut body = r::col()
            .w_full()
            .py(tok::SPACE.s)
            .selection_group(true)
            .children(rows);
        if !self.wrap {
            body = r::col()
                .w_full()
                .min_w(0.)
                .scroll_x()
                .scroll_edge_fade(tok::SPACE.m)
                .child(body);
        }
        root = root.child(body);
        if lines.len() > shown {
            root = root.child(
                r::text(format!("{} linhas não exibidas", lines.len() - shown))
                    .key(format!("{}-more", self.key))
                    .font(text_style(tok::TYPE.callout))
                    .color(colour(q.text2))
                    .px(tok::SPACE.m)
                    .pb(tok::SPACE.s),
            );
        }
        Node::from_el(root)
    }
}

fn code_font() -> r::TextStyle {
    text_style(tok::Text {
        size: 13.,
        weight: 400,
        line: 20.,
        tracking: 0.,
        tnum: false,
    })
    .mono()
}

/// Diff line wash: the status colour at ~8% over the code surface. Stronger washes (the kit's
/// 12-14%) drop the green/red/ember inks below 4.5:1 on light themes (measured in the tests).
pub(crate) fn tint(c: tok::Rgba) -> tok::Rgba {
    tok::Rgba(c.0, c.1, c.2, 20)
}

/// Byte ranges of each line, without the newline (or a CRLF's carriage return). A final newline
/// does not open an empty last line; empty code has no lines.
pub(crate) fn split_lines(code: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut start = 0;
    for (i, b) in code.bytes().enumerate() {
        if b == b'\n' {
            let end = if i > start && code.as_bytes()[i - 1] == b'\r' {
                i - 1
            } else {
                i
            };
            out.push(start..end);
            start = i + 1;
        }
    }
    if start < code.len() {
        out.push(start..code.len());
    }
    out
}

/// The theme colour of a token kind: the base's accent text colours (fixed per kind, whatever
/// accent the app picked) and its text greys, so every preset and mode keeps its contrast.
pub(crate) fn syntax_ink(t: &Theme, kind: rk::syntax::Syntax) -> tok::Rgba {
    let q = t.tone();
    let accent = |a: Accent| t.with_accent(a).tone().accent_text;
    match kind {
        rk::syntax::Syntax::Keyword
        | rk::syntax::Syntax::Heading
        | rk::syntax::Syntax::Attribute => accent(Accent::Indigo),
        rk::syntax::Syntax::String | rk::syntax::Syntax::Regex => accent(Accent::Forest),
        rk::syntax::Syntax::Number => accent(Accent::Ember),
        rk::syntax::Syntax::Type | rk::syntax::Syntax::Function | rk::syntax::Syntax::Link => {
            accent(Accent::Blue)
        }
        rk::syntax::Syntax::Comment | rk::syntax::Syntax::Punctuation => q.text2,
        rk::syntax::Syntax::Inserted => q.green_text,
        rk::syntax::Syntax::Deleted => q.red_text,
        _ => q.text,
    }
}

/// Colour spans for one line, clipped from the whole code's highlights. `next` walks forward
/// across lines so a block comment spanning lines colours each of them.
pub(crate) fn line_spans(
    t: &Theme,
    highlights: &[rk::syntax::Highlight],
    line: Range<usize>,
    next: &mut usize,
) -> Vec<r::Span> {
    while *next < highlights.len() && highlights[*next].0.end <= line.start {
        *next += 1;
    }
    let mut out = Vec::new();
    for (range, paint) in highlights[*next..].iter() {
        if range.start >= line.end {
            break;
        }
        let (a, b) = (range.start.max(line.start), range.end.min(line.end));
        if a >= b {
            continue;
        }
        let mut sp = r::Span::new(a - line.start, b - line.start);
        sp.color = Some(match paint {
            rk::syntax::Paint::Kind(k) => colour(syntax_ink(t, *k)),
            rk::syntax::Paint::Color(c) => *c,
        });
        out.push(sp);
    }
    out
}
