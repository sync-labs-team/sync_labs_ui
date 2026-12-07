//! C03/C04 composition-first proof. Each requirement is one predicate, run twice: on plain
//! composition with the existing public API (it must report the gap) and on the new component
//! (it must pass). Drop a new component and the first half goes green-to-red here, which is
//! the red proof the plan asked for.
use super::*;
use crate::testing::Harness;

type Check = Result<(), String>;

fn theme(cx: &Ctx) -> Theme {
    Theme::new(cx.system_dark, Accent::Blue)
}

fn plain_group(_: &(), cx: &Ctx) -> Node {
    let t = theme(cx);
    row()
        .key("align")
        .role(Role::Group)
        .label("Alinhamento")
        .child(Button::row("align-left", "Esquerda").build(&t))
        .child(Button::row("align-center", "Centro").build(&t))
}

fn real_group(_: &(), cx: &Ctx) -> Node {
    ButtonGroup::new(
        "align",
        "Alinhamento",
        &[
            GroupButton::new("left", "Esquerda"),
            GroupButton::new("center", "Centro"),
        ],
    )
    .build(&theme(cx))
}

fn plain_field(s: &TextEdit, cx: &Ctx) -> Node {
    let t = theme(cx);
    row()
        .key("price")
        .child(text("R$"))
        .child(
            TextField::new("price-field", s, false)
                .label("Preço")
                .build(&t),
        )
        .child(Button::icon("price-clear", &icons::MAIS, "Limpar").build(&t))
}

fn real_field(s: &TextEdit, cx: &Ctx) -> Node {
    InputGroup::new("price", "Preço", s)
        .prefix("R$")
        .action("Limpar", Some(Ic::Close))
        .build(&theme(cx))
}

fn segments_fit_label(h: &Harness<()>, first: &str) -> Check {
    let w = h.find(first).unwrap().rect.w;
    (w < 200.)
        .then_some(())
        .ok_or(format!("segment takes {w} of 640"))
}

fn group_has_orientation(h: &Harness<()>) -> Check {
    let a = h.a11y("align").unwrap();
    (a["orientation"] == "horizontal")
        .then_some(())
        .ok_or(format!("no orientation: {a}"))
}

fn prefix_is_description(h: &Harness<TextEdit>, input: &str) -> Check {
    let a = h.a11y(input).unwrap();
    (a["description"] == "R$")
        .then_some(())
        .ok_or(format!("prefix not read: {a}"))
}

fn action_inside_surface(h: &Harness<TextEdit>, action: &str, surface: &str) -> Check {
    let (f, b) = (h.find(surface).unwrap().rect, h.find(action).unwrap().rect);
    (b.x >= f.x && b.x + b.w <= f.x + f.w)
        .then_some(())
        .ok_or(format!("action {b:?} outside surface {f:?}"))
}

fn group(f: fn(&(), &Ctx) -> Node) -> Harness<()> {
    Harness::new((), f, (640., 120.), false)
}

fn field(f: fn(&TextEdit, &Ctx) -> Node) -> Harness<TextEdit> {
    Harness::new(TextEdit::new(""), f, (360., 120.), false)
}

#[test]
fn composition_alone_cannot_close_c03() {
    let h = group(plain_group);
    assert!(segments_fit_label(&h, "align-left").is_err());
    assert!(group_has_orientation(&h).is_err());
}

#[test]
fn button_group_closes_c03() {
    let h = group(real_group);
    segments_fit_label(&h, "align-left").unwrap();
    group_has_orientation(&h).unwrap();
}

#[test]
fn composition_alone_cannot_close_c04() {
    let h = field(plain_field);
    assert!(prefix_is_description(&h, "price-field-input").is_err());
    assert!(action_inside_surface(&h, "price-clear", "price-field").is_err());
}

#[test]
fn input_group_closes_c04() {
    let h = field(real_field);
    prefix_is_description(&h, "price-input").unwrap();
    // the group key owns the surface; the action key is "<group>-action" (see input_group.rs)
    action_inside_surface(&h, "price-action", "price").unwrap();
}
