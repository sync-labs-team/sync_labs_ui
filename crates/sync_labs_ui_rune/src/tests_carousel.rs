use super::*;
use crate::testing::{Harness, Key};

struct Host {
    selected: String,
    requests: Vec<String>,
    accept: bool,
}

fn view(host: &Host, cx: &Ctx) -> Node {
    Carousel::new("carousel", "Gallery", Some(&host.selected))
        .slides([
            CarouselSlide::new(
                "a",
                "First",
                text("First slide").key("first-content").h(30.),
            ),
            CarouselSlide::new(
                "b",
                "Second",
                text("Second slide").key("second-content").h(110.),
            ),
            CarouselSlide::new("a", "Repeated", text("Duplicate")),
            CarouselSlide::new("  ", "Blank", text("Invalid")),
        ])
        .on_select(|s: &mut Host, id, _| {
            s.requests.push(id.into());
            if s.accept {
                s.selected = id.into();
            }
        })
        .build(&Theme::new(cx.system_dark, Accent::Blue))
}

#[test]
fn carousel_host_selection_keyboard_focus_and_cycle() {
    let mut h = Harness::new(
        Host {
            selected: "a".into(),
            requests: Vec::new(),
            accept: true,
        },
        view,
        (320., 420.),
        false,
    );
    assert_eq!(h.a11y("carousel").unwrap()["name"], "Gallery");
    assert_eq!(h.a11y("carousel").unwrap()["role"], "group");
    assert_eq!(h.a11y("carousel-slide").unwrap()["name"], "First");
    assert_eq!(h.find("carousel-position").unwrap().text, "1 / 2");
    assert!(h.find("first-content").is_some());
    assert!(h.find("second-content").is_none());
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("carousel-prev").unwrap().focused);
    h.key(Key::Space);
    h.frame(0.);
    assert_eq!(h.state().selected, "b");
    assert!(h.find("carousel-prev").unwrap().focused);
    let second = h.find("second-content").unwrap();
    assert!(!second.moving, "inserted slide is moving: {second:?}");
    assert!(
        (second.rect.h - 110.).abs() < 0.1,
        "inserted slide geometry: {second:?}"
    );
    assert!(!h.find("carousel-slide").unwrap().moving);
    assert!(!h.all().iter().any(|item| item.key == "first-content"));
    h.key(Key::Tab);
    h.frame(0.);
    assert!(h.find("carousel-next").unwrap().focused);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().selected, "a");
    assert!(h.find("carousel-next").unwrap().focused);
    assert_eq!(h.state().requests, ["b", "a"]);
    h.press("carousel-next");
    assert_eq!(h.state().selected, "b");
}

#[test]
fn carousel_rejected_selection_and_inert_invalid_cases() {
    let mut h = Harness::new(
        Host {
            selected: "a".into(),
            requests: Vec::new(),
            accept: false,
        },
        view,
        (320., 420.),
        true,
    );
    h.press("carousel-next");
    assert_eq!(h.state().requests, ["b"]);
    assert_eq!(h.state().selected, "a");
    assert!(h.find("first-content").is_some());
    for (selected, count, callback) in [
        (None, 0, true),
        (Some("unknown"), 2, true),
        (Some("a"), 1, true),
        (Some("a"), 2, false),
    ] {
        let mut h = Harness::new(
            (selected, count, callback),
            |(selected, count, callback), cx| {
                let carousel = Carousel::new("c", "Gallery", *selected).slides(
                    [
                        CarouselSlide::new("a", "One", text("One")),
                        CarouselSlide::new("b", "Two", text("Two")),
                    ]
                    .into_iter()
                    .take(*count),
                );
                let carousel = if *callback {
                    carousel.on_select(|_: &mut (Option<&str>, usize, bool), _, _| {
                        panic!("navigation disabled")
                    })
                } else {
                    carousel
                };
                carousel.build(&Theme::new(cx.system_dark, Accent::Blue))
            },
            (320., 400.),
            false,
        );
        for button in ["c-prev", "c-next"] {
            assert!(
                h.a11y(button).unwrap()["states"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|s| s == "disabled")
            );
        }
        assert_eq!(h.find("c-slide").is_some(), selected == Some("a"));
        h.press("c-prev");
        h.press("c-next");
    }
}

#[test]
fn carousel_shared_child_key_updates_host_content_and_handler() {
    let mut h = Harness::new(
        Host {
            selected: "a".into(),
            requests: Vec::new(),
            accept: true,
        },
        |host, cx| {
            let theme = Theme::new(cx.system_dark, Accent::Blue);
            Carousel::new("carousel", "Gallery", Some(&host.selected))
                .slides([
                    CarouselSlide::new(
                        "a",
                        "First",
                        Button::row("same", "First action")
                            .on_press(|s: &mut Host, _| s.requests.push("first".into()))
                            .build(&theme),
                    ),
                    CarouselSlide::new(
                        "b",
                        "Second",
                        Button::row("same", "Second action")
                            .on_press(|s: &mut Host, _| s.requests.push("second".into()))
                            .build(&theme),
                    ),
                ])
                .build(&theme)
        },
        (320., 400.),
        false,
    );
    h.update(|host, _| host.selected = "b".into());
    h.frame(0.);
    assert_eq!(h.a11y("same").unwrap()["name"], "Second action");
    assert_eq!(h.all().iter().filter(|item| item.key == "same").count(), 1);
    h.press("same");
    assert_eq!(h.state().requests, ["second"]);
}

#[test]
fn carousel_first_slide_appears_without_motion_after_invalid_selection() {
    let mut h = Harness::new(
        Host {
            selected: "unknown".into(),
            requests: Vec::new(),
            accept: true,
        },
        view,
        (320., 420.),
        false,
    );
    assert!(h.find("carousel-slide").is_none());
    h.update(|s, _| s.selected = "a".into());
    h.frame(0.);
    let slide = h.find("carousel-slide").unwrap();
    assert!(
        !slide.moving && (slide.opacity - 1.).abs() < 0.01,
        "{slide:?}"
    );
    let content = h.find("first-content").unwrap();
    assert!(
        !content.moving && (content.opacity - 1.).abs() < 0.01,
        "{content:?}"
    );
    h.update(|s, _| s.selected = "unknown".into());
    h.frame(0.);
    assert!(
        !h.all()
            .iter()
            .any(|item| item.key == "carousel-slide" || item.key == "first-content")
    );
}
