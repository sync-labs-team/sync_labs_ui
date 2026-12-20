use rune as r;
use sync_labs_ui_tokens as tok;
/// Direction of a node's layout and text. Unspecified nodes inherit their parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutDirection {
    /// Left to right, including an island inside RTL content.
    Ltr,
    /// Right to left, including mirrored logical layout.
    Rtl,
    /// Resolve from the first strong character, or inherit if none exists.
    Auto,
}
impl LayoutDirection {
    pub(crate) fn rune(self) -> r::Direction {
        match self {
            Self::Ltr => r::Direction::Ltr,
            Self::Rtl => r::Direction::Rtl,
            Self::Auto => r::Direction::Auto,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Group,
    List,
    ListItem,
    Heading,
    Status,
    Button,
    Tab,
    TabList,
    Alert,
}
impl Role {
    pub(crate) fn tag(self) -> &'static str {
        match self {
            Self::Group => "group",
            Self::List => "list",
            Self::ListItem => "listitem",
            Self::Heading => "heading",
            Self::Status => "status",
            Self::Button => "button",
            Self::Tab => "tab",
            Self::TabList => "tablist",
            Self::Alert => "alert",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Top,
    Bottom,
    Leading,
    Trailing,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enter {
    Fade,
    Rise,
    Pop,
    FromTrailing,
}
pub(crate) fn spring(s: tok::SpringSpec) -> r::Spring {
    r::Spring::new(s.duration, s.bounce)
}
impl Enter {
    pub(crate) fn transition(self, s: tok::SpringSpec) -> r::Transition {
        let mut t = match self {
            Self::Fade => r::Transition::opacity(),
            Self::Rise => r::Transition::offset(0., 10.),
            Self::Pop => r::Transition::scale(0.6),
            Self::FromTrailing => r::Transition::move_edge(r::Edge::Trailing),
        };
        if matches!(self, Self::Rise) {
            t.insertion.opacity = 0.;
        }
        t.springs(r::SpringPair::new(spring(s), spring(s)))
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Rect {
    pub(crate) fn from_array([x, y, w, h]: [f32; 4]) -> Self {
        Self { x, y, w, h }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Down,
    Move,
    Up,
}
#[derive(Clone, Copy, Debug)]
pub struct Drag {
    pub phase: Phase,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub start_x: f32,
    pub start_y: f32,
    pub dx: f32,
    pub dy: f32,
    pub clicks: u32,
    window: [f32; 2],
    cancelled: bool,
}
impl Drag {
    pub fn window_point(&self) -> [f32; 2] {
        self.window
    }
    pub fn cancelled(&self) -> bool {
        self.cancelled
    }
    pub(crate) fn from_rune(d: &r::Drag) -> Self {
        Self {
            phase: match d.phase {
                r::Phase::Down => Phase::Down,
                r::Phase::Move => Phase::Move,
                r::Phase::Up => Phase::Up,
            },
            x: d.x,
            y: d.y,
            w: d.w,
            h: d.h,
            start_x: d.start_x,
            start_y: d.start_y,
            dx: d.dx,
            dy: d.dy,
            clicks: d.clicks,
            window: d.window_point(),
            cancelled: d.cancelled(),
        }
    }
}
