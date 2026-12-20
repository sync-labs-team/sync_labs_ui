use crate::code_block::{
    MAX_LINE_CHARS, MAX_LINES, copy_icon, line_spans, split_lines, syntax_ink, tint,
};
use crate::testing::{Harness, Key};
use crate::{Accent, CodeBlock, Ctx, Ic, LineMark, Node, Theme, col};
use rune_kit::syntax::{self, Syntax};
use sync_labs_ui_tokens::Rgba;

const RUST: &str = "fn main() {\n    let total = 42; // soma\n    println!(\"ok {total}\");\n}\n";

struct State {
    code: String,
    lang: Option<&'static str>,
    wrap: bool,
    copied: bool,
    got: Vec<String>,
}

fn state(code: &str, lang: Option<&'static str>) -> State {
    State {
        code: code.into(),
        lang,
        wrap: false,
        copied: false,
        got: vec![],
    }
}

fn view(s: &State, cx: &Ctx) -> Node {
    let t = Theme::new(cx.system_dark, Accent::Blue);
    col().w_full().pad(8.).child(
        CodeBlock::new("code", "Exemplo", s.code.clone())
            .title("main.rs")
            .language(s.lang)
            .line_numbers(10)
            .line_marks(&[
                (10, LineMark::Highlighted),
                (11, LineMark::Added),
                (12, LineMark::Removed),
            ])
            .wrap(s.wrap)
            .copied(s.copied)
            .on_copy(|s: &mut State, code, _| {
                s.got.push(code);
                s.copied = true;
            })
            .build(&t),
    )
}

#[test]
fn code_block_tree_names_language_lines_and_marks_in_words() {
    for (w, dark) in [(360., false), (1280., true)] {
        let h = Harness::new(state(RUST, Some("rust")), view, (w, 800.), dark);
        let root = h.inspect("code").unwrap();
        assert_eq!(
            (root.role, root.label.as_deref()),
            ("group", Some("Exemplo"))
        );
        assert_eq!(root.description.as_deref(), Some("rust · 4 linhas"));
        assert!(!root.focusable, "the block itself is not a tab stop");
        for (key, label) in [
            ("code-line-10", "Linha 10, destacada"),
            ("code-line-11", "Linha 11, adicionada"),
            ("code-line-12", "Linha 12, removida"),
            ("code-line-13", "Linha 13"),
        ] {
            assert_eq!(h.find(key).unwrap().label, label);
        }
        assert!(
            h.find("code-line-14").is_none(),
            "a final newline opens no line"
        );
        assert!(h.inspect_text("    let total = 42; // soma").is_some());
        assert!(h.inspect_text("+").is_some() && h.inspect_text("−").is_some());
        let copy = h.find("code-copy").unwrap();
        assert_eq!(
            (copy.role.as_str(), copy.label.as_str()),
            ("button", "Copiar")
        );
    }
}

#[test]
fn copy_hands_the_whole_code_to_the_host_by_press_and_keyboard() {
    let mut h = Harness::new(state(RUST, Some("rust")), view, (800., 600.), false);
    h.press("code-copy");
    assert_eq!(h.state().got, vec![RUST.to_owned()]);
    assert_eq!(h.find("code-copy").unwrap().label, "Copiado");
    h.update(|s, _| s.copied = false);
    h.frame(0.);
    h.key(Key::Tab);
    h.frame(0.);
    assert!(
        h.find("code-copy").unwrap().focused,
        "Copy is the only tab stop"
    );
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().got.len(), 2);
}

#[test]
fn empty_code_says_so_and_disables_copy() {
    let mut h = Harness::new(state("", Some("rust")), view, (360., 600.), false);
    assert_eq!(
        h.inspect("code").unwrap().description.as_deref(),
        Some("rust · vazio")
    );
    assert!(h.inspect_text("Sem código").is_some());
    h.press("code-copy");
    assert!(h.state().got.is_empty());
}

