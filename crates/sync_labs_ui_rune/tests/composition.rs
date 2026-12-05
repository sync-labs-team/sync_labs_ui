use sync_labs_ui_rune::{
    bridge,
    testing::{Harness, Key},
};
use sync_labs_ui_tokens as tokens;

#[path = "../examples/mixed_composition.rs"]
mod scene;
use scene::{State, mixed};
#[test]
fn mixed_composition_preserves_identity_and_actions() {
    let mut h = Harness::new(State::default(), mixed, (320., 240.), false);
    let raw = h.find("raw").unwrap();
    let facade = h.find("facade").unwrap();
    assert_eq!(
        (raw.role.as_str(), raw.label.as_str()),
        ("button", "Native action")
    );
    assert_eq!(
        (facade.role.as_str(), facade.label.as_str()),
        ("button", "Facade action")
    );
    h.press("raw");
    assert_eq!((h.state().raw, h.state().facade), (1, 0));
    h.press("facade");
    assert_eq!((h.state().raw, h.state().facade), (1, 1));
    assert_eq!(h.find("raw").unwrap().key, raw.key);
    assert_eq!(h.find("facade").unwrap().key, facade.key);
    let mut keyboard = Harness::new(State::default(), mixed, (320., 240.), true);
    keyboard.key(Key::Tab);
    keyboard.frame(0.01);
    assert!(keyboard.find("raw").unwrap().focused);
    keyboard.key(Key::Enter);
    keyboard.frame(0.1);
    assert_eq!(keyboard.state().raw, 1);
    keyboard.key(Key::Tab);
    keyboard.frame(0.01);
    assert!(keyboard.find("facade").unwrap().focused);
    keyboard.key(Key::Enter);
    keyboard.frame(0.1);
    assert_eq!(keyboard.state().facade, 1);
}

#[test]
fn token_converters_use_neutral_values() {
    let c = bridge::color(tokens::Rgba(0, 128, 255, 128));
    assert_eq!(c.r, 0.);
    assert!((c.g - rune::color::srgb_decode(128. / 255.)).abs() < 1e-6);
    assert_eq!(c.b, 1.);
    assert!((c.a - 128. / 255.).abs() < 1e-6);
    let _text: rune::TextStyle = bridge::text_style(tokens::Text {
        size: 13.,
        weight: 500,
        line: 18.,
        tracking: 0.,
        tnum: true,
    });
    let _spring: rune::Spring = bridge::spring(tokens::SpringSpec {
        duration: 0.2,
        bounce: 0.1,
    });
}
