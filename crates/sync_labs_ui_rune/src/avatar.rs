//! Line 7 of the catalogue: Avatar (R2 option 3, "Identidade reforçada").
use crate::theme::{avatar_color, colour, text_style};
use crate::{Node, Theme};
use rune as r;
use sync_labs_ui_core::avatar::{display_initial, display_label};
use sync_labs_ui_tokens as tok;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AvatarKind {
    Person,
    Agent,
}

pub struct Avatar {
    id: String,
    name: String,
    kind: AvatarKind,
    size: f32,
    me: bool,
    label: Option<String>,
    key: Option<String>,
}
impl Avatar {
    /// Colour = `avatar_color(t, id)` (or `tone.me` with [`Avatar::me`]); initial of `name`, "—"
    /// when it is empty; role `img`, named `name` (or [`Avatar::label`]; "—" when both are empty).
    /// `size` is one of `SIZE.avatar`. Use [`Avatar::key`] for a stable occurrence key, or key
    /// the returned node as before (an identity may appear in multiple places).
    /// ```
    /// use sync_labs_ui_rune::{Avatar, AvatarKind, Accent, Theme};
    /// let node = Avatar::new("agent-1", "Aurea", AvatarKind::Agent, 36.)
    ///     .key("assignee-1").build(&Theme::new(false, Accent::Blue));
    /// let _ = node;
    /// ```
    pub fn new(id: &str, name: &str, kind: AvatarKind, size: f32) -> Avatar {
        Avatar {
            id: id.to_owned(),
            name: name.to_owned(),
            kind,
            size,
            me: false,
            label: None,
            key: None,
        }
    }
    /// The viewer's own profile, in `tone.me`.
    pub fn me(mut self) -> Self {
        self.me = true;
        self
    }
    /// Accessible name, such as "Ana · Pessoa" (default: the name).
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let s = if self.size.is_finite() && self.size > 0. {
            self.size
        } else {
            tok::SIZE.avatar[0]
        };
        let paint = colour(if self.me {
            t.tone().me
        } else {
            avatar_color(t, &self.id)
        });
        let letter = display_initial(&self.name);
        let label = display_label(&self.name, self.label.as_deref());
        let description = match (self.kind, self.me) {
            (AvatarKind::Person, false) => "Pessoa",
            (AvatarKind::Agent, false) => "Agente",
            (AvatarKind::Person, true) => "Pessoa · Você",
            (AvatarKind::Agent, true) => "Agente · Você",
        };
        let ink = tok::Text {
            size: tok::TYPE.callout.size.min(0.55 * s),
            weight: 700,
            line: s,
            tracking: 0.,
            tnum: false,
        };
        let mut el = r::row()
            .size(s, s)
            .center()
            .role("img")
            .label(label)
            .description(description);
        if let Some(key) = self.key {
            el = el.key(key);
        }
        let el = match self.kind {
            AvatarKind::Person => el.radius(s / 2.).fill(paint),
            // Rune has no polygon clip: the cut corner is painted as a shape, not clipped.
            AvatarKind::Agent => el.shape(r::Shape::new().fill_path(&agent_path(s), paint)),
        };
        Node::from_el(
            el.child(
                r::text(letter)
                    .font(text_style(ink))
                    // White initial, literal in the accepted HTML (`color:#FFFFFF`).
                    .color(r::Color::WHITE)
                    .a11y_hidden(),
            ),
        )
    }
}

/// Type pill of option 3: `fill`, text `text2` at 12 on the body's 21 line, padding 4/8.
pub fn kind_tag(t: &Theme, key: impl Into<String>, text: impl Into<String>) -> Node {
    let q = t.tone();
    let small = tok::Text {
        line: tok::TYPE.body.line,
        ..tok::TYPE.callout
    };
    Node::from_el(
        r::row()
            .key(key)
            .px(tok::SPACE.s)
            .py(tok::SPACE.xs)
            .radius(tok::RADIUS.pill)
            .fill(colour(q.fill))
            .child(r::text(text).font(text_style(small)).color(colour(q.text2))),
    )
}

/// The agent's outline before rounding: `clip-path: polygon(0 0, 78% 0, 100% 22%, 100% 100%, 0 100%)`.
pub(crate) fn agent_points(s: f32) -> [[f32; 2]; 5] {
    [[0., 0.], [0.78 * s, 0.], [s, 0.22 * s], [s, s], [0., s]]
}

/// `agent_points` with the `RADIUS.check` corners at top-left, bottom-right and bottom-left.
fn agent_path(s: f32) -> r::Path {
    let [tl, cut_a, cut_b, br, bl] = agent_points(s);
    let rad = tok::RADIUS.check.min(s / 2.);
    // Cubic quarter circle: control points at 0.5523 of the radius from each end.
    let k = rad * (1. - 0.552_284_8);
    r::Path::new()
        .move_to([tl[0], tl[1] + rad])
        .cubic_to([tl[0], tl[1] + k], [tl[0] + k, tl[1]], [tl[0] + rad, tl[1]])
        .line_to(cut_a)
        .line_to(cut_b)
        .line_to([br[0], br[1] - rad])
        .cubic_to([br[0], br[1] - k], [br[0] - k, br[1]], [br[0] - rad, br[1]])
        .line_to([bl[0] + rad, bl[1]])
        .cubic_to([bl[0] + k, bl[1]], [bl[0], bl[1] - k], [bl[0], bl[1] - rad])
        .close()
}