#[test]
fn unknown_or_missing_language_stays_plain() {
    let h = Harness::new(state("x = 1", Some("brainfuck")), view, (360., 600.), false);
    assert_eq!(
        h.inspect("code").unwrap().description.as_deref(),
        Some("brainfuck (sem realce) · 1 linha")
    );
    let h = Harness::new(state("x = 1", None), view, (360., 600.), false);
    assert_eq!(
        h.inspect("code").unwrap().description.as_deref(),
        Some("Texto · 1 linha")
    );
}

#[test]
fn rust_tokens_take_accent_inks_and_a_block_comment_colours_every_line() {
    let t = Theme::new(false, Accent::Ember);
    let code = "fn a() {}\n/* um\ndois */ 7";
    let hl = syntax::highlight(Some("rust"), code);
    let lines = split_lines(code);
    let mut next = 0;
    let per: Vec<_> = lines
        .iter()
        .map(|l| line_spans(&t, &hl, l.clone(), &mut next))
        .collect();
    let ink = |k| Some(crate::theme::colour(syntax_ink(&t, k)));
    // `fn` is a keyword: indigo whatever accent the app picked.
    assert!(
        per[0]
            .iter()
            .any(|s| s.start == 0 && s.end >= 2 && s.color == ink(Syntax::Keyword))
    );
    assert!(
        per[1]
            .iter()
            .any(|s| s.start == 0 && s.color == ink(Syntax::Comment))
    );
    assert!(
        per[2]
            .iter()
            .any(|s| s.start == 0 && s.color == ink(Syntax::Comment))
    );
    assert!(per[2].iter().any(|s| s.color == ink(Syntax::Number)));
    assert!(syntax::highlight(Some("brainfuck"), code).is_empty());
    assert_eq!(
        syntax_ink(&t, Syntax::Keyword),
        t.with_accent(Accent::Indigo).tone().accent_text
    );
}

#[test]
fn split_lines_handles_crlf_trailing_newline_and_empty() {
    assert!(split_lines("").is_empty());
    assert_eq!(split_lines("a\r\nb\n"), vec![0..1, 3..4]);
    assert_eq!(split_lines("a\n\nb"), vec![0..1, 2..2, 3..4]);
}

fn lin(c: u8) -> f64 {
    let c = f64::from(c) / 255.;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}
fn lum(c: [u8; 3]) -> f64 {
    0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])
}
fn over(fg: Rgba, bg: [u8; 3]) -> [u8; 3] {
    let a = f64::from(fg.3) / 255.;
    let m = |f: u8, b: u8| (f64::from(f) * a + f64::from(b) * (1. - a)).round() as u8;
    [m(fg.0, bg[0]), m(fg.1, bg[1]), m(fg.2, bg[2])]
}

#[test]
fn syntax_inks_keep_aa_contrast_on_every_line_wash_in_every_theme() {
    let kinds = [
        Syntax::Keyword,
        Syntax::String,
        Syntax::Number,
        Syntax::Comment,
        Syntax::Type,
        Syntax::Function,
        Syntax::Property,
        Syntax::Punctuation,
        Syntax::Inserted,
        Syntax::Deleted,
        Syntax::Parameter,
        Syntax::Heading,
        Syntax::Link,
        Syntax::Operator,
        Syntax::Regex,
        Syntax::Attribute,
        Syntax::Variable,
    ];
    let mut worst = f64::MAX;
    for t in Theme::ALL {
        let q = t.tone();
        let tile = [q.card.0, q.card.1, q.card.2];
        let washes = [
            tile,
            over(q.selected, tile),
            over(tint(q.live), tile),
            over(tint(q.red), tile),
        ];
        for (wash, bg) in washes.into_iter().enumerate() {
            for k in kinds {
                let ink = syntax_ink(&t, k);
                let fg = over(ink, bg);
                let (a, b) = (lum(fg), lum(bg));
                let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                worst = worst.min(ratio);
                assert!(ratio >= 4.5, "{t:?} {k:?} wash {wash} {ratio:.2}");
            }
        }
    }
    eprintln!("worst syntax contrast {worst:.2}");
}

