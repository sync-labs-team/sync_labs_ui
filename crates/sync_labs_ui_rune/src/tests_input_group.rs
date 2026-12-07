//! C04 InputGroup: addons inside the surface, read with the field; host-owned states.
use super::*;
use crate::testing::{Harness, Key};

struct Host {
    edit: TextEdit,
    cleared: u32,
    sent: u32,
    pending: bool,
    error: bool,
    disabled: bool,
}
impl Default for Host {
    fn default() -> Self {
        Self {
            edit: TextEdit::new("1250"),
            cleared: 0,
            sent: 0,
            pending: false,
            error: false,
            disabled: false,
        }
    }
}

fn view(s: &Host, cx: &Ctx) -> Node {
    let mut g = InputGroup::new("price", "Preço", &s.edit)
        .prefix("R$")
        .suffix(",00")
        .action("Limpar preço", Some(Ic::Close))
        .on_action(|h: &mut Host, _| {
            h.cleared += 1;
            h.edit = TextEdit::new("");
        })
        .on_edit(|h: &mut Host| &mut h.edit)
        .on_submit(|h: &mut Host, _| h.sent += 1)
        .disabled(s.disabled);
    if s.pending {
        g = g.pending("Conferindo…");
    }
    if s.error {
        g = g.error("Valor acima do limite");
    }
    g.build(&Theme::new(cx.system_dark, Accent::Blue))
}

fn states<S>(h: &Harness<S>, key: &str) -> Vec<String> {
    h.a11y(key).unwrap()["states"]
        .as_array()
        .map(|a| a.iter().map(|s| s.as_str().unwrap().to_owned()).collect())
        .unwrap_or_default()
}

fn host(f: impl FnOnce(&mut Host)) -> Harness<Host> {
    let mut s = Host::default();
    f(&mut s);
    Harness::new(s, view, (360., 200.), false)
}

#[test]
fn input_group_reads_prefix_and_suffix_with_the_field() {
    let h = host(|_| {});
    let input = h.a11y("price-input").unwrap();
    assert_eq!(input["name"], "Preço", "{input}");
    assert_eq!(input["description"], "R$ · ,00", "{input}");
    // The addons are drawn, but read once, through the description.
    assert!(h.find("price-prefix").is_some() && h.a11y("price-prefix").is_none());
    assert!(h.find("price-suffix").is_some() && h.a11y("price-suffix").is_none());
    let action = h.a11y("price-action").unwrap();
    assert_eq!(action["role"], "button", "{action}");
    assert_eq!(action["name"], "Limpar preço");
}

#[test]
fn input_group_keeps_addons_inside_one_surface_with_a_real_target() {
    let h = host(|_| {});
    let field = h.find("price").unwrap().rect;
    let input = h.find("price-input").unwrap().rect;
    for key in ["price-prefix", "price-suffix", "price-action"] {
        let r = h.find(key).unwrap().rect;
        assert!(
            r.x >= field.x && r.x + r.w <= field.x + field.w + 0.5,
            "{key} {r:?} outside {field:?}"
        );
    }
    let prefix = h.find("price-prefix").unwrap().rect;
    let action = h.find("price-action").unwrap().rect;
    assert!(
        prefix.x + prefix.w <= input.x + 0.5,
        "prefix before the input"
    );
    assert!(
        action.x >= input.x + input.w - 0.5,
        "action after the input"
    );
    assert!(action.w >= 24. && action.h >= 24., "{action:?}");
    // The action does not grow the single-line field.
    let plain = Harness::new(
        TextEdit::new(""),
        |s, cx| {
            TextField::new("plain", s, false)
                .label("Preço")
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 200.),
        false,
    );
    assert!((field.h - plain.find("plain").unwrap().rect.h).abs() <= 0.5);
}

#[test]
fn input_group_tab_order_action_and_submit() {
    let mut h = host(|_| {});
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("price-input").unwrap().focused);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().sent, 1);
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("price-action").unwrap().focused);
    h.key(Key::Space);
    h.frame(0.);
    assert_eq!(h.state().cleared, 1);
    assert!(h.state().edit.text().is_empty());
}

#[test]
fn input_group_pending_error_and_disabled_are_in_the_tree() {
    let mut h = host(|s| s.pending = true);
    assert!(states(&h, "price-input").contains(&"read-only".to_owned()));
    assert_eq!(h.find("price-sending").unwrap().text, "Conferindo…");
    assert!(states(&h, "price-action").contains(&"disabled".to_owned()));
    h.press("price-action");
    assert_eq!(h.state().cleared, 0);

    let h = host(|s| s.error = true);
    let input = h.a11y("price-input").unwrap();
    assert!(states(&h, "price-input").contains(&"invalid".to_owned()));
    assert_eq!(input["description"], "R$ · ,00 · Valor acima do limite");
    assert_eq!(h.a11y("price-error").unwrap()["role"], "alert");
    assert_eq!(
        h.state().edit.text(),
        "1250",
        "the error never clears the text"
    );

    let mut h = host(|s| s.disabled = true);
    assert!(states(&h, "price-input").contains(&"disabled".to_owned()));
    assert!(states(&h, "price-action").contains(&"disabled".to_owned()));
    h.key(Key::Tab);
    h.frame(0.);
    assert!(!h.find("price-input").unwrap().focused);
    assert!(!h.find("price-action").unwrap().focused);
}

