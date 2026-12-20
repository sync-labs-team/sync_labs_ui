#[path = "vitrine_v2/feedback.rs"]
mod feedback;
use rune as r;
use sync_labs_ui_rune as ui;
#[cfg_attr(test, derive(Default))]
struct State {
    feedback: feedback::State,
}
fn main() {
    r::run(r::AppSpec::<State> {
        scenes: &[
            ("v2-48-accordion-collapsible", |s| {
                s.feedback = feedback::State::new(48)
            }),
            ("v2-49-empty-state", |s| {
                s.feedback = feedback::State::new(49)
            }),
            ("v2-50-skeleton", |s| s.feedback = feedback::State::new(50)),
            ("v2-51-agenda-calendar", |s| {
                s.feedback = feedback::State::new(51)
            }),
            ("v2-60-inline-alert", |s| {
                s.feedback = feedback::State::new(60)
            }),
            ("v2-61-spinner", |s| s.feedback = feedback::State::new(61)),
            ("v2-62-tooltip", |s| s.feedback = feedback::State::new(62)),
            ("v2-67-bottom-sheet", |s| {
                s.feedback = feedback::State::new(67)
            }),
            ("v2-68-hover-card", |s| {
                s.feedback = feedback::State::new(68)
            }),
            ("v2-69-confirm-destructive", |s| {
                s.feedback = feedback::State::new(69)
            }),
            ("v2-48-accordion", |s| s.feedback = feedback::State::new(48)),
        ],
        fonts: &ui::FONTS,
        families: ("Inter", "JetBrains Mono"),
        poll: Some(|s, now, tx| feedback::poll(&mut s.feedback, now, tx)),
        ..r::AppSpec::new(
            "v2-feedback-overlays",
            (1280., 800.),
            || State {
                feedback: feedback::State::new(48),
            },
            feedback::view,
        )
    });
}
