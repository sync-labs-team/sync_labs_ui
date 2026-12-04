use super::*;
use rune as r;
use sync_labs_ui_tokens as tok;

fn at<T: Copy>(pair: tok::Pair<T>, dark: bool) -> T {
    if dark { pair.dark } else { pair.light }
}

fn color(tok::Rgba(r, g, b, a): tok::Rgba) -> r::Color {
    r::color::hex(&format!("#{r:02X}{g:02X}{b:02X}{a:02X}")).unwrap()
}

#[test]
fn tone_is_the_tokens() {
    let mut count = 0;
    for palette in [ColorTheme::Standard, ColorTheme::SyncLabs] {
        let (p, a, av) = if palette == ColorTheme::Standard {
            (tok::PALETTE, tok::ACCENTS, tok::AVATAR)
        } else {
            (
                tok::SYNC_LABS_PALETTE,
                tok::SYNC_LABS_ACCENTS,
                tok::SYNC_LABS_AVATAR,
            )
        };
        for dark in [false, true] {
            for (accent, token) in [
                (Accent::Blue, a.blue),
                (Accent::Indigo, a.indigo),
                (Accent::Ember, a.ember),
                (Accent::Forest, a.forest),
                (Accent::SyncLabs, a.sync_labs),
            ] {
                let t = Theme::new(dark, accent);
                assert_eq!(t.color_theme(), ColorTheme::Standard);
                let t = t.with_color_theme(palette);
                let tone = t.tone();
                macro_rules! compare { ($($role:ident),+)=>{$(assert_eq!(tone.$role, at(p.$role, dark), stringify!($role));)+}; }
                compare!(
                    page,
                    side,
                    tile,
                    card,
                    menu,
                    glass,
                    sep,
                    fill,
                    text,
                    text2,
                    green_text,
                    red_text,
                    toast_bg,
                    toast_fg,
                    toast_link,
                    live,
                    orange,
                    red,
                    purple,
                    gray,
                    switch_off,
                    on_accent,
                    on_status,
                    sheet,
                    bar,
                    fill2,
                    selected,
                    thumb,
                    scrim,
                    scrim_dialog
                );
                assert_eq!(tone.accent, at(token.fill, dark));
                assert_eq!(tone.accent_text, at(token.text, dark));
                assert_eq!((tone.avatar, tone.me), (av.colors, av.me));
                let kit = theme::kit(&t);
                assert_eq!(
                    (
                        kit.c.page,
                        kit.c.text_base,
                        kit.c.bg_accent,
                        kit.c.text_accent
                    ),
                    (
                        color(tone.page),
                        color(tone.text),
                        color(tone.accent),
                        color(tone.accent_text)
                    )
                );
                assert_eq!(t.dark(), dark);
                assert_eq!(t.accent(), accent);
                assert_eq!(t.color_theme(), palette);
                assert_eq!(t.with_dark(!dark).color_theme(), palette);
                assert_eq!(t.with_accent(Accent::SyncLabs).color_theme(), palette);
                assert_eq!(t.with_accent(Accent::SyncLabs).dark(), dark);
                assert!(std::ptr::eq(tone, t.tone()));
                count += 1;
            }
        }
    }
    assert_eq!(count, 20);
    for (text, accent) in [
        ("blue", Accent::Blue),
        ("indigo", Accent::Indigo),
        ("ember", Accent::Ember),
        ("forest", Accent::Forest),
        ("sync-labs", Accent::SyncLabs),
    ] {
        assert_eq!(Accent::parse(text), Some(accent));
    }
    assert_eq!(Accent::parse("missing"), None);
}

#[test]
fn springs_are_the_tokens() {
    let s = tok::SPRING;
    for spring in [
        s.press, s.pop, s.toggle, s.slide, s.glide, s.sheet, s.banner, s.fill,
    ] {
        assert_eq!(
            theme::spring(spring),
            r::Spring::new(spring.duration, spring.bounce)
        );
    }
}

#[test]
fn style_and_shadow_preserve_approved_values() {
    let text = theme::text_style(tok::TYPE.large_title);
    assert_eq!(
        (text.size, text.weight, text.line_height, text.tracking),
        (26., 700., 29., -0.78)
    );
    assert!(
        theme::text_style(tok::TYPE.number)
            .features
            .contains("'tnum' 1")
    );
    for palette in [ColorTheme::Standard, ColorTheme::SyncLabs] {
        for dark in [false, true] {
            let t = Theme::new(dark, Accent::Forest).with_color_theme(palette);
            let tone = t.tone();
            let rendered = theme::shadow(tone, &tok::SHADOW.menu[1]);
            assert_eq!(rendered.color, color(tone.sep));
            let accent = theme::shadow(tone, &tok::SHADOW.accent_button);
            assert_eq!(accent.color, color(tone.accent).alpha(0.35));
        }
    }
}