#[test]
fn syntax_categories_stay_distinct_in_every_theme() {
    let cats = [
        Syntax::Keyword,
        Syntax::String,
        Syntax::Number,
        Syntax::Type,
    ];
    for t in Theme::ALL {
        let inks: Vec<_> = cats.iter().map(|k| syntax_ink(&t, *k)).collect();
        for (i, a) in inks.iter().enumerate() {
            for (j, b) in inks.iter().enumerate().skip(i + 1) {
                assert_ne!(
                    a, b,
                    "{t:?} {:?} and {:?} share one colour",
                    cats[i], cats[j]
                );
            }
        }
        assert_ne!(
            syntax_ink(&t, Syntax::Inserted),
            syntax_ink(&t, Syntax::Deleted),
            "{t:?}"
        );
    }
}

#[test]
fn long_lines_scroll_sideways_or_wrap_inside_the_width() {
    let long = format!("let s = \"{}\";", "x".repeat(300));
    let mut h = Harness::new(state(&long, Some("rust")), view, (360., 600.), false);
    let block = h.find("code").unwrap().rect;
    assert!(block.w <= 360.);
    let line = h.find("code-line-10").unwrap().rect;
    assert!(
        line.w > block.w,
        "unwrapped line is wider than the viewport: {line:?}"
    );
    h.update(|s, _| s.wrap = true);
    h.frame(0.);
    let line = h.find("code-line-10").unwrap().rect;
    assert!(
        line.w <= block.w + 0.5 && line.h > 40.,
        "wrapped line stays inside: {line:?}"
    );
}

#[test]
fn virtual_code_block_reaches_last_line_and_copy_keeps_everything() {
    let count = MAX_LINES + 5;
    let mut lines: Vec<_> = (0..count).map(|i| format!("l{i}")).collect();
    lines[count - 1] = "last ".repeat(80);
    let code = lines.join("\n");
    let mut h = Harness::new(state(&code, None), view, (360., 800.), false);
    let last = format!("code-line-{}", 9 + count);
    assert!(h.find("code-line-10").is_some());
    assert!(
        h.find(&last).is_none(),
        "last row should not be mounted eagerly"
    );
    assert!(
        h.all()
            .iter()
            .filter(|n| n.key.starts_with("code-line-"))
            .count()
            < 100
    );
    h.wheel("code-scroll", -100_000.);
    for _ in 0..40 {
        h.frame(1. / 60.);
    }
    let viewport = h.find("code-scroll").unwrap().rect;
    let row = h.find(&last).unwrap().rect;
    assert!(row.y >= viewport.y && row.y + row.h <= viewport.y + viewport.h + 1.);
    assert!(h.find("code-line-10").is_none());
    assert!(
        h.all()
            .iter()
            .filter(|n| n.key.starts_with("code-line-"))
            .count()
            < 100
    );
    let before = h.inspect_text(&lines[count - 1]).unwrap().rect[0];
    h.wheel_at(viewport.x + 60., viewport.y + 100., -300., 0.);
    for _ in 0..40 {
        h.frame(1. / 60.);
    }
    let after = h.inspect_text(&lines[count - 1]).unwrap().rect[0];
    assert!(
        after < before - 100.,
        "horizontal scroll: {before} -> {after}"
    );
    h.press("code-copy");
    assert_eq!(h.state().got[0], code);

    h.update(|s, _| s.wrap = true);
    h.frame(0.);
    h.wheel("code-scroll", -100_000.);
    for _ in 0..40 {
        h.frame(1. / 60.);
    }
    let row = h.find(&last).unwrap().rect;
    let viewport = h.find("code-scroll").unwrap().rect;
    assert!(row.w <= viewport.w + 1. && row.h > 40.);
}

