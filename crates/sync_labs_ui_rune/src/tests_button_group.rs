//! C03 ButtonGroup: tree, keyboard, geometry and host-owned states.
use super::*;
use crate::testing::{Harness, Key};
use sync_labs_ui_tokens as tok;

#[derive(Default)]
struct Host {
    pressed: Vec<String>,
    open: bool,
    disabled: bool,
    vertical: bool,
}

fn view(s: &Host, cx: &Ctx) -> Node {
    ButtonGroup::new(
        "g",
        "Exportar",
        &[
            GroupButton::new("save", "Salvar").icon(Ic::Save),
            GroupButton::new("grid", "Grade").icon_only(Ic::LayoutGrid),
            GroupButton::new("off", "Arquivar").disabled(true),
            GroupButton::new("run", "Enviar").pending("Enviando…"),
            GroupButton::new("save", "Repetido"),
            GroupButton::new("", "Sem id"),
            GroupButton::new("more", "Mais formatos")
                .menu(s.open)
                .controls("g-menu"),
        ],
    )
    .vertical(s.vertical)
    .disabled(s.disabled)
    .on_press(|h: &mut Host, id, _| {
        h.pressed.push(id.to_owned());
        if id == "more" {
            h.open = !h.open;
        }
    })
    .build(&Theme::new(cx.system_dark, Accent::Blue))
}

fn states(h: &Harness<Host>, key: &str) -> Vec<String> {
    h.a11y(key).unwrap()["states"]
        .as_array()
        .map(|a| a.iter().map(|s| s.as_str().unwrap().to_owned()).collect())
        .unwrap_or_default()
}

#[test]
fn button_group_tree_names_every_action_and_its_state() {
    let h = Harness::new(Host::default(), view, (640., 200.), false);
    let g = h.a11y("g").unwrap();
    assert_eq!(g["role"], "group", "{g}");
    assert_eq!(g["name"], "Exportar");
    assert_eq!(g["orientation"], "horizontal");
    for (key, name) in [
        ("g-save", "Salvar"),
        ("g-grid", "Grade"),
        ("g-off", "Arquivar"),
        ("g-run", "Enviar"),
        ("g-more", "Mais formatos"),
    ] {
        let a = h.a11y(key).unwrap();
        assert_eq!(a["role"], "button", "{a}");
        assert_eq!(a["name"], name, "{a}");
    }
    // Repeated and empty ids are dropped; decorative icons stay out of the tree.
    assert!(h.find("g-").is_none());
    assert_eq!(
        h.all().iter().filter(|f| f.key == "g-save").count(),
        1,
        "first occurrence wins"
    );
    assert!(h.a11y("g-save-icon").is_none());
    assert!(h.find("g-grid-label").is_none(), "icon-only shows no label");
    assert!(
        h.find("g-more-label").is_none(),
        "a bare menu shows only its chevron"
    );
    assert!(h.find("g-more-chevron").is_some());
    assert!(states(&h, "g-off").contains(&"disabled".to_owned()));
    let run = h.a11y("g-run").unwrap();
    assert_eq!(run["description"], "Enviando…", "{run}");
    assert!(h.find("g-run-spinner").is_some() && h.a11y("g-run-spinner").is_none());
    assert!(h.find("g-run-icon").is_none(), "the arc replaces the icon");
    let more = h.a11y("g-more").unwrap();
    assert_eq!(more["hasPopup"], "menu", "{more}");
    assert!(states(&h, "g-more").contains(&"collapsed".to_owned()));
    assert!(more.get("controls").is_none(), "controls only while open");
}

