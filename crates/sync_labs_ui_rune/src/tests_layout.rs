use super::*;
use sync_labs_ui_tokens::{SHADOW, SPRING, TYPE};
use testing::{Harness, Key};

fn eq(a: f32, b: f32) {
    assert!((a - b).abs() <= 0.5, "{a} != {b}");
}
fn box_node(k: &str) -> Node {
    col().w(10.).h(10.).key(k)
}

#[test]
fn col_and_row_place_children_with_gap_and_padding() {
    let h = Harness::new(
        (),
        |_, _| {
            col()
                .pad(12.)
                .gap(8.)
                .child(box_node("a"))
                .child(box_node("b"))
        },
        (100., 100.),
        false,
    );
    eq(h.find("a").unwrap().rect.y, 12.);
    eq(h.find("b").unwrap().rect.y, 30.);
    let h = Harness::new(
        (),
        |_, _| {
            row()
                .pad(12.)
                .gap(8.)
                .child(box_node("a"))
                .child(box_node("b"))
        },
        (100., 100.),
        false,
    );
    eq(h.find("a").unwrap().rect.x, 12.);
    eq(h.find("b").unwrap().rect.x, 30.);
}
#[test]
fn grow_and_full_fill_the_parent() {
    let h = Harness::new(
        (),
        |_, _| {
            col()
                .child(
                    row()
                        .w_full()
                        .child(col().w(100.).h(10.))
                        .child(col().grow(1.).h(10.).key("grow")),
                )
                .child(col().w_full().h(10.).key("full"))
                .child(col().w(10.).min_w(40.).h(10.).key("min"))
                .child(col().w(100.).max_w(60.).h(10.).key("max"))
        },
        (300., 100.),
        false,
    );
    eq(h.find("grow").unwrap().rect.w, 200.);
    eq(h.find("full").unwrap().rect.w, 300.);
    eq(h.find("min").unwrap().rect.w, 40.);
    eq(h.find("max").unwrap().rect.w, 60.);
}
#[test]
fn align_center_and_spacer() {
    let h = Harness::new(
        (),
        |_, _| {
            col()
                .w_full()
                .h_full()
                .center()
                .child(col().w(20.).h(20.).key("a"))
        },
        (100., 100.),
        false,
    );
    eq(h.find("a").unwrap().rect.x, 40.);
    eq(h.find("a").unwrap().rect.y, 40.);
    let h = Harness::new(
        (),
        |_, _| {
            row()
                .w_full()
                .h_full()
                .align(Align::End)
                .child(box_node("a"))
                .child(spacer())
                .child(box_node("b"))
        },
        (100., 100.),
        false,
    );
    eq(h.find("a").unwrap().rect.y, 90.);
    eq(h.find("b").unwrap().rect.x, 90.);
}
#[test]
fn scroll_y_moves_content_not_sibling() {
    let mut h = Harness::new(
        (),
        |_, _| {
            row()
                .w_full()
                .h_full()
                .child(col().w(40.).h_full().key("fixed"))
                .child(
                    col()
                        .grow(1.)
                        .h_full()
                        .scroll_y()
                        .key("scroller")
                        .children((0..20).map(|i| col().h(40.).key(format!("item-{i}")))),
                )
        },
        (200., 150.),
        false,
    );
    let a = h.find("item-0").unwrap().rect.y;
    let fixed = h.find("fixed").unwrap().rect;
    h.wheel("scroller", -100.);
    h.frame(0.25);
    assert!(h.find("item-0").unwrap().rect.y < a);
    assert_eq!(h.find("fixed").unwrap().rect, fixed);
}
#[test]
fn layers_place_children_at() {
    let mut h = Harness::new(
        0,
        |_, _| {
            layers()
                .w_full()
                .h_full()
                .child(
                    col()
                        .w(60.)
                        .h(60.)
                        .at(10., 20.)
                        .on_press(|s: &mut i32, _| *s = 1),
                )
                .child(
                    col()
                        .w(50.)
                        .h(50.)
                        .at(30., 40.)
                        .key("top")
                        .on_press(|s: &mut i32, _| *s = 2),
                )
        },
        (100., 100.),
        false,
    );
    let rect = h.find("top").unwrap().rect;
    eq(rect.x, 30.);
    eq(rect.y, 40.);
    h.press_at(35., 45.);
    assert_eq!(*h.state(), 2);
}
#[test]
fn text_takes_token_style() {
    let h = Harness::new(
        (),
        |_, _| {
            col()
                .child(text("Olá").style(TYPE.large_title).key("title"))
                .child(
                    text("Long long long long long")
                        .w(40.)
                        .truncate()
                        .key("short"),
                )
        },
        (180., 100.),
        false,
    );
    let found = h.find("title").unwrap();
    assert_eq!(found.text, "Olá");
    eq(found.rect.h, TYPE.large_title.line);
    eq(h.find("short").unwrap().rect.h, TYPE.body.line);
}
#[test]
fn enter_moves_and_lands_reduced() {
    fn view(show: &bool, _: &Ctx) -> Node {
        let n = col().w_full().h_full().pad(30.);
        if *show {
            n.child(
                col()
                    .w(10.)
                    .h(10.)
                    .key("rise")
                    .enter(Enter::Rise, SPRING.glide),
            )
        } else {
            n
        }
    }
    let mut h = Harness::new(false, view, (100., 100.), false);
    h.update(|s, _| *s = true);
    h.frame(0.05);
    let n = h.find("rise").unwrap();
    assert!(n.rect.y > 30. && n.rect.y < 40. && n.moving);
    h.frame(1.);
    eq(h.find("rise").unwrap().rect.y, 30.);
    let mut h = Harness::new(false, view, (100., 100.), false);
    h.reduced_motion(true);
    h.update(|s, _| *s = true);
    h.frame(0.01);
    eq(h.find("rise").unwrap().rect.y, 30.);
}
#[test]
fn press_gets_tx_and_focus_when_shown() {
    struct State {
        show: bool,
        edit: TextEdit,
    }
    let mut h =
        Harness::new(
            State {
                show: false,
                edit: TextEdit::new(""),
            },
            |s, _| {
                let n = col().child(col().w(30.).h(30.).key("show").on_press(
                    |s: &mut State, tx| {
                        s.show = true;
                        tx.focus_when_shown("campo")
                    },
                ));
                if s.show {
                    n.child(
                        Node::from_el(rune::text_input(
                            s.edit.inner(),
                            super::theme::text_style(TYPE.body),
                        ))
                        .key("campo")
                        .on_edit_internal(|s: &mut State| &mut s.edit),
                    )
                } else {
                    n
                }
            },
            (200., 120.),
            false,
        );
    h.press("show");
    h.frame(0.016);
    assert!(h.find("campo").unwrap().focused);
    h.key(Key::Char('x'));
    h.paste("yz");
    h.frame(0.016);
    assert_eq!(h.state().edit.text(), "xyz");
}
#[test]
fn on_layout_reports_rect_and_keys_roles_reach_tree() {
    let mut h = Harness::new(
        [None::<Rect>; 9],
        |_, _| {
            col().key("p").children(
                [
                    Role::Group,
                    Role::List,
                    Role::ListItem,
                    Role::Heading,
                    Role::Status,
                    Role::Button,
                    Role::Tab,
                    Role::TabList,
                    Role::Alert,
                ]
                .into_iter()
                .enumerate()
                .map(|(i, role)| {
                    box_node(&format!("r{i}"))
                        .role(role)
                        .label("label")
                        .on_layout(move |s: &mut [Option<Rect>; 9], r| s[i] = Some(r))
                }),
            )
        },
        (100., 150.),
        false,
    );
    h.frame(0.016);
    for (i, role) in [
        "group", "list", "listitem", "heading", "status", "button", "tab", "tablist", "alert",
    ]
    .into_iter()
    .enumerate()
    {
        let n = h.find(&format!("r{i}")).unwrap();
        assert_eq!(h.state()[i], Some(n.rect));
        assert_eq!(n.role, role);
        assert_eq!(n.label, "label");
        assert!(n.path.contains("p"));
    }
}
#[test]
fn drag_reports_phases_and_cancel() {
    let mut h = Harness::new(
        Vec::<Drag>::new(),
        |_, _| {
            col()
                .w(150.)
                .h(80.)
                .key("drag")
                .on_drag(|s: &mut Vec<Drag>, d, _| s.push(*d))
        },
        (200., 100.),
        false,
    );
    h.pointer_move(20., 20.);
    h.pointer_down(20., 20.);
    h.frame(0.016);
    h.pointer_move(30., 22.);
    h.frame(0.016);
    h.pointer_move(42., 24.);
    h.frame(0.016);
    h.pointer_up(42., 24.);
    h.frame(0.016);
    assert_eq!(
        h.state().iter().map(|d| d.phase).collect::<Vec<_>>(),
        [Phase::Down, Phase::Move, Phase::Move, Phase::Up]
    );
    let d = h.state().last().unwrap();
    eq(d.dx, 22.);
    assert_eq!(d.window_point(), [42., 24.]);
    assert!(!d.cancelled());
    h.pointer_down(20., 20.);
    h.pointer_move(30., 20.);
    h.window_focus(false);
    h.frame(0.016);
    assert!(h.state().last().unwrap().cancelled());
    let mut h = Harness::new(
        (),
        |_, _| {
            row()
                .w_full()
                .h_full()
                .scroll_x()
                .key("scroller")
                .child(col().w(600.).h(30.).key("item"))
        },
        (100., 100.),
        false,
    );
    h.wheel_at(40., 20., -100., 0.);
    h.frame(0.25);
    assert!(h.find("item").unwrap().rect.x < 0.);
}
#[test]
fn shrink_justify_columns_margin_clip_shadow_focus() {
    let mut h = Harness::new(
        (),
        |_, _| {
            col()
                .child(
                    row()
                        .w(300.)
                        .justify_between()
                        .child(col().w(50.).h(10.))
                        .child(col().w(50.).h(10.).key("end")),
                )
                .child(
                    row()
                        .w(300.)
                        .equal_columns(3)
                        .children((0..3).map(|i| col().h(10.).key(format!("c{i}")))),
                )
                .child(
                    row().w(100.).child(
                        text("Long text repeated multiple times")
                            .shrink()
                            .key("shrink"),
                    ),
                )
                .child(
                    row()
                        .w(100.)
                        .child(text("Long text repeated multiple times").key("wide")),
                )
                .child(row().child(box_node("margin").margin_sides(8., 0., 0., 12.)))
                .child(
                    text("Long text repeated multiple times")
                        .w(100.)
                        .wrap()
                        .key("wrapped"),
                )
                .child(
                    row()
                        .w(100.)
                        .wrap_children()
                        .children((0..3).map(|i| col().w(40.).h(10.).key(format!("w{i}")))),
                )
                .child(
                    box_node("styled")
                        .clip(4.)
                        .shadow(&Theme::new(false, Accent::Blue), &SHADOW.menu),
                )
                .child(box_node("f1").focusable(true))
                .child(box_node("f2").focusable(true))
        },
        (300., 300.),
        false,
    );
    eq(h.find("end").unwrap().rect.x, 250.);
    for i in 0..3 {
        eq(h.find(&format!("c{i}")).unwrap().rect.w, 100.)
    }
    assert!(h.find("shrink").unwrap().rect.w <= 100.5);
    assert!(h.find("wide").unwrap().rect.w > 100.);
    eq(h.find("margin").unwrap().rect.x, 12.);
    eq(
        h.find("margin").unwrap().rect.y,
        h.find("wide").unwrap().rect.y + h.find("wide").unwrap().rect.h + 8.,
    );
    assert!(h.find("wrapped").unwrap().rect.h > TYPE.body.line);
    assert!(h.find("w2").unwrap().rect.y > h.find("w0").unwrap().rect.y);
    eq(h.find("styled").unwrap().rect.w, 10.);
    h.key(Key::Tab);
    h.frame(0.016);
    assert!(h.find("f1").unwrap().focused);
    h.key(Key::Tab);
    h.frame(0.016);
    assert!(h.find("f2").unwrap().focused);
}
#[test]
fn root_puts_overlays_above_base() {
    let mut h = Harness::new(
        (true, 0),
        |s, _| {
            root(
                col()
                    .w_full()
                    .h_full()
                    .on_press(|s: &mut (bool, i32), _| s.1 = 1),
                s.0.then(|| {
                    col()
                        .w_full()
                        .h_full()
                        .at(0., 0.)
                        .on_press(|s: &mut (bool, i32), _| s.1 = 2)
                }),
            )
        },
        (100., 100.),
        false,
    );
    h.press_at(20., 20.);
    assert_eq!(h.state().1, 2);
    h.update(|s, _| s.0 = false);
    h.frame(0.016);
    h.press_at(20., 20.);
    assert_eq!(h.state().1, 1);
}
#[test]
fn bridge_runs_a_screen_in_rune() {
    fn a(_: &(), _: &Ctx) -> Node {
        col().pad(12.).child(box_node("a"))
    }
    fn b(_: &(), _: &Ctx) -> Node {
        row().pad(20.).child(box_node("b"))
    }
    let mut first = Harness::new((), a, (100., 100.), false);
    let mut second = Harness::new((), b, (100., 100.), false);
    first.frame(0.016);
    second.frame(0.016);
    first.update(|_, _| {});
    first.frame(0.016);
    assert!(first.find("b").is_none());
    assert!(second.find("a").is_none());
    let mut native = rune::Runtime::new(
        (),
        |s, c| bridge::el(a(s, &bridge::ctx(c))),
        (100., 100.),
        Default::default(),
    );
    native.frame(0.016);
    let x = native
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("a"))
        .unwrap();
    let q = first.find("a").unwrap().rect;
    assert_eq!(x.rect, [q.x, q.y, q.w, q.h]);
}

