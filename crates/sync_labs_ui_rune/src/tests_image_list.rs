use super::*;
use crate::testing::Harness;

#[test]
fn image_list_bounds_grid_and_exposes_host_labels() {
    for width in [100., 420.] {
        let h = Harness::new(
            width,
            |width, cx| {
                col().child(
                    ImageList::new("gallery", "Gallery", *width, 180.)
                        .items([
                            ImageItem::new("a", "First image", col().h(60.).key("image-a")),
                            ImageItem::new("b", "", col().h(60.)),
                            ImageItem::new("a", "Duplicate", col().h(60.)),
                            ImageItem::new("", "Missing ID", col().h(60.)),
                        ])
                        .build(&Theme::new(cx.system_dark, Accent::Blue)),
                )
            },
            (640., 500.),
            false,
        );
        assert_eq!(h.a11y("gallery").unwrap()["name"], "Gallery");
        assert_eq!(h.a11y("gallery").unwrap()["role"], "list");
        assert_eq!(h.find("gallery").unwrap().rect.w, width);
        let a = h.find("gallery-a").unwrap().rect;
        let b = h.find("gallery-b").unwrap().rect;
        assert!(a.x >= 0. && a.x + a.w <= width + 0.1);
        assert!(b.x >= 0. && b.x + b.w <= width + 0.1);
        if width < 180. {
            assert!(b.y >= a.y + a.h);
        } else {
            assert!((a.y - b.y).abs() < 0.1);
            assert!(b.x >= a.x + a.w);
        }
        assert_eq!(h.a11y("gallery-a").unwrap()["role"], "list-item");
        assert_eq!(h.a11y("gallery-a").unwrap()["name"], "First image");
        assert!(h.find("gallery-").is_none());
        assert_eq!(h.a11y("gallery-b").unwrap()["name"], "b");
        assert!(h.a11y("image-a").is_none());
        assert_eq!(
            h.all()
                .iter()
                .filter(|item| item.key == "gallery-a")
                .count(),
            1
        );
    }
}

#[test]
fn image_list_empty_and_nonfinite_width() {
    let h = Harness::new(
        (),
        |_, cx| {
            col().child(
                ImageList::new("gallery", "Empty", f32::INFINITY, f32::NAN)
                    .build(&Theme::new(cx.system_dark, Accent::Blue)),
            )
        },
        (320., 400.),
        true,
    );
    assert_eq!(h.a11y("gallery").unwrap()["name"], "Empty");
    assert_eq!(h.find("gallery").unwrap().rect.w, 0.);
}

#[test]
fn image_list_whitespace_id_and_long_token_fit() {
    const LONG: &str = "AnUnbrokenImageCaptionWithManyCharactersAndNoWordBreaksOrSpaces";
    let h = Harness::new(
        (),
        |_, cx| {
            col().child(
                ImageList::new("gallery", "Gallery", 100., 180.)
                    .items([
                        ImageItem::new("a", LONG, col().h(60.)),
                        ImageItem::new("  ", "", col().h(60.)),
                    ])
                    .build(&Theme::new(cx.system_dark, Accent::Blue)),
            )
        },
        (640., 500.),
        false,
    );
    let item = h.find("gallery-a").unwrap().rect;
    let caption = h.inspect_text(LONG).unwrap().rect;
    assert!(
        caption[0] + caption[2] <= item.x + item.w + 0.5,
        "{caption:?} {item:?}"
    );
    assert!(
        caption[1] + caption[3] <= item.y + item.h + 0.5,
        "{caption:?} {item:?}"
    );
    assert!(caption[3] > 30., "{caption:?}");
    assert!(h.a11y("gallery-  ").is_none());
}