// A deliberately small lexical guard, not a Rust parser. It recognizes use
// statements across lines/groups and does not interpret fixture strings/comments.
fn source_tokens(source: &str) -> Vec<&str> {
    let bytes = source.as_bytes();
    let mut i = 0;
    let mut tokens = Vec::new();
    while i < bytes.len() {
        if bytes[i..].starts_with(b"//") {
            i += bytes[i..]
                .iter()
                .position(|b| *b == b'\n')
                .unwrap_or(bytes.len() - i);
            continue;
        }
        if bytes[i..].starts_with(b"/*") {
            i += 2;
            let mut depth = 1;
            while i < bytes.len() && depth > 0 {
                if bytes[i..].starts_with(b"/*") {
                    depth += 1;
                    i += 2;
                } else if bytes[i..].starts_with(b"*/") {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            continue;
        }
        // Raw string/byte-string/C-string delimiters may contain quotes.
        let raw = match bytes[i] {
            b'r' => Some(i + 1),
            b'b' | b'c' if bytes.get(i + 1) == Some(&b'r') => Some(i + 2),
            _ => None,
        };
        if let Some(start) = raw {
            let mut quote = start;
            while bytes.get(quote) == Some(&b'#') {
                quote += 1;
            }
            if bytes.get(quote) == Some(&b'"') {
                let end = format!("\"{}", "#".repeat(quote - start));
                i = quote + 1;
                while i < bytes.len() && !bytes[i..].starts_with(end.as_bytes()) {
                    i += 1;
                }
                i = (i + end.len()).min(bytes.len());
                continue;
            }
        }
        if bytes[i] == b'"' {
            i += 1;
            while i < bytes.len() {
                match bytes[i] {
                    b'\\' => i = (i + 2).min(bytes.len()),
                    b'"' => {
                        i += 1;
                        break;
                    }
                    _ => i += 1,
                }
            }
            continue;
        }
        if bytes[i].is_ascii_whitespace() {
            i += 1;
        } else if bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            tokens.push(&source[start..i]);
        } else if bytes[i].is_ascii() {
            tokens.push(&source[i..i + 1]);
            i += 1;
        } else {
            i += source[i..].chars().next().unwrap().len_utf8();
        }
    }
    tokens
}

fn has_rune_reexport(source: &str) -> bool {
    let tokens = source_tokens(source);
    for (i, token) in tokens.iter().enumerate() {
        if *token != "pub" {
            continue;
        }
        let mut j = i + 1;
        if tokens.get(j) == Some(&"(") {
            let Some(close) = tokens[j..].iter().position(|token| *token == ")") else {
                continue;
            };
            j += close + 1;
        }
        if tokens.get(j) != Some(&"use") {
            continue;
        }
        // The banned framework names and its prescribed aliases are reserved
        // throughout a re-export use tree, including grouped/nested imports.
        if tokens[j + 1..]
            .iter()
            .take_while(|token| **token != ";")
            .any(|token| matches!(*token, "rune" | "r" | "rune_kit" | "rk"))
        {
            return true;
        }
    }
    false
}

fn find_reexport(src: &std::path::Path) -> Option<std::path::PathBuf> {
    for entry in std::fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let file = entry.path();
        let kind = entry.file_type().unwrap();
        if kind.is_dir() {
            if let Some(found) = find_reexport(&file) {
                return Some(found);
            }
        } else if kind.is_file()
            && file.extension().is_some_and(|ext| ext == "rs")
            && has_rune_reexport(&std::fs::read_to_string(&file).unwrap())
        {
            return Some(file);
        }
    }
    None
}

#[test]
fn nothing_from_rune_is_reexported() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    assert!(find_reexport(&src).is_none(), "Rune re-export under src");
}

#[test]
fn rune_reexport_guard_rejects_grouped_and_visibility_forms() {
    for source in [
        "pub use rune::El;",
        "pub use {rune::El, crate::Thing};",
        "pub use {\n    r::El,\n    crate::Thing,\n};",
        "mod nested { pub use ::rune_kit::Kit; }",
        "pub(crate) use rk::Kit;",
    ] {
        assert!(has_rune_reexport(source), "missed {source}");
    }
    for source in [
        "use rune as r;",
        "pub use theme::{Accent, Theme};",
        "// pub use rune::El;",
        "/* pub use rune::El; */",
        "const EXAMPLE: &str = \"pub use rune::El;\";",
        "const RAW: &str = r#\"pub use rune::El;\"#;",
    ] {
        assert!(!has_rune_reexport(source), "false positive {source}");
    }
}