#[test]
fn virtual_code_block_select_all_copies_across_unmounted_utf8_rows() {
    let count = MAX_LINES + 20;
    let code = (0..count)
        .map(|i| {
            if i % 7 == 3 {
                String::new()
            } else {
                format!("linha-{i} \u{e9}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let mut h = plain(&code);
    let clipboard = h.memory_clipboard();
    let first = h.inspect_text("linha-0 \u{e9}").unwrap().rect;
    h.press_at(first[0] + 2., first[1] + first[3] / 2.);
    assert!(h.find(&format!("code-line-{}", 9 + count)).is_none());
    h.key(Key::Ctrl('a'));
    h.frame(0.);
    h.key(Key::Ctrl('c'));
    h.frame(0.);
    assert_eq!(
        clipboard.text().as_deref().map(String::as_str),
        Some(code.as_str())
    );
    assert!(
        h.all()
            .iter()
            .filter(|n| n.key.starts_with("code-line-"))
            .count()
            < 100
    );
}

fn plain(code: &str) -> Harness<State> {
    Harness::new(state(code, None), view, (800., 600.), false)
}

fn text_width(h: &Harness<State>, text: &str) -> f32 {
    h.inspect_text(text)
        .and_then(|e| e.text_size)
        .unwrap_or_else(|| panic!("no drawn text {text:?}"))[0]
}

#[test]
fn a_huge_line_draws_a_cut_with_a_visible_count_and_copy_keeps_it_whole() {
    let line = "x".repeat(1 << 20);
    let mut h = plain(&line);
    assert!(
        h.inspect_text(&"x".repeat(MAX_LINE_CHARS)).is_some(),
        "the line draws its first {MAX_LINE_CHARS} characters"
    );
    let omitted = (1 << 20) - MAX_LINE_CHARS;
    assert!(
        h.inspect_text(&format!("… {omitted} caracteres omitidos"))
            .is_some()
    );
    h.press("code-copy");
    assert_eq!(h.state().got[0], line, "Copy hands the original line");
}

#[test]
fn hidden_character_count_says_one_in_the_singular() {
    let h = plain(&format!("{}y", "x".repeat(MAX_LINE_CHARS)));
    assert!(h.inspect_text("… 1 caractere omitido").is_some());
}

#[test]
fn ctrl_c_across_lines_keeps_the_blank_lines_between_them() {
    let code = "a\n\n\nb\nc";
    let mut h = plain(code);
    let board = h.memory_clipboard();
    let a = h.inspect_text("a").unwrap().rect;
    let c = h.inspect_text("c").unwrap().rect;
    h.pointer_down(a[0] + 0.5, a[1] + a[3] / 2.);
    h.pointer_move(c[0] + c[2] + 2., c[1] + c[3] / 2.);
    h.pointer_up(c[0] + c[2] + 2., c[1] + c[3] / 2.);
    h.frame(0.);
    h.key(Key::Ctrl('c'));
    h.frame(0.);
    assert_eq!(board.text().as_deref().map(String::as_str), Some(code));
}

#[test]
fn tabs_draw_to_four_column_stops_and_copy_keeps_them() {
    let code = "\tx\na\tb\nabcd\te\nab  c";
    let mut h = plain(code);
    for shown in ["    x", "a   b", "abcd    e"] {
        assert!(h.inspect_text(shown).is_some(), "{shown:?}");
    }
    // Same column count, same width: the tab stops line up with spaces.
    let w = text_width(&h, "    x");
    assert!((w - text_width(&h, "a   b")).abs() < 0.5);
    assert!((w - text_width(&h, "ab  c")).abs() < 0.5);
    h.press("code-copy");
    assert_eq!(h.state().got[0], code);
}

#[test]
fn code_draws_in_the_embedded_monospace_token() {
    assert_eq!(sync_labs_ui_tokens::FONT.mono, "JetBrains Mono");
    let h = plain("iiiiiiii\nWWWWWWWW");
    let (narrow, wide) = (text_width(&h, "iiiiiiii"), text_width(&h, "WWWWWWWW"));
    assert!(
        (narrow - wide).abs() < 0.5 && narrow > 40.,
        "monospace: {narrow} vs {wide}"
    );
}

#[test]
fn copy_is_an_icon_button_named_copiar_then_copiado() {
    assert_eq!(copy_icon(false), Ic::Copy);
    assert_eq!(copy_icon(true), Ic::Check);
    let mut h = Harness::new(state(RUST, Some("rust")), view, (800., 600.), false);
    assert!(h.inspect_text("Copiar").is_none(), "no text action");
    assert!(h.find("code-copy-icon").is_some());
    h.press("code-copy");
    let copy = h.find("code-copy").unwrap();
    assert_eq!(
        (copy.role.as_str(), copy.label.as_str()),
        ("button", "Copiado")
    );
    assert!(h.inspect_text("Copiado").is_none());
}

/// Measurement only (`--ignored --nocapture`): build time of a 1 MiB line.
#[test]
#[ignore]
fn probe_one_mib_line_build_time() {
    for wrap in [false, true] {
        let t = std::time::Instant::now();
        let mut s = state(&"x".repeat(1 << 20), None);
        s.wrap = wrap;
        let mut h = Harness::new(s, view, (800., 600.), false);
        h.frame(0.);
        eprintln!("1 MiB line, wrap {wrap}: {:?}", t.elapsed());
    }
    // The ceiling the limits still allow: every shown line cut.
    let line = "x".repeat(2 * MAX_LINE_CHARS)
        + "
";
    let t = std::time::Instant::now();
    let mut h = plain(&line.repeat(MAX_LINES));
    h.frame(0.);
    eprintln!(
        "{MAX_LINES} lines of {} chars: {:?}",
        2 * MAX_LINE_CHARS,
        t.elapsed()
    );
}
#[test]
fn virtual_code_block_keyboard_scrolls_large_document() {
    let count = MAX_LINES + 5;
    let mut lines: Vec<_> = (0..count).map(|i| format!("line-{i}")).collect();
    lines[count - 1] = "last ".repeat(80);
    let code = lines.join("\n");
    let mut h = Harness::new(state(&code, None), view, (360., 800.), false);
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("code-copy").unwrap().focused);
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("code-scroll").unwrap().focused);
    h.key(Key::End);
    h.frame(0.);
    let last = format!("code-line-{}", 9 + count);
    assert!(h.find(&last).is_some());
    let before = h.inspect_text(&lines[count - 1]).unwrap().rect[0];
    h.key(Key::Right);
    h.frame(0.);
    assert!(h.inspect_text(&lines[count - 1]).unwrap().rect[0] < before - 10.);
    h.key(Key::Home);
    h.frame(0.);
    assert!(h.find("code-line-10").is_some());
}
#[test]
fn virtual_code_block_late_rows_preserve_marks_and_line_numbers() {
    let code = (0..MAX_LINES + 8)
        .map(|i| match i {
            1003 => "/* multi".to_owned(),
            1004 => "line */".to_owned(),
            _ => format!("let x{i} = {i};"),
        })
        .collect::<Vec<_>>()
        .join("\n");
    let mut h = Harness::new(
        code,
        |code, cx| {
            CodeBlock::new("large", "Large", code.clone())
                .language(Some("rust"))
                .line_numbers(1)
                .line_marks(&[
                    (1004, LineMark::Highlighted),
                    (1005, LineMark::Removed),
                    (1005, LineMark::Added),
                ])
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 700.),
        false,
    );
    h.wheel("large-scroll", -100_000.);
    for _ in 0..40 {
        h.frame(1. / 60.);
    }
    assert_eq!(
        h.find("large-line-1004").unwrap().label,
        "Linha 1004, destacada"
    );
    assert_eq!(
        h.find("large-line-1005").unwrap().label,
        "Linha 1005, adicionada"
    );
    assert!(h.inspect_text("/* multi").is_some());
    assert!(h.inspect_text("line */").is_some());
    assert!(h.find("large-line-1008").is_some());
}
#[test]
fn virtual_code_block_partial_selection_crosses_unmounted_rows() {
    use rune as r;
    let count = MAX_LINES + 7;
    let rows: Vec<_> = (0..count)
        .map(|i| {
            if i % 11 == 4 {
                String::new()
            } else {
                format!("item-{i} \u{e9}")
            }
        })
        .collect();
    let code = rows.join("\n");
    let mut rt = r::Runtime::new(
        state(&code, None),
        |s, cx| crate::bridge::el(view(s, &crate::bridge::ctx(cx))),
        (800., 600.),
        r::Env::new(false, 1.),
    );
    let clipboard = r::clipboard::memory();
    rt.use_clipboard(&clipboard);
    rt.frame(0.);
    let start = rt
        .elements()
        .into_iter()
        .find(|e| e.text.as_deref() == Some(rows[2].as_str()))
        .unwrap()
        .rect;
    rt.pointer_move(start[0] + 0.5, start[1] + start[3] / 2.);
    rt.pointer_down(start[0] + 0.5, start[1] + start[3] / 2.);
    rt.pointer_up(start[0] + 0.5, start[1] + start[3] / 2.);
    rt.frame(0.);
    rt.update(|_, tx| tx.scroll_to_bottom_instant("code-scroll"));
    for _ in 0..40 {
        rt.frame(1. / 60.);
    }
    assert!(
        !rt.elements()
            .iter()
            .any(|e| e.text.as_deref() == Some(rows[2].as_str()))
    );
    let end_index = count - 3;
    let end = rt
        .elements()
        .into_iter()
        .find(|e| e.text.as_deref() == Some(rows[end_index].as_str()))
        .unwrap()
        .rect;
    rt.physical_input(r::PhysicalInput::Modifiers(r::Mods {
        shift: true,
        ..r::Mods::default()
    }));
    rt.pointer_move(end[0] + end[2] - 0.1, end[1] + end[3] / 2.);
    rt.pointer_down(end[0] + end[2] - 0.1, end[1] + end[3] / 2.);
    rt.pointer_up(end[0] + end[2] - 0.1, end[1] + end[3] / 2.);
    rt.physical_input(r::PhysicalInput::Modifiers(r::Mods::default()));
    rt.frame(0.);
    let mut key = r::KeyEvent::from(r::Key::Command('c'));
    key.mods.cmd = true;
    key.mods.ctrl = true;
    rt.key(key);
    rt.frame(0.);
    let expected = rows[2..=end_index].join("\n");
    let copied = clipboard.text().expect("cross-window selection copy");
    assert_eq!(
        copied.len(),
        expected.len(),
        "selection byte count; start: {:?}",
        copied.chars().take(30).collect::<String>()
    );
    assert_eq!(copied.as_str(), expected);
}
#[test]
fn virtual_code_block_line_numbers_beyond_usize_remain_distinct() {
    let first = usize::MAX - MAX_LINES;
    let count = MAX_LINES + 5;
    let code = (0..count)
        .map(|i| format!("line-{i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut h = Harness::new(
        code.clone(),
        |s, cx| {
            CodeBlock::new("large", "Large", s.clone())
                .line_numbers(usize::MAX - MAX_LINES)
                .line_marks(&[(usize::MAX, LineMark::Added)])
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (480., 800.),
        false,
    );
    h.wheel("large-scroll", -100_000.);
    for _ in 0..40 {
        h.frame(1. / 60.);
    }
    let marked = format!("large-line-{}", usize::MAX);
    assert_eq!(
        h.find(&marked).unwrap().label,
        format!("Linha {}, adicionada", usize::MAX)
    );
    for i in MAX_LINES + 1..count {
        let n = first as u128 + i as u128;
        let key = format!("large-line-{n}");
        assert_eq!(h.find(&key).unwrap().label, format!("Linha {n}"));
        assert_eq!(h.all().iter().filter(|n| n.key == key).count(), 1);
    }
}
