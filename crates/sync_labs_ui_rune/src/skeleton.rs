use crate::theme::{colour, text_style};
use crate::{Node, Theme};
use rune as r;
use sync_labs_ui_tokens as tok;

/// Region border (skeleton option 3, `.skel-region`).
pub(crate) const REGION_BORDER: f32 = 1.;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SkeletonVariant {
    #[default]
    Line,
    Card,
    Avatar,
}
/// Placeholder geometry, never dummy data. The host controls animation phase and loading state.
/// ```
/// use sync_labs_ui_rune::{Skeleton,SkeletonVariant,Theme,Accent};
/// let _=Skeleton::new("loading","Loading").variant(SkeletonVariant::Card).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Skeleton {
    key: String,
    label: String,
    variant: SkeletonVariant,
    size: Option<(f32, f32)>,
    phase: f32,
    reduced: bool,
}
impl Skeleton {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            variant: SkeletonVariant::Line,
            size: None,
            phase: 0.,
            reduced: false,
        }
    }
    pub fn variant(mut self, v: SkeletonVariant) -> Self {
        self.variant = v;
        self
    }
    pub fn size(mut self, w: f32, h: f32) -> Self {
        self.size = Some((w, h));
        self
    }
    pub fn phase(mut self, p: f32) -> Self {
        self.phase = if p.is_finite() { p.rem_euclid(1.) } else { 0. };
        self
    }
    pub fn reduced_motion(mut self, on: bool) -> Self {
        self.reduced = on;
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let default = match self.variant {
            SkeletonVariant::Line => (160., 16.),
            SkeletonVariant::Card => (220., 104.),
            SkeletonVariant::Avatar => (40., 40.),
        };
        let (w, h) = self.size.unwrap_or(default);
        let bound = |v: f32, f: f32| if v.is_finite() { v.clamp(8., 640.) } else { f };
        let (w, h) = (bound(w, default.0), bound(h, default.1));
        let radius = match self.variant {
            SkeletonVariant::Line => tok::RADIUS.pill,
            SkeletonVariant::Card => tok::RADIUS.card,
            SkeletonVariant::Avatar => w.min(h) / 2.,
        };
        let mut shape = r::el()
            .key(format!("{}-shape", self.key))
            .size(w, h)
            .radius(radius)
            .fill(colour(q.fill))
            .clip_rounded(radius)
            .a11y_hidden();
        if !self.reduced {
            shape = shape.child(
                r::el()
                    .absolute(self.phase * (w + 64.) - 64., 0.)
                    .size(64., h)
                    .fill(colour(q.fill2))
                    .a11y_hidden(),
            );
        }
        Node::from_el(
            r::col()
                .key(self.key)
                .role("status")
                .label(self.label.clone())
                .busy(true)
                .fill(colour(q.card))
                .radius(tok::RADIUS.card)
                .padding(tok::SPACE.l + REGION_BORDER)
                .border(REGION_BORDER, colour(q.sep))
                .gap(tok::SPACE.xs)
                .child(shape)
                .child(
                    r::text(self.label)
                        .font(text_style(tok::TYPE.caption))
                        .color(colour(q.text2))
                        .wrap()
                        .a11y_hidden(),
                ),
        )
    }
}