// th.5: fixtures cover every leak named in the plan, including attributes, nested
// items, visibility, private aliases, and the trait/impl signatures without `pub`.
#[test]
fn public_api_is_neutral() {
    for source in [
        "pub fn x() -> r::El {}",
        "pub fn x(\n t: &mut r::Tx\n) {}",
        "impl Deref for Node { type Target = r::El; }",
        "impl From<Node> for r::El {}",
        "impl AsRef<r::El> for Node {}",
        "pub trait Build { fn into_el(self) -> r::El; }",
        "pub type El = r::El;",
        "pub const X: r::Spring = x;",
        "pub struct W(r::El);",
        "pub enum E { A(r::El) }",
        "pub struct S { pub cb: Box<dyn Fn(&mut r::Tx)> }",
        "pub fn f<T: Into<r::El>>() {}",
        "pub fn f<T>() where T: Into<r::El> {}",
        "use rune::El;",
        "#[derive(Clone)] pub struct A; pub fn a() -> r::El {}",
        "#[must_use] pub fn a() -> r::El {}",
        "#![forbid(unsafe_code)] pub fn a() -> r::El {}",
        "/// doc\n#[inline] pub fn a(t: &mut r::Tx) {}",
        "#[cfg_attr(a, derive(Clone))] #[doc = \"]\"] pub fn a() -> r::El {}",
        "pub struct S { #[allow(dead_code)] pub el: r::El }",
        "use r::El; pub fn a() -> El {}",
        "use rk::Kit;",
        "use r::{El, Tx};",
        "type E = r::El; pub fn a() -> E {}",
        "use ::rune::El;",
        "use {rune::El};",
        "mod nested { pub fn leak() -> rune::El {} }",
        "pub trait Trait { type Target: Into<rk::Kit>; }",
        "impl<T> Trait for W<T> { fn leak(&self) -> r::El {} }",
    ] {
        assert!(api_leaks(source), "missed {source}");
    }
    for source in [
        "pub(crate) fn y() -> r::El {}",
        "pub struct Node { el: r::El, }",
        "pub struct Found { pub key: String, el: r::El }",
        "pub fn f() { let _ = r::col(); }",
        "pub const Y: f32 = { r::thing() };",
        "// r::El\npub fn a() {}",
        "pub fn a() { let s = \"r::El\"; }",
        "impl<S: 'static> Default for W<S> { fn default() -> Self {r::col()} }",
        "pub fn f(t: Tx<'_>) {}",
        "#[cfg(test)] mod tests { pub fn h() -> r::El {} }",
        "pub fn f(a:i32,b:i32){ if a < b && b > a {} }",
        "#[derive(Clone)] pub struct A { el: r::El } #[inline] pub(crate) fn y() -> r::El {} pub fn ok() -> u32 {0}",
        "#![allow(dead_code)] #[derive(Clone)] pub struct Node { #[allow(unused)] el: r::El, pub key: String }",
        "type Id = u32;",
        "use rune as r; use rune_kit as rk; use std::collections::HashMap;",
        "pub fn f<F: for<'a> Fn(&'a str)>() {}",
        "pub const C: char = '}' ; pub fn f() {}",
        "pub const C: &str = r#\"[r::El]\"#;",
        "/* outer /* inner */ r::El */ pub fn f() {}",
    ] {
        assert!(!api_leaks(source), "false positive {source}");
    }
    fn scan(dir: &std::path::Path) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if entry.file_type().unwrap().is_dir() {
                scan(&path)
            } else if path.extension().is_some_and(|x| x == "rs") {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if name == "bridge.rs" || name.starts_with("tests_") {
                    continue;
                }
                let source = std::fs::read_to_string(&path).unwrap();
                assert!(!api_leaks(&source), "Rune leaked in {}", path.display());
            }
        }
    }
    scan(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
}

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
        if bytes[i] == b'\'' {
            // A char has a closing quote after one scalar or escaped sequence;
            // a lifetime has no closing quote and remains a token.
            let mut end = i + 1;
            if bytes.get(end) == Some(&b'\\') {
                end += 2;
                if bytes.get(end) == Some(&b'{') {
                    while end < bytes.len() && bytes[end] != b'}' {
                        end += 1;
                    }
                    end += 1;
                } else if bytes.get(i + 2) == Some(&b'x') {
                    end += 2;
                }
            } else if end < bytes.len() {
                end += source[end..].chars().next().unwrap().len_utf8();
            }
            if bytes.get(end) == Some(&b'\'') {
                i = end + 1;
                continue;
            }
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

fn api_leaks(source: &str) -> bool {
    fn rune(t: &[&str]) -> bool {
        t.windows(3)
            .any(|w| matches!(w[0], "r" | "rk" | "rune" | "rune_kit") && w[1..] == [":", ":"])
    }
    fn block(t: &[&str], i: usize, open: &str, close: &str) -> usize {
        let mut depth = 1;
        let mut k = i + 1;
        while k < t.len() {
            if t[k] == open {
                depth += 1;
            } else if t[k] == close {
                depth -= 1;
                if depth == 0 {
                    return k;
                }
            }
            k += 1;
        }
        t.len()
    }
    fn head_end(t: &[&str], start: usize, stops: &[&str]) -> usize {
        let mut i = start;
        let mut angle = 0usize;
        while i < t.len() {
            match t[i] {
                "(" => i = block(t, i, "(", ")"),
                "[" => i = block(t, i, "[", "]"),
                "<" => angle += 1,
                ">" if !matches!(t.get(i.wrapping_sub(1)), Some(&"-") | Some(&"=")) => {
                    angle = angle.saturating_sub(1)
                }
                x if angle == 0 && stops.contains(&x) => return i,
                _ => {}
            }
            i += 1;
        }
        t.len()
    }
    fn attributes(t: &[&str], i: &mut usize) -> bool {
        let mut skip = false;
        while t.get(*i) == Some(&"#") {
            *i += 1;
            if t.get(*i) == Some(&"!") {
                *i += 1
            }
            if t.get(*i) != Some(&"[") {
                break;
            }
            let end = block(t, *i, "[", "]");
            skip |= t.get(*i + 1..end) == Some(&["cfg", "(", "test", ")"]);
            *i = (end + 1).min(t.len());
        }
        skip
    }
    fn visibility(t: &[&str], i: &mut usize) -> bool {
        if t.get(*i) != Some(&"pub") {
            return false;
        }
        *i += 1;
        if t.get(*i) == Some(&"(") {
            *i = block(t, *i, "(", ")") + 1;
            false
        } else {
            true
        }
    }
    fn fields(t: &[&str]) -> bool {
        let mut i = 0;
        while i < t.len() {
            attributes(t, &mut i);
            let public = visibility(t, &mut i);
            let end = head_end(t, i, &[","]);
            if public && rune(&t[i..end]) {
                return true;
            }
            i = (end + 1).min(t.len());
        }
        false
    }
    fn walk(t: &[&str], exposed: bool) -> bool {
        let mut i = 0;
        while i < t.len() {
            let skip = attributes(t, &mut i);
            let explicit_visibility = t.get(i) == Some(&"pub");
            let public = visibility(t, &mut i) || exposed;
            let start = i;
            if t.get(i..i + 2) == Some(&["extern", "crate"]) {
                let end = t[i..]
                    .iter()
                    .position(|x| *x == ";")
                    .map_or(t.len(), |j| i + j);
                if !skip
                    && t.get(i + 2)
                        .is_some_and(|x| matches!(*x, "rune" | "rune_kit" | "r" | "rk"))
                {
                    return true;
                }
                i = (end + 1).min(t.len());
                continue;
            }
            while matches!(
                t.get(i),
                Some(&"async") | Some(&"unsafe") | Some(&"default") | Some(&"extern")
            ) {
                i += 1;
            }
            if t.get(i) == Some(&"const") && t.get(i + 1) == Some(&"fn") {
                i += 1
            }
            let Some(kind) = t.get(i).copied() else { break };
            if kind == "use" {
                let end = t[i..]
                    .iter()
                    .position(|x| *x == ";")
                    .map_or(t.len(), |j| i + j);
                let head = &t[i..end];
                if !skip
                    && (rune(head)
                        || head
                            .iter()
                            .any(|x| matches!(*x, "rune" | "rune_kit" | "r" | "rk")))
                    && (explicit_visibility
                        || (head != ["use", "rune", "as", "r"]
                            && head != ["use", "rune_kit", "as", "rk"]))
                {
                    return true;
                }
                i = (end + 1).min(t.len());
                continue;
            }
            let stops = match kind {
                "const" | "static" => &["=", ";"] as &[_],
                "type" => &[";"],
                _ => &["{", ";"],
            };
            let end = head_end(t, i, stops);
            let head = &t[start..end];
            let term = t.get(end).copied();
            let trait_impl = kind == "impl"
                && head
                    .iter()
                    .enumerate()
                    .any(|(j, x)| *x == "for" && head.get(j + 1) != Some(&"<"));
            if !skip && (public || kind == "type" || trait_impl) && rune(head) {
                return true;
            }
            match term {
                Some("{") => {
                    let e = block(t, end, "{", "}");
                    let body = &t[end + 1..e];
                    if !skip {
                        let fail = match kind {
                            "struct" if public => fields(body),
                            "enum" if public => rune(body),
                            "mod" | "impl" | "trait" => {
                                walk(body, trait_impl || (kind == "trait" && public))
                            }
                            _ => false,
                        };
                        if fail {
                            return true;
                        }
                    }
                    i = (e + 1).min(t.len());
                }
                Some("=") => {
                    let mut j = end + 1;
                    while j < t.len() && t[j] != ";" {
                        j = match t[j] {
                            "{" => block(t, j, "{", "}"),
                            "(" => block(t, j, "(", ")"),
                            "[" => block(t, j, "[", "]"),
                            _ => j,
                        } + 1;
                    }
                    i = (j + 1).min(t.len());
                }
                _ => i = (end + 1).min(t.len()),
            }
        }
        false
    }
    walk(&source_tokens(source), false)
}

#[test]
fn harness_poll_and_context_are_isolated() {
    fn first(s: &i32, cx: &Ctx) -> Node {
        text(format!(
            "first-{s}-{}-{}",
            cx.system_dark, cx.reduced_motion
        ))
        .key("first")
    }
    fn second(s: &i32, cx: &Ctx) -> Node {
        text(format!(
            "second-{s}-{}-{}",
            cx.system_dark, cx.reduced_motion
        ))
        .key("second")
    }
    let mut a = Harness::new(1, first, (300., 100.), false).with_poll(|s, _, _| {
        *s += 1;
        true
    });
    let mut b = Harness::new(100, second, (300., 100.), true).with_poll(|s, _, _| {
        *s += 10;
        true
    });
    a.poll();
    b.poll();
    a.poll();
    assert_eq!(*a.state(), 3);
    assert_eq!(*b.state(), 110);
    assert_eq!(a.find("first").unwrap().text, "first-3-false-false");
    assert_eq!(b.find("second").unwrap().text, "second-110-true-false");
    b.reduced_motion(true);
    b.frame(0.05);
    a.frame(0.05);
    assert!(b.find("second").unwrap().text.ends_with("true-true"));
    assert!(a.find("first").unwrap().text.ends_with("false-false"));
    assert!(a.find("second").is_none());
    assert!(b.find("first").is_none());
}

#[test]
fn api_neutral_rejects_revision5_import_aliases_and_spaced_paths() {
    let cases = [
        "use rune as q; pub fn leak() -> q::El {}",
        "use r as inner;",
        "pub use rune as r;",
        "pub use rune_kit as rk;",
        "pub use r as inner;",
        "pub extern crate rune as rr;",
        "extern crate rune as q; pub fn leak() -> q::El {}",
        "extern crate rune_kit as q;",
        "pub fn leak() -> r :: El {}",
    ];
    let missed: Vec<_> = cases.into_iter().filter(|s| !api_leaks(s)).collect();
    assert!(missed.is_empty(), "missed revision 5 cases: {missed:?}");
}

#[test]
fn secondary_press_reports_window_point_and_menu_key() {
    let mut h = Harness::new(
        Vec::<[f32; 2]>::new(),
        |_, _| {
            col().w(200.).h(120.).child(
                col()
                    .w(150.)
                    .h(80.)
                    .key("card")
                    .focusable(true)
                    .on_secondary_press(|s: &mut Vec<[f32; 2]>, at, _| s.push(at)),
            )
        },
        (300., 200.),
        false,
    );
    let r = h.find("card").unwrap().rect;
    h.secondary_press("card");
    let [x, y] = h.state()[0];
    assert!(x >= r.x - 0.5 && x <= r.x + r.w + 0.5 && y >= r.y - 0.5 && y <= r.y + r.h + 0.5);
    h.update(|s, _| s.clear());
    h.press("card");
    assert!(h.state().is_empty(), "the primary press must not call it");
    h.key(Key::Tab);
    assert!(h.find("card").unwrap().focused);
    for k in [Key::ContextMenu, Key::ShiftF10] {
        h.update(|s, _| s.clear());
        h.key(k);
        h.frame(0.);
        assert_eq!(h.state().len(), 1, "{k:?}");
        let [x, y] = h.state()[0];
        eq(x, r.x);
        eq(y, r.y + r.h);
    }
}

#[test]
fn layout_direction_mirrors_rows_and_preserves_ltr_islands_and_logical_ax() {
    let h = Harness::new(
        (),
        |_, cx| {
            let theme = Theme::new(cx.system_dark, Accent::Blue);
            col()
                .child(
                    row()
                        .w(260.)
                        .direction(LayoutDirection::Rtl)
                        .child(text("שלום 123").key("rtl-text").w(80.))
                        .child(
                            row()
                                .w(100.)
                                .direction(LayoutDirection::Ltr)
                                .child(text("A").key("island-a").w(40.))
                                .child(text("B").key("island-b").w(40.)),
                        ),
                )
                .child(
                    row()
                        .w(260.)
                        .direction(LayoutDirection::Auto)
                        .child(text("שלום").key("auto-first").w(80.))
                        .child(text("123").key("auto-second").w(80.)),
                )
                .child(
                    row()
                        .w(260.)
                        .direction(LayoutDirection::Rtl)
                        .child(Button::row("rtl-button-a", "ראשון").build(&theme).w(100.))
                        .child(Button::row("rtl-button-b", "שני").build(&theme).w(100.)),
                )
        },
        (640., 480.),
        false,
    );
    assert!(h.find("rtl-text").unwrap().rect.x > h.find("island-a").unwrap().rect.x);
    assert!(h.find("island-a").unwrap().rect.x < h.find("island-b").unwrap().rect.x);
    assert!(h.find("auto-first").unwrap().rect.x > h.find("auto-second").unwrap().rect.x);
    assert_eq!(h.find("rtl-text").unwrap().text, "שלום 123");
    assert_eq!(h.a11y("rtl-button-a").unwrap()["name"], "ראשון");
    assert_eq!(h.a11y("rtl-button-b").unwrap()["name"], "שני");
    assert!(h.find("rtl-button-a").unwrap().rect.x > h.find("rtl-button-b").unwrap().rect.x);
}

#[test]
fn rtl_composition_keeps_tab_order_and_text_field_visual_arrow_movement() {
    struct State {
        edit: TextEdit,
        requests: Vec<&'static str>,
    }
    let mut h = Harness::new(
        State {
            edit: TextEdit::new("אבג"),
            requests: Vec::new(),
        },
        |s, cx| {
            let theme = Theme::new(cx.system_dark, Accent::Blue);
            col()
                .direction(LayoutDirection::Rtl)
                .child(
                    row()
                        .w(240.)
                        .child(
                            Button::row("first", "ראשון")
                                .on_press(|s: &mut State, _| s.requests.push("first"))
                                .build(&theme)
                                .w(100.),
                        )
                        .child(
                            Button::row("second", "שני")
                                .on_press(|s: &mut State, _| s.requests.push("second"))
                                .build(&theme)
                                .w(100.),
                        ),
                )
                .child(
                    TextField::new("rtl-field", &s.edit, false)
                        .label("שם")
                        .on_edit(|s: &mut State| &mut s.edit)
                        .build(&theme),
                )
        },
        (400., 420.),
        false,
    );
    for (key, label) in [("first", "ראשון"), ("second", "שני")] {
        h.key(Key::Tab);
        h.frame(0.);
        assert!(h.find(key).unwrap().focused);
        assert_eq!(h.a11y(key).unwrap()["name"], label);
        h.key(Key::Space);
        h.frame(0.);
    }
    assert_eq!(h.state().requests, ["first", "second"]);
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("rtl-field-input").unwrap().focused);
    h.update(|s, _| {
        s.edit.inner_mut().anchor = 2;
        s.edit.inner_mut().focus = 2;
    });
    h.frame(0.);
    h.key(Key::Left);
    h.frame(0.);
    assert_eq!(h.state().edit.inner().focus, 4);
    h.key(Key::Char('X'));
    h.frame(0.);
    assert_eq!(h.state().edit.text(), "אבXג");
    assert_eq!(h.a11y("rtl-field-input").unwrap()["name"], "שם");
}