#[test]
fn button_group_keyboard_and_pointer_press_enabled_items_only() {
    let mut h = Harness::new(Host::default(), view, (640., 200.), false);
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("g-save").unwrap().focused);
    h.key(Key::Space);
    h.frame(0.);
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("g-grid").unwrap().focused);
    h.key(Key::Enter);
    h.frame(0.);
    // Disabled is skipped; pending keeps its Tab stop but ignores the press.
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("g-run").unwrap().focused);
    h.key(Key::Enter);
    h.frame(0.);
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("g-more").unwrap().focused);
    h.key(Key::Space);
    h.frame(0.);
    h.press("g-off");
    assert_eq!(h.state().pressed, ["save", "grid", "more"]);
    assert!(h.state().open);
    assert!(states(&h, "g-more").contains(&"expanded".to_owned()));
    h.press("g-more");
    assert!(!h.state().open);
}

#[test]
fn button_group_attaches_items_with_concentric_corners_and_never_clips() {
    let h = Harness::new(Host::default(), view, (640., 200.), false);
    let group = h.inspect("g").unwrap();
    assert!(!group.clips, "a clipping group would cut the focus rings");
    let inner = tok::RADIUS.control - 1.;
    let save = h.find("g-save").unwrap().rect;
    let grid = h.find("g-grid").unwrap().rect;
    let more = h.find("g-more").unwrap().rect;
    assert!(save.w < 160., "a text item fits its label: {}", save.w);
    // Icon-only and the bare split end: a 32 pt square (plus at most the leading hairline).
    let square = tok::SIZE.round_button - 0.5..=tok::SIZE.round_button + 1.5;
    assert!(square.contains(&grid.w), "{grid:?}");
    assert!(square.contains(&more.w), "{more:?}");
    for r in [save, grid, more] {
        assert!(r.h >= tok::SIZE.round_button - 0.5, "{r:?}");
        assert!((r.y - save.y).abs() <= 0.5, "one row");
    }
    // Attached: each next item starts where the previous ends.
    assert!(
        (grid.x - (save.x + save.w)).abs() <= 0.5,
        "{save:?} {grid:?}"
    );
    assert!((h.inspect("g-save").unwrap().radius - inner).abs() <= 0.01);
    assert!(h.inspect("g-grid").unwrap().radius.abs() <= 0.01);
}

#[test]
fn button_group_vertical_and_disabled_group() {
    let mut h = Harness::new(
        Host {
            vertical: true,
            ..Host::default()
        },
        view,
        (640., 400.),
        false,
    );
    assert_eq!(h.a11y("g").unwrap()["orientation"], "vertical");
    let save = h.find("g-save").unwrap().rect;
    let grid = h.find("g-grid").unwrap().rect;
    assert!((save.x - grid.x).abs() <= 0.5 && (save.w - grid.w).abs() <= 0.5);
    assert!(
        (grid.y - (save.y + save.h)).abs() <= 0.5,
        "{save:?} {grid:?}"
    );
    h.update(|s, _| s.disabled = true);
    h.frame(0.);
    assert!(states(&h, "g").contains(&"disabled".to_owned()));
    for key in ["g-save", "g-grid", "g-more"] {
        assert!(states(&h, key).contains(&"disabled".to_owned()), "{key}");
    }
    h.key(Key::Tab);
    h.frame(0.);
    h.press("g-save");
    assert!(h.state().pressed.is_empty());
    assert!(!h.find("g-save").unwrap().focused);
}

// State = index in `Theme::ALL`; the view is a plain fn, so the theme travels in the state.
fn themed(i: &usize, _: &Ctx) -> Node {
    ButtonGroup::new(
        "g",
        "Exportar",
        &[
            GroupButton::new("save", "Salvar").icon(Ic::Save),
            GroupButton::new("off", "Arquivar").disabled(true),
        ],
    )
    .build(&Theme::ALL[*i])
}

#[test]
fn button_group_keeps_names_in_every_theme() {
    for i in 0..Theme::ALL.len() {
        let h = Harness::new(i, themed, (360., 200.), false);
        assert_eq!(h.a11y("g").unwrap()["name"], "Exportar", "theme {i}");
        assert_eq!(h.a11y("g-save").unwrap()["name"], "Salvar", "theme {i}");
        assert_eq!(h.a11y("g-off").unwrap()["name"], "Arquivar", "theme {i}");
    }
}
