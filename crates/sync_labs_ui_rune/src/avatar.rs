//! Line 7 of the catalogue: Avatar (R2 option 1, "Identidade reforçada").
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
    active: bool,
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
            active: false,
            label: None,
            key: None,
        }
    }
    /// The viewer's own profile, in `tone.me`.
    pub fn me(mut self) -> Self {
        self.me = true;
        self
    }
    /// Show the application-owned active status in the avatar and accessible description.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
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
        let q = t.tone();
        let blank = self.name.trim().is_empty();
        let paint = colour(if blank {
            q.fill2
        } else if self.me {
            q.me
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
        let description = if self.active {
            format!("{description} · Ativo")
        } else {
            description.to_owned()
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
            .radius(s / 2.)
            .fill(paint)
            .role("img")
            .label(label)
            .description(description);
        if let Some(key) = self.key {
            el = el.key(key);
        }
        el = el.child(
            r::text(letter)
                .font(text_style(ink))
                .color(if blank {
                    colour(q.text)
                } else {
                    r::Color::WHITE
                })
                .a11y_hidden(),
        );
        if self.active {
            let dot = 10_f32.min(s / 3.);
            el = el.child(
                r::row()
                    .size(dot, dot)
                    .absolute(s - dot, s - dot)
                    .radius(dot / 2.)
                    .fill(colour(q.live))
                    .border(2_f32.min(dot / 4.), colour(q.card))
                    .a11y_hidden(),
            );
        }
        Node::from_el(el)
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
