//! Read-only code with syntax colours from the theme's accents. It never runs, parses or sends
//! the code, and it never touches the clipboard: Copy hands the text to the host.
use crate::button::{Button, ring};
use crate::icons::{IconRole, IconState, role_for};
use crate::theme::{colour, text_style};
use crate::{Accent, Ic, Node, Theme, Tx};
use rune as r;
use rune_kit as rk;
use std::{
    borrow::Cow,
    cell::Cell,
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    ops::Range,
    rc::Rc,
};
use sync_labs_ui_tokens as tok;

/// Documents above this line count use a bounded virtual viewport.
pub(crate) const MAX_LINES: usize = 1000;
const VIRTUAL_VIEWPORT_HEIGHT: f32 = 320.;
/// shortcut: a line draws at most this many columns, then a visible count of the characters cut
/// (a 1 MiB line took 7 to 9 s to lay out whole); raise it or virtualize columns when a host
/// needs whole minified lines on screen. Copy still hands the full code.
pub(crate) const MAX_LINE_CHARS: usize = 1000;
/// A tab draws up to the next multiple of this many columns (the library has no tab token).
pub(crate) const TAB_WIDTH: usize = 4;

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
/// mounted line keyed `{key}-line-{n}` and named "Linha n[, destacada|adicionada|removida]"; the Copy
/// icon button `{key}-copy`, named "Copiar", then "Copiado" with a check.
/// Text selection across lines is Rune's own read-only selection, not app state; Ctrl+C copies
/// what is drawn (blank lines kept between selected text, tabs as spaces, a cut line cut),
/// Copy the original code. Documents above 1000 lines use a 320-point virtual viewport, with
/// all logical rows reachable and selection copied across virtual windows. The viewport is a
/// keyboard stop; arrows, Page Up/Down and Home/End scroll it without changing host data.
/// Code draws in `FONT.mono` (JetBrains Mono, embedded in `FONTS`): pass
/// `families: (FONT.family, FONT.mono)` to the app. Tabs draw to 4-column stops; a
/// line past 1000 columns draws cut, ending in the text `{key}-line-{n}-cut`
/// ("… N caracteres omitidos").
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
    /// Displayed numbering continues arithmetically beyond `usize::MAX`; marks address only
    /// line numbers representable by their `usize` argument.
    pub fn line_numbers(mut self, start: usize) -> Self {
        self.start = Some(start.max(1));
        self
    }
    /// Marks by displayed line number (the `line_numbers` start applies, 1 without it).
    pub fn line_marks(mut self, marks: &[(usize, LineMark)]) -> Self {
        self.marks = marks.to_vec();
        self
    }
    /// Wrap long lines in the width; off (default), long lines scroll sideways with the wheel or
    /// trackpad. Virtual documents also support keyboard scrolling. For shorter documents,
    /// use `wrap(true)` when keyboard users must read a long line without pointer scrolling.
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
        let shown = lines.len();
        let first = self.start.unwrap_or(1);
        let lang = match (&self.language, known) {
            (Some(l), true) => l.clone(),
            (Some(l), false) => format!("{l} (sem realce)"),
            (None, _) => "Texto".into(),
        };
        let description = if lines.is_empty() {
            format!("{lang} · vazio")
        } else {
            format!("{lang} · {}", count(lines.len(), "linha", "linhas"))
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
                let state = if self.copied {
                    IconState::Active
                } else {
                    IconState::Rest
                };
                let b = Button::icon(
                    format!("{}-copy", self.key),
                    copy_icon(self.copied).icon(),
                    if self.copied { "Copiado" } else { "Copiar" },
                )
                .ink(role_for(state, IconRole::Text).color(q))
                .disabled(lines.is_empty());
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
        // What each shown line draws, highlighted as one text so multi-line tokens keep colour.
        let mut display = String::new();
        let mut drawn = Vec::with_capacity(shown);
        for range in &lines {
            let start = display.len();
            let cut = push_display(&mut display, &self.code[range.clone()]);
            drawn.push((start..display.len(), cut));
            display.push('\n');
        }
        let highlights = rk::syntax::highlight(lang, &display);
        let digits = (first as u128 + shown as u128 - 1).to_string().len() as f32;
        let has_sign = self
            .marks
            .iter()
            .any(|(_, m)| matches!(m, LineMark::Added | LineMark::Removed));
        let font = code_font();
        let mut next = 0;
        let spans: Vec<_> = drawn
            .iter()
            .map(|(range, _)| line_spans(t, &highlights, range.clone(), &mut next))
            .collect();
        // Compute each following run of blank rows once, including for virtual windows.
        let mut blanks_after = vec![0; shown];
        let mut blank_run = 0;
        for (i, (range, _)) in drawn.iter().enumerate().rev() {
            blanks_after[i] = blank_run;
            blank_run = if range.is_empty() { blank_run + 1 } else { 0 };
        }
        let marks: std::collections::HashMap<_, _> = self.marks.into_iter().collect();
        let key = self.key;
        let wrap = self.wrap;
        let show_numbers = self.start.is_some();
        let display = Rc::new(display);
        let drawn = Rc::new(drawn);
        let row_display = display.clone();
        let row_drawn = drawn.clone();
        let row_key = key.clone();
        let render_row = move |i: usize| {
            let (range, cut) = &row_drawn[i];
            let n = first as u128 + i as u128;
            let mark = usize::try_from(n).ok().and_then(|n| marks.get(&n).copied());
            let spans = spans[i].clone();
            let mut row = r::row()
                .key(format!("{}-line-{n}", row_key))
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
            if show_numbers {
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
            let mut code = r::text(row_display[range.clone()].to_owned())
                .font(font)
                .color(colour(q.text))
                .spans(spans);
            if !range.is_empty() {
                // An empty text copies as nothing and eats a blank line's newline: blank lines
                // after this one are copied as extra breaks instead.
                let blank = blanks_after[i];
                code = code
                    .selectable(true)
                    .copy_breaks(1, u8::try_from(blank + 1).unwrap_or(u8::MAX));
            }
            if wrap {
                code = code.wrap_anywhere().grow(1.).shrink().min_w(0.);
            }
            row = row.child(code);
            if *cut > 0 {
                let mut more = r::text(format!(
                    "… {}",
                    count(*cut, "caractere omitido", "caracteres omitidos")
                ))
                .key(format!("{}-line-{n}-cut", row_key))
                .font(font)
                .color(colour(q.text2));
                if wrap {
                    more = more.wrap_anywhere().shrink().min_w(0.);
                }
                row = row.child(more);
            }
            row
        };
        let body = r::col().w_full().py(tok::SPACE.s).selection_group(true);
        if shown > MAX_LINES {
            let mut revision = DefaultHasher::new();
            self.code.hash(&mut revision);
            first.hash(&mut revision);
            let row_key = key.clone();
            let rows = body
                .key(format!("{key}-rows"))
                .growth(r::GrowthSpec::default())
                .virtual_rows_erased(
                    shown,
                    20.,
                    move |_, i| Cow::Owned(format!("{row_key}-line-{}", first as u128 + i as u128)),
                    move |_, i| render_row(i),
                )
                .virtual_overscan(0.75, 0.5)
                .virtual_document_copy(revision.finish(), move |selection| {
                    let start = selection.start();
                    let end = selection.end();
                    let a = &drawn.get(start.row_index())?.0;
                    let b = &drawn.get(end.row_index())?.0;
                    if start.byte_offset() > a.len() || end.byte_offset() > b.len() {
                        return None;
                    }
                    display
                        .get(a.start + start.byte_offset()..b.start + end.byte_offset())
                        .map(str::to_owned)
                });
            let scroll_key = format!("{key}-scroll");
            let position = Rc::new(Cell::new(r::ScrollPos::default()));
            let observed = position.clone();
            let viewport = ring(
                r::col()
                    .key(scroll_key.clone())
                    .w_full()
                    .min_w(0.)
                    .h(VIRTUAL_VIEWPORT_HEIGHT)
                    .role("group")
                    .label("C\u{f3}digo rol\u{e1}vel")
                    .description("Use as setas, Page Up, Page Down, Home e End para rolar")
                    .focusable(true)
                    .on_scroll_offset(move |at| observed.set(at))
                    .on_key_any(move |event, tx| {
                        if event.mods.ctrl || event.mods.cmd || event.mods.shift || event.mods.alt {
                            return false;
                        }
                        let at = position.get();
                        let [mut x, mut y] = at.offset;
                        match event.key {
                            r::Key::Left if !wrap => x -= 40.,
                            r::Key::Right if !wrap => x += 40.,
                            r::Key::Up => y -= 20.,
                            r::Key::Down => y += 20.,
                            r::Key::PageUp => y -= at.viewport[1],
                            r::Key::PageDown => y += at.viewport[1],
                            r::Key::Home => y = 0.,
                            r::Key::End => y = at.max[1],
                            _ => return false,
                        }
                        tx.scroll_to_instant(
                            &scroll_key,
                            x.clamp(0., at.max[0]),
                            y.clamp(0., at.max[1]),
                        );
                        true
                    }),
                t,
                -2.,
            );
            root = root.child(if wrap {
                viewport
                    .scroll(r::ScrollSpec {
                        stick_bottom: false,
                    })
                    .child(rows)
            } else {
                viewport
                    .scroll_xy()
                    .scroll_edge_fade(tok::SPACE.m)
                    .child(rows)
            });
        } else {
            let body = body.children((0..shown).map(render_row));
            root = root.child(if wrap {
                body
            } else {
                r::col()
                    .w_full()
                    .min_w(0.)
                    .scroll_x()
                    .scroll_edge_fade(tok::SPACE.m)
                    .child(body)
            });
        }
        Node::from_el(root)
    }
}