#[test]
fn input_group_multiline_keeps_addons_and_rows() {
    let h = Harness::new(
        TextEdit::new("Linha 1\nLinha 2"),
        |s, cx| {
            InputGroup::new("note", "Nota", s)
                .icon(Ic::Text)
                .action("Enviar", None)
                .multiline(2, 4)
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 300.),
        false,
    );
    assert!(h.find("note-rows").is_some());
    assert!(
        h.a11y("note-icon").is_none(),
        "the start icon is decorative"
    );
    // No handler: the text action is shown but not offered.
    assert!(states(&h, "note-action").contains(&"disabled".to_owned()));
    assert_eq!(h.a11y("note-action").unwrap()["name"], "Enviar");
}

#[test]
fn input_group_action_without_label_still_has_a_name() {
    let h = Harness::new(
        TextEdit::new(""),
        |s, cx| {
            InputGroup::new("q", "Busca", s)
                .action("  ", Some(Ic::Close))
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 200.),
        false,
    );
    let name = h.a11y("q-action").unwrap()["name"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(!name.trim().is_empty(), "unnamed action");
}

// State = index in `Theme::ALL`; the view is a plain fn, so the theme travels in the state.
fn themed(i: &usize, _: &Ctx) -> Node {
    let edit = TextEdit::new("1250");
    InputGroup::new("price", "Preço", &edit)
        .prefix("R$")
        .suffix(",00")
        .action("Limpar preço", Some(Ic::Close))
        .on_action(|_: &mut usize, _| {})
        .build(&Theme::ALL[*i])
}

#[test]
fn input_group_keeps_names_and_description_in_every_theme() {
    for i in 0..Theme::ALL.len() {
        let h = Harness::new(i, themed, (360., 200.), false);
        let input = h.a11y("price-input").unwrap();
        assert_eq!(input["name"], "Preço", "theme {i}");
        assert_eq!(input["description"], "R$ · ,00", "theme {i}");
        assert_eq!(
            h.a11y("price-action").unwrap()["name"],
            "Limpar preço",
            "theme {i}"
        );
    }
}

// Effective alpha of an element: its opacity and its layer opacity, ancestors included.
fn alpha<S: 'static>(h: &Harness<S>, key: &str) -> f32 {
    let e = h.inspect(key).unwrap();
    e.opacity * e.layer_opacity
}

#[test]
fn input_group_focus_on_the_action_draws_only_the_action_ring() {
    let mut h = host(|_| {});
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("price-input").unwrap().focused);
    // Accepted field ring: 2 pt, 1 pt outside the surface.
    assert_eq!(
        h.rings_around("price", 2., 3.),
        1,
        "field ring on the input"
    );
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("price-action").unwrap().focused);
    assert_eq!(
        h.rings_around("price", 2., 3.),
        0,
        "no field ring on the action"
    );
    assert!(
        h.rings_around("price-action", 3., 3.) >= 1,
        "the action ring stays"
    );
}

#[test]
fn input_group_dims_once_so_the_action_matches_the_text() {
    let eq = |a: f32, b: f32, what: &str| assert!((a - b).abs() < 0.01, "{what}: {a} vs {b}");
    let h = host(|s| s.disabled = true);
    eq(
        alpha(&h, "price-action"),
        alpha(&h, "price-prefix"),
        "disabled",
    );
    eq(
        alpha(&h, "price-action"),
        crate::icons::DISABLED_OPACITY,
        "disabled value",
    );
    let h = host(|s| s.pending = true);
    eq(
        alpha(&h, "price-action"),
        alpha(&h, "price-prefix"),
        "pending",
    );
    eq(
        alpha(&h, "price-action"),
        crate::text_field::LOCKED_OPACITY,
        "pending value",
    );
}

#[test]
fn input_group_always_shows_the_host_error() {
    for (name, set) in [
        (
            "disabled",
            (|s: &mut Host| s.disabled = true) as fn(&mut Host),
        ),
        ("pending", |s: &mut Host| s.pending = true),
    ] {
        let h = host(|s| {
            set(s);
            s.error = true;
        });
        let input = h.a11y("price-input").unwrap();
        assert_eq!(h.a11y("price-error").unwrap()["role"], "alert", "{name}");
        assert!(
            states(&h, "price-input").contains(&"invalid".to_owned()),
            "{name}"
        );
        assert_eq!(
            input["description"], "R$ · ,00 · Valor acima do limite",
            "{name}"
        );
        assert_eq!(h.state().edit.text(), "1250", "{name}: text kept");
    }
}
