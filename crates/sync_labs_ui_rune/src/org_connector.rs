//! OrgConnector: the org chart's line, an S curve in the chart area. Drawn on a canvas; the
//! geometry is `sync_labs_ui_core::connector`.
use crate::theme::colour;
use crate::{Node, Theme};
use rune as r;
use sync_labs_ui_core::connector;
use sync_labs_ui_tokens::{self as tok, Rgba};

/// The line, 2 wide (v5:288): not a token.
pub(crate) const WIDTH: f32 = 2.;
/// shortcut: Rune's `Shape` has no dash phase (falta 31), so a working line is this many copies
/// of its dashes, each one point further on, lit one at a time on the loop's clock (a 1 point step
/// 7.8 times a second); swap for a dash phase when Rune has one.
pub(crate) const COPIES: usize = 14;
/// Copy k is lit for the k-th fourteenth of each period (`Cycle` is at `t/period − k/14`).
static LIT: [(f32, f32); 4] = [
    (0., 1.),
    (1. / COPIES as f32, 1.),
    (1. / COPIES as f32 + 1e-4, 0.),
    (1., 0.),
];

/// One line of the org chart, from `from` (the middle of the parent box's bottom edge) to `to`
/// (the middle of the child's top edge), in the chart area's points, from the app's layout: an S
/// curve 2 wide. Stopped it is solid `sep`; `working` (the agent's colour) it is dashed
/// `LOOP.flow.dash` running from the parent to the child once every `LOOP.flow.period`, beside
/// the agent's live dot. Under reduced motion the dashes stand still. Place it in the chart area
/// (it is absolute, at its own bounds). Keys: `key`, "{key}-line" (stopped), "{key}-{k}" (the
/// dash copies while working).
///
/// Decorative: hidden from the accessibility tree; the agent's state is shown by the agent itself.
/// ```
/// use sync_labs_ui_rune::{Accent, OrgConnector, Theme};
/// let t = Theme::new(false, Accent::Blue);
/// let _ = OrgConnector::new("ln", [0., 0.], [100., 60.], None).build(&t);
/// ```
pub struct OrgConnector {
    key: String,
    from: [f32; 2],
    to: [f32; 2],
    working: Option<Rgba>,
}
impl OrgConnector {
    pub fn new(
        key: impl Into<String>,
        from: [f32; 2],
        to: [f32; 2],
        working: Option<Rgba>,
    ) -> OrgConnector {
        OrgConnector {
            key: key.into(),
            from,
            to,
            working,
        }
    }
    pub fn build(self, t: &Theme) -> Node {
        let pts = connector::path(self.from, self.to);
        if pts.is_empty() {
            return Node::from_el(
                r::el()
                    .key(self.key)
                    .absolute(0., 0.)
                    .size(0., 0.)
                    .a11y_hidden(),
            );
        }
        let pad = WIDTH / 2. + 1.;
        let lo = |i: usize| pts.iter().map(|p| p[i]).fold(f32::INFINITY, f32::min) - pad;
        let hi = |i: usize| pts.iter().map(|p| p[i]).fold(f32::NEG_INFINITY, f32::max) + pad;
        let (x, y) = (lo(0), lo(1));
        let local: Vec<[f32; 2]> = pts.iter().map(|p| [p[0] - x, p[1] - y]).collect();
        let key = self.key;
        let mut el = r::el()
            .key(key.clone())
            .absolute(x, y)
            .size(hi(0) - x, hi(1) - y)
            .a11y_hidden();
        let flow = tok::LOOP.flow;
        for (k, shape) in shapes(&local, self.working, t.tone().sep)
            .into_iter()
            .enumerate()
        {
            // Stopped and working swap in one frame, with the live dot (the accepted swap).
            let c = r::canvas(shape)
                .pin(Some(0.), Some(0.), Some(0.), Some(0.))
                .transition(r::Transition::none())
                .a11y_hidden();
            el = el.child(if self.working.is_none() {
                c.key(format!("{key}-line"))
            } else {
                let c = c.key(format!("{key}-{k}"));
                c.cycle(r::Cycle {
                    period: flow.period,
                    phase: k as f32 / COPIES as f32,
                    stops: &LIT,
                    // Rune holds `still` under reduced motion: copy 0 only, standing.
                    still: if k == 0 { 1. } else { 0. },
                    fps: COPIES as f32 / flow.period,
                })
            });
        }
        Node::from_el(el)
    }
}

/// The canvases of a line through `local`: one solid in `sep`, or the `COPIES` dash copies.
pub(crate) fn shapes(local: &[[f32; 2]], working: Option<Rgba>, sep: Rgba) -> Vec<r::Shape> {
    let line = |s: r::Shape, p: Vec<[f32; 2]>, c: Rgba| {
        s.stroke_with(p, false, WIDTH, r::LineCap::Butt, colour(c))
    };
    match working {
        None => vec![line(r::Shape::new(), local.to_vec(), sep)],
        Some(c) => {
            let [on, off] = tok::LOOP.flow.dash;
            (0..COPIES)
                .map(|k| {
                    connector::dashes(local, on, off, k as f32)
                        .into_iter()
                        .fold(r::Shape::new(), |s, d| line(s, d, c))
                })
                .collect()
        }
    }
}
