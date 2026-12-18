//! Line 15 of the catalogue: Live (R2 option 2, "Anel de atividade").
use crate::theme::colour;
use crate::{Node, Theme};
use rune as r;
use sync_labs_ui_tokens::{self as tok, Rgba};

/// An 8 dot in `color`; active, a 16 ring (border 2, same colour) pulsing on `LOOP.pulse`.
/// No accessible role (the text beside it says the state). Keys: `key` and "{key}-ring".
pub fn live_dot(key: impl Into<String>, color: Rgba, active: bool) -> Node {
    live_dot_with_motion(key, color, active, false)
}

/// Explicit system-motion variant: a reduced active indicator is a static dot, with no loop node.
/// Pair it with readable application status text; the visual itself is decorative.
pub fn live_dot_with_motion(
    key: impl Into<String>,
    color: Rgba,
    active: bool,
    reduced_motion: bool,
) -> Node {
    let key = key.into();
    let c = colour(color);
    let d = tok::SPACE.s;
    let mut el = r::el()
        .key(key.clone())
        .size(d, d)
        .radius(d / 2.)
        .fill(c)
        .a11y_hidden();
    if active && !reduced_motion {
        let p = tok::LOOP.pulse;
        let out = tok::SPACE.xs;
        let ring = d + 2. * out;
        el = el.child(
            r::el()
                .key(format!("{key}-ring"))
                .absolute(-out, -out)
                .size(ring, ring)
                .radius(ring / 2.)
                // Accepted HTML: `border: 2px solid var(--sl-color-live)`.
                .border(2., c)
                .looping(r::LoopSpec::opacity(f64::from(p.period), 0., p.low, p.high)),
        );
    }
    Node::from_el(el)
}

/// A 3 strip across the parent: track `tone.fill` and a solid segment in `color`,
/// sliding linearly on `LOOP.shimmer` across the track.
/// The app shows it only while active.
pub fn live_strip(t: &Theme, key: impl Into<String>, color: Rgba) -> Node {
    live_strip_with_motion(t, key, color, false)
}

/// Explicit system-motion variant: reduced active motion shows a full static segment.
pub fn live_strip_with_motion(
    t: &Theme,
    key: impl Into<String>,
    color: Rgba,
    reduced_motion: bool,
) -> Node {
    let key = key.into();
    let s = tok::LOOP.shimmer;
    let c = colour(color);
    let mut track = r::col()
        .key(key.clone())
        .w_full()
        .h(s.width)
        .fill(colour(t.tone().fill))
        .clip_rounded(s.width / 2.)
        .instant_changes()
        .a11y_hidden();
    if reduced_motion {
        track = track.child(
            r::el()
                .key(format!("{key}-static"))
                .w_full()
                .h(s.width)
                .fill(c),
        );
    } else {
        track = track.child(
            r::el()
                .key(format!("{key}-sweep"))
                .w_full()
                .h(s.width)
                .center()
                .child(
                    r::el()
                        .key(format!("{key}-segment"))
                        .w_frac(0.35)
                        .h(s.width)
                        .fill(c),
                )
                .looping(
                    r::LoopSpec::slide(f64::from(s.period), [-0.325, 0.], [0.325, 0.])
                        .easing(r::Easing::LINEAR),
                ),
        );
    }
    Node::from_el(track)
}