/// "1 linha" or "N linhas".
fn count(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

/// The Copy action's icon: copy, then a check once the host says it copied.
pub(crate) fn copy_icon(copied: bool) -> Ic {
    if copied { Ic::Check } else { Ic::Copy }
}

/// Appends what `line` draws: tabs to the next [`TAB_WIDTH`] stop, at most [`MAX_LINE_CHARS`]
/// columns. Returns how many characters of `line` were left out.
pub(crate) fn push_display(out: &mut String, line: &str) -> usize {
    let mut col = 0;
    for (i, c) in line.char_indices() {
        if col >= MAX_LINE_CHARS {
            return line[i..].chars().count();
        }
        if c == '\t' {
            let n = TAB_WIDTH - col % TAB_WIDTH;
            out.extend(std::iter::repeat_n(' ', n));
            col += n;
        } else {
            out.push(c);
            col += 1;
        }
    }
    0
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

/// Syntax inks of the Primer presets, `[preset][dark][keyword, string, number, type, inserted,
/// deleted]`, in `Preset::ALL` order. They are `prettylights.syntax.*` (keyword, string, constant,
/// entity, markup-inserted-text, markup-deleted-text) from @primer/primitives 11.10.0 (MIT, the
/// same source as the presets); the light Dimmed pair is the Default one, as in the presets, and the
/// light ProtanDeutan keyword is the high-contrast token (the plain one is 4.42:1 on a selected line).
/// Presets ignore the accent, so these keep the categories apart; each passes 4.5:1 on the code
/// surface and on every line wash (tests).
const PRESET_SYNTAX: [[[u32; 6]; 2]; 8] = [
    // Default
    [
        [0xcf222e, 0x0a3069, 0x0550ae, 0x6639ba, 0x116329, 0x82071e],
        [0xff7b72, 0xa5d6ff, 0x79c0ff, 0xd2a8ff, 0xaff5b4, 0xffdcd7],
    ],
    // HighContrast
    [
        [0xa0111f, 0x032563, 0x023b95, 0x512598, 0x024c1a, 0x6e011a],
        [0xff9492, 0xaddcff, 0x91cbff, 0xdbb7ff, 0xacf7b6, 0xffdedb],
    ],
    // ProtanDeutan
    [
        [0x873800, 0x0a3069, 0x0550ae, 0x6639ba, 0x0550ae, 0x762c00],
        [0xf0883e, 0xa5d6ff, 0x79c0ff, 0xd2a8ff, 0xcae8ff, 0xffdfb6],
    ],
    // ProtanDeutanHighContrast
    [
        [0x873800, 0x032563, 0x023b95, 0x512598, 0x023b95, 0x5b2300],
        [0xfe9a2d, 0xaddcff, 0x91cbff, 0xdbb7ff, 0xcaeaff, 0xffe1b4],
    ],
    // Tritan
    [
        [0xcf222e, 0x0a3069, 0x0550ae, 0x6639ba, 0x0550ae, 0x82071e],
        [0xff7b72, 0xa5d6ff, 0x79c0ff, 0xd2a8ff, 0xcae8ff, 0xffdcd7],
    ],
    // TritanHighContrast
    [
        [0xa0111f, 0x032563, 0x023b95, 0x512598, 0x023b95, 0x6e011a],
        [0xff9492, 0xaddcff, 0x91cbff, 0xdbb7ff, 0xcaeaff, 0xffdedb],
    ],
    // Dimmed
    [
        [0xcf222e, 0x0a3069, 0x0550ae, 0x6639ba, 0x116329, 0x82071e],
        [0xf47067, 0x96d0ff, 0x6cb6ff, 0xdcbdfb, 0xb4f1b4, 0xffd8d3],
    ],
    // DimmedHighContrast
    [
        [0xa0111f, 0x032563, 0x023b95, 0x512598, 0x024c1a, 0x6e011a],
        [0xf47067, 0x96d0ff, 0x6cb6ff, 0xdcbdfb, 0xb4f1b4, 0xffd8d3],
    ],
];

fn rgb(v: u32) -> tok::Rgba {
    tok::Rgba((v >> 16) as u8, (v >> 8) as u8, v as u8, 255)
}

/// The theme colour of a token kind. Presets use their Primer syntax inks; the library's own
/// bases use the accent text colours (fixed per kind, whatever accent the app picked) and their
/// text greys, so every theme and mode keeps its contrast.
pub(crate) fn syntax_ink(t: &Theme, kind: rk::syntax::Syntax) -> tok::Rgba {
    use rk::syntax::Syntax as S;
    let q = t.tone();
    let preset = match t.color_theme() {
        crate::ColorTheme::Preset(p) => Some(&PRESET_SYNTAX[p as usize][t.dark() as usize]),
        _ => None,
    };
    let accent = |a: Accent| t.with_accent(a).tone().accent_text;
    let pick = |i: usize, a: Accent| preset.map_or_else(|| accent(a), |p| rgb(p[i]));
    match kind {
        S::Keyword | S::Heading | S::Attribute => pick(0, Accent::Indigo),
        S::String | S::Regex => pick(1, Accent::Forest),
        S::Number => pick(2, Accent::Ember),
        S::Type | S::Function | S::Link => pick(3, Accent::Blue),
        S::Comment | S::Punctuation => q.text2,
        S::Inserted => preset.map_or(q.green_text, |p| rgb(p[4])),
        S::Deleted => preset.map_or(q.red_text, |p| rgb(p[5])),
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
            // A lexer's fixed colour would escape the theme: draw it as plain text.
            rk::syntax::Paint::Color(_) => colour(t.tone().text),
        });
        out.push(sp);
    }
    out
}