#[test]
fn rune_reexport_guard_recurses_into_submodules() {
    let root = std::env::temp_dir().join(format!("sync-labs-ui-th3-{}", std::process::id()));
    assert!(!root.exists());
    std::fs::create_dir(&root).unwrap();
    let nested = root.join("inner");
    std::fs::create_dir(&nested).unwrap();
    let file = nested.join("example.rs");
    std::fs::write(&file, "pub use rune::El;").unwrap();
    let found = find_reexport(&root);
    std::fs::remove_file(&file).unwrap();
    std::fs::remove_dir(&nested).unwrap();
    std::fs::remove_dir(&root).unwrap();
    assert_eq!(found, Some(file));
}

#[test]
fn icons_match_approved_svg_bodies() {
    let source = include_str!("../tests/fixtures/icones-4.html");
    // geometria R0; traco 1.8 da v2
    for (icon, id, width) in [
        (&icons::HOJE, "hoje", "1.8"),
        (&icons::TAREFAS, "tarefas", "1.8"),
        (&icons::PROJETOS, "projetos", "1.8"),
        (&icons::AGENTES, "agentes", "1.8"),
        (&icons::ROTINAS, "rotinas", "1.8"),
        (&icons::BUSCAR, "buscar", "1.8"),
        (&icons::AJUSTES, "ajustes", "1.8"),
        (&icons::BARRA_LATERAL, "barra_lateral", "1.8"),
        (&icons::MAIS, "mais", "1.8"),
        (&icons::VISTO, "visto", "1.8"),
    ] {
        let expected = source
            .lines()
            .find(|line| line.starts_with(&format!("\"{id}\":[")))
            .unwrap();
        let body = expected
            .split_once('\'')
            .unwrap()
            .1
            .split_once('\'')
            .unwrap()
            .0;
        assert_eq!(icon.name(), id);
        assert_eq!(icon.view(), 24.);
        assert_eq!(
            icon.body(),
            format!(
                "<g fill=\"none\" stroke=\"currentColor\" stroke-width=\"{width}\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{body}</g>"
            )
        );
    }
}

#[test]
fn avatar_color_uses_the_core_index_in_every_theme_mode_and_accent() {
    for palette in [ColorTheme::Standard, ColorTheme::SyncLabs] {
        for dark in [false, true] {
            for accent in [
                Accent::Blue,
                Accent::Indigo,
                Accent::Ember,
                Accent::Forest,
                Accent::SyncLabs,
            ] {
                let t = Theme::new(dark, accent).with_color_theme(palette);
                for id in ["synthetic-0", "agent-01", "task-02", "açúcar", ""] {
                    let expected = t.tone().avatar[sync_labs_ui_core::avatar::index(id, 5)];
                    assert_eq!(avatar_color(&t, id), expected);
                }
            }
        }
    }
}

#[test]
fn v2_theme_independent_controls_have_value_and_visible_tab_focus() {
    use crate::testing::{Harness, Key};
    let mut h = Harness::new(
        Theme::new(false, Accent::Blue),
        |s, _| {
            col()
                .gap(8.)
                .child(
                    Button::row("base", "Tema base")
                        .on_press(|t: &mut Theme, _| *t = t.with_color_theme(ColorTheme::SyncLabs))
                        .build(s)
                        .value(s.color_theme().key()),
                )
                .child(
                    Button::row("accent", "Destaque")
                        .on_press(|t: &mut Theme, _| *t = t.with_accent(Accent::Forest))
                        .build(s)
                        .value(s.accent().key()),
                )
                .child(icon(&icons::VISTO, 24.).key("ornament").decorative())
        },
        (360., 220.),
        false,
    );
    let base = h.a11y("base").unwrap();
    assert_eq!(
        (
            base["role"].as_str(),
            base["name"].as_str(),
            base["value"].as_str()
        ),
        (Some("button"), Some("Tema base"), Some("standard"))
    );
    assert!(
        base["actions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a == "click")
    );
    assert!(h.a11y("ornament").is_none());
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("base").unwrap().focus_visible);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().color_theme(), ColorTheme::SyncLabs);
    assert_eq!(h.state().accent(), Accent::Blue);
    assert_eq!(h.a11y("base").unwrap()["value"], "sync-labs");
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("accent").unwrap().focus_visible);
    h.key(Key::Space);
    h.frame(0.);
    assert_eq!(h.state().accent(), Accent::Forest);
    assert_eq!(h.state().color_theme(), ColorTheme::SyncLabs);
    assert_eq!(h.a11y("accent").unwrap()["value"], "forest");
}
