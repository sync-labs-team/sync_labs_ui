use super::*;
use crate::testing::Harness;

fn preset(p: Preset, dark: bool) -> Theme {
    Theme::new(dark, Accent::Blue).with_color_theme(ColorTheme::Preset(p))
}

/// The app keeps `Appearance` in its state and resolves it from what Rune reports each frame.
fn view(prefs: &Appearance, ctx: &Ctx) -> Node {
    let t = prefs.resolve(ctx.system_appearance());
    col()
        .fill(t.tone().page)
        .child(text(t.color_theme().key()).key("resolved"))
        .child(text(if t.dark() { "dark" } else { "light" }).key("mode"))
}

#[test]
fn appearance_follows_rune_system_dark_and_increased_contrast() {
    let prefs = Appearance {
        light: preset(Preset::Tritan, false),
        dark: preset(Preset::Dimmed, true),
        ..Appearance::default()
    };
    let read = |h: &Harness<Appearance>| {
        (
            h.find("resolved").unwrap().text,
            h.find("mode").unwrap().text,
        )
    };
    let mut night = Harness::new(prefs, view, (320., 200.), true);
    assert_eq!(read(&night), ("preset-dimmed".into(), "dark".into()));
    night.increased_contrast(true);
    night.frame(0.);
    assert_eq!(
        read(&night),
        ("preset-dimmed-high-contrast".into(), "dark".into())
    );
    night.increased_contrast(false);
    night.frame(0.);
    assert_eq!(read(&night).0, "preset-dimmed");

    let day = Harness::new(prefs, view, (320., 200.), false);
    assert_eq!(read(&day), ("preset-tritan".into(), "light".into()));
}

#[test]
fn every_preset_builds_a_kit_and_tone() {
    for p in Preset::ALL {
        for dark in [false, true] {
            let t = preset(p, dark);
            assert!(Theme::ALL.contains(&t));
            assert!(std::ptr::eq(theme::kit(&t), theme::kit(&t)));
            assert_eq!(t.tone().page, t.with_accent(Accent::Ember).tone().page);
        }
    }
}

#[test]
fn system_contrast_takes_own_bases_to_their_own_high_contrast() {
    let prefs = Appearance {
        light: Theme::new(false, Accent::SyncLabs).with_color_theme(ColorTheme::SyncLabs),
        ..Appearance::default()
    };
    let mut night = Harness::new(prefs, view, (320., 200.), true);
    night.increased_contrast(true);
    night.frame(0.);
    assert_eq!(
        night.find("resolved").unwrap().text,
        "standard-high-contrast"
    );
    let mut day = Harness::new(prefs, view, (320., 200.), false);
    day.increased_contrast(true);
    day.frame(0.);
    assert_eq!(
        day.find("resolved").unwrap().text,
        "sync-labs-high-contrast"
    );
    for base in [
        ColorTheme::StandardHighContrast,
        ColorTheme::SyncLabsHighContrast,
    ] {
        for dark in [false, true] {
            for accent in Accent::ALL {
                let t = Theme::new(dark, accent).with_color_theme(base);
                assert!(Theme::ALL.contains(&t));
                assert!(std::ptr::eq(theme::kit(&t), theme::kit(&t)));
            }
        }
    }
}
