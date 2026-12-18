use super::*;
use crate::testing::{Harness, Key};

struct Host {
    width: f32,
    pressed: Vec<&'static str>,
}

fn view(host: &Host, cx: &Ctx) -> Node {
    let theme = Theme::new(cx.system_dark, Accent::Blue);
    col().child(
        Masonry::new("masonry", "Cards", host.width, 150.)
            .items(
                [("a", 140.), ("b", 80.), ("c", 100.), ("d", 60.)]
                    .into_iter()
                    .map(|(id, height)| {
                        MasonryItem::new(
                            id,
                            id,
                            height,
                            Button::row(format!("{id}-button"), id)
                                .on_press(move |host: &mut Host, _| host.pressed.push(id))
                                .build(&theme),
                        )
                    }),
            )
            .build(),
    )
}

#[test]
fn masonry_packs_shortest_columns_and_reflows_in_host_order() {
    let mut h = Harness::new(
        Host {
            width: 340.,
            pressed: Vec::new(),
        },
        view,
        (640., 600.),
        false,
    );
    let a = h.find("masonry-a").unwrap().rect;
    let b = h.find("masonry-b").unwrap().rect;
    let c = h.find("masonry-c").unwrap().rect;
    let d = h.find("masonry-d").unwrap().rect;
    assert_eq!(h.a11y("masonry").unwrap()["role"], "list");
    assert_eq!(h.a11y("masonry-a").unwrap()["role"], "list-item");
    assert_eq!(h.a11y("masonry-a").unwrap()["name"], "a");
    assert_eq!(a.y, b.y);
    assert!(b.x > a.x && b.x + b.w <= 340.1);
    assert_eq!(c.x, b.x);
    assert!(c.y >= b.y + b.h);
    assert_eq!(d.x, a.x);
    assert!(d.y >= a.y + a.h);
    assert_eq!(a.h, 140.);
    assert_eq!(b.h, 80.);
    let grid = h.find("masonry").unwrap().rect;
    assert_eq!(grid.w, 340.);
    assert!((grid.h - (d.y + d.h - grid.y).max(c.y + c.h - grid.y)).abs() < 0.1);
    for id in ["a-button", "b-button"] {
        h.key(Key::Tab);
        h.frame(0.);
        assert!(h.find(id).unwrap().focused, "{id}");
    }
    h.update(|host, _| host.width = 170.);
    h.frame(1.);
    assert!(h.find("b-button").unwrap().focused);
    let mut bottom = 0.;
    for id in ["a", "b", "c", "d"] {
        let item = h.find(&format!("masonry-{id}")).unwrap().rect;
        assert!(
            (item.x - 0.).abs() < 0.1 && (item.w - 170.).abs() < 0.1,
            "{item:?}"
        );
        assert!(item.y >= bottom - 0.1, "{item:?}");
        bottom = item.y + item.h;
    }
    for id in ["c-button", "d-button"] {
        h.key(Key::Tab);
        h.frame(0.);
        assert!(h.find(id).unwrap().focused, "{id}");
    }
    h.key(Key::Space);
    h.frame(0.);
    assert_eq!(h.state().pressed, ["d"]);
}

#[test]
fn masonry_empty_invalid_and_duplicate_items() {
    let h = Harness::new(
        (),
        |_, _| {
            col().child(
                Masonry::new("m", "Empty", f32::NAN, f32::INFINITY)
                    .items([
                        MasonryItem::new("one", "", f32::NAN, col()),
                        MasonryItem::new("one", "Duplicate", 90., col()),
                        MasonryItem::new(" ", "Blank", 10., col()),
                    ])
                    .build(),
            )
        },
        (320., 400.),
        true,
    );
    assert_eq!(h.a11y("m").unwrap()["name"], "Empty");
    assert_eq!(h.a11y("m-one").unwrap()["name"], "one");
    assert_eq!(h.all().iter().filter(|item| item.key == "m-one").count(), 1);
    assert!(h.find("m- ").is_none());
    let rect = h.find("m-one").unwrap().rect;
    assert_eq!(rect.w, 0.);
    assert_eq!(rect.h, 0.);
}