#[test]
fn speed_dial_composition_has_host_actions_and_escape_focus_return() {
    #[derive(Default)]
    struct Host {
        open: bool,
        actions: Vec<&'static str>,
        escapes: usize,
    }
    let mut h = Harness::new(
        Host::default(),
        |s, cx| {
            let theme = Theme::new(cx.system_dark, Accent::Blue);
            let mut dial = col()
                .w(200.)
                .gap(8.)
                .on_escape(|s: &mut Host, tx| {
                    if s.open {
                        s.open = false;
                        s.escapes += 1;
                        tx.focus("dial-trigger");
                        true
                    } else {
                        false
                    }
                })
                .child(
                    Button::accent_round("dial-trigger", &icons::MAIS, "Actions")
                        .expanded(s.open)
                        .controls("dial-actions")
                        .on_press(|s: &mut Host, _| s.open = !s.open)
                        .build(&theme),
                );
            if s.open {
                dial = dial.child(
                    col()
                        .key("dial-actions")
                        .role(Role::Group)
                        .label("Actions")
                        .children(["Create", "Search"].into_iter().map(|name| {
                            Button::row(format!("dial-{name}"), name)
                                .on_press(move |s: &mut Host, tx| {
                                    s.actions.push(name);
                                    s.open = false;
                                    tx.focus("dial-trigger");
                                })
                                .build(&theme)
                        })),
                );
            }
            col().child(dial).child(
                Button::row("after", "After")
                    .on_press(|_: &mut Host, _| {})
                    .build(&theme),
            )
        },
        (320., 400.),
        false,
    );
    assert!(h.find("dial-actions").is_none());
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("dial-trigger").unwrap().focused);
    h.key(Key::Escape);
    h.frame(0.);
    assert_eq!(h.state().escapes, 0);
    h.key(Key::Space);
    h.frame(0.);
    assert!(h.state().open);
    assert_eq!(h.a11y("dial-Create").unwrap()["name"], "Create");
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("dial-Create").unwrap().focused);
    h.key(Key::Escape);
    h.frame(0.);
    assert!(!h.state().open);
    assert!(h.find("dial-trigger").unwrap().focused);
    assert!(h.state().actions.is_empty());
    assert_eq!(h.state().escapes, 1);
    h.press("dial-trigger");
    h.frame(1.);
    h.press("dial-Search");
    h.frame(0.);
    assert_eq!(h.state().actions, ["Search"]);
    assert!(!h.state().open);
    assert!(h.find("dial-trigger").unwrap().focused);
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("after").unwrap().focused);
}

#[test]
fn aspect_ratio_preserves_responsive_width_and_content() {
    for width in [160., 320., 640.] {
        let h = Harness::new(
            (),
            |_, _| {
                col().w_full().child(
                    col()
                        .w_full()
                        .max_w(480.)
                        .aspect_ratio(2.)
                        .key("ratio")
                        .center()
                        .child(col().w(40.).h(32.).key("content")),
                )
            },
            (width, 500.),
            false,
        );
        let rect = h.find("ratio").unwrap().rect;
        eq(rect.w, width.min(480.));
        eq(rect.h, rect.w / 2.);
        let child = h.find("content").unwrap().rect;
        assert!(child.x >= rect.x && child.y >= rect.y);
        assert!(child.x + child.w <= rect.x + rect.w);
        assert!(child.y + child.h <= rect.y + rect.h);
    }
}

#[test]
fn aspect_ratio_ignores_invalid_values_and_explicit_dimensions_win() {
    let h = Harness::new(
        (),
        |_, _| {
            col()
                .child(col().w(100.).h(30.).aspect_ratio(2.).key("both"))
                .child(
                    col()
                        .w(100.)
                        .aspect_ratio(f32::NAN)
                        .child(col().h(20.))
                        .key("nan"),
                )
                .child(
                    col()
                        .w(100.)
                        .aspect_ratio(f32::INFINITY)
                        .child(col().h(20.))
                        .key("inf"),
                )
                .child(
                    col()
                        .w(100.)
                        .aspect_ratio(0.)
                        .child(col().h(20.))
                        .key("zero"),
                )
                .child(
                    col()
                        .w(100.)
                        .aspect_ratio(-1.)
                        .child(col().h(20.))
                        .key("negative"),
                )
        },
        (320., 500.),
        false,
    );
    eq(h.find("both").unwrap().rect.h, 30.);
    for key in ["nan", "inf", "zero", "negative"] {
        let rect = h.find(key).unwrap().rect;
        eq(rect.w, 100.);
        eq(rect.h, 20.);
    }
}
