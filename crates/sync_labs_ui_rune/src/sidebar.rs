//! Line 11 of the catalogue: Sidebar (R4 option 3 "Trilho de ícones"); `grouped` is option 2
//! "Grupos destacados", a library variant. Built from `r::col` and
//! `r::row`: the kit's `Sidebar*` do not match the accepted measures (`docs/rune.md`).
use crate::button::{Act, act, ring};
use crate::theme::{colour, spring, text_style};
use crate::{Icon, Node, Theme, Tx};
use rune as r;
use sync_labs_ui_tokens as tok;

enum Item {
    Row(Box<SidebarRow>),
    Section(SidebarSection),
}

/// A full-height navigation column: 236 open, a 48 px icon rail closed (still on the Tab order);
/// `grouped` closes to 0 and leaves the Tab order. Width springs on `SPRING.glide`.
pub struct Sidebar {
    key: String,
    open: bool,
    grouped: bool,
    label: Option<String>,
    leading_control: Option<Node>,
    header: Option<Node>,
    footer: Option<Node>,
    items: Vec<Item>,
}
impl Sidebar {
    pub fn new(open: bool) -> Sidebar {
        Sidebar {
            key: "sidebar".into(),
            open,
            grouped: false,
            label: None,
            leading_control: None,
            header: None,
            footer: None,
            items: Vec::new(),
        }
    }
    /// Set a stable navigation-instance key; the historical default remains `sidebar`.
    /// ```
    /// use sync_labs_ui_rune::{Sidebar,SidebarRow,Theme,Accent};
    /// let nav=Sidebar::new(true).key("nav-projects").label("Projetos")
    ///     .row(SidebarRow::new("project-a","A").selected(true))
    ///     .build(&Theme::new(false,Accent::Blue));
    /// let _=nav;
    /// ```
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }
    /// Option 2 "Grupos destacados": current row ringed in accent on `card`, sections under a
    /// `sep` rule; closed = width 0 and inert.
    pub fn grouped(mut self) -> Self {
        self.grouped = true;
        self
    }
    /// Accessible name of the navigation landmark (app text).
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    /// A leading control visible in the open sidebar and icon rail.
    /// The host supplies rail-sized content when closed and a separate opener for an inert grouped sidebar.
    pub fn leading_control(mut self, control: Node) -> Self {
        self.leading_control = Some(control);
        self
    }
    /// Hidden on the rail.
    pub fn header(mut self, n: Node) -> Self {
        self.header = Some(n);
        self
    }
    /// At the foot; hidden on the rail.
    pub fn footer(mut self, n: Node) -> Self {
        self.footer = Some(n);
        self
    }
    /// A row outside any section.
    pub fn row(mut self, r: SidebarRow) -> Self {
        self.items.push(Item::Row(Box::new(r)));
        self
    }
    pub fn section(mut self, s: SidebarSection) -> Self {
        self.items.push(Item::Section(s));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key;
        let rail_w = tok::SIZE.round_button + 2. * tok::SPACE.s;
        let rail = !self.open && !self.grouped;
        let look = Look {
            t,
            rail,
            grouped: self.grouped,
        };
        let width = match (self.open, rail) {
            (true, _) => tok::SIZE.sidebar,
            (false, true) => rail_w,
            (false, false) => 0.,
        };
        let mut inner = r::col()
            .key(format!("{key}-inner"))
            .w(if rail { rail_w } else { tok::SIZE.sidebar })
            .h_full()
            .padding(if rail { tok::SPACE.s } else { tok::SPACE.m })
            .gap(tok::SPACE.m)
            // Labels, header and footer come and go at once (`display:none` in the HTML), not
            // fading over the rail while the column glides.
            .instant_changes();
        if let Some(control) = self.leading_control {
            inner = inner.child(control.el);
        }
        if let (false, Some(h)) = (rail, self.header) {
            inner = inner.child(
                r::col()
                    .key(format!("{key}-header"))
                    .padding(tok::SPACE.xs)
                    .child(h.el),
            );
        }
        inner = inner
            .child(r::col().key(format!("{key}-list")).w_full().children(
                self.items.into_iter().map(|i| match i {
                    Item::Row(row) => look.row(*row),
                    Item::Section(s) => look.section(s),
                }),
            ))
            .child(r::spacer());
        if let (false, Some(f)) = (rail, self.footer) {
            inner = inner.child(
                r::col()
                    .key(format!("{key}-footer"))
                    .padding(tok::SPACE.s)
                    .child(f.el),
            );
        }
        let mut el = r::col()
            .key(key)
            .role("navigation")
            .a11y_value(if self.open { "Expandida" } else { "Recolhida" })
            .w(width)
            .h_full()
            .fill(colour(q.side))
            .clip_rounded(0.)
            // Only the width glides (`.sidebar{transition:width}`): rows, colours and the rail
            // layout land at once, as in the HTML.
            .motion(r::Spring::NONE)
            .frame_motion(spring(tok::SPRING.glide))
            .child(inner);
        el = el.label(self.label.unwrap_or_else(|| "Navegação".into()));
        if !self.open && self.grouped {
            el = el.inert().a11y_hidden();
        }
        Node::from_el(el)
    }
}

struct Look<'a> {
    t: &'a Theme,
    rail: bool,
    grouped: bool,
}
impl Look<'_> {
    fn row(&self, row: SidebarRow) -> r::El {
        let q = self.t.tone();
        let (sel, key) = (row.selected, row.key);
        let weight = if sel { 600 } else { 400 };
        let mut el = r::row()
            .key(key.clone())
            .role("button")
            .label(row.label.clone())
            .w_full()
            .padding(tok::SPACE.s)
            .gap(tok::SPACE.s)
            .center_y()
            .radius(tok::RADIUS.row)
            .focus_selected(sel);
        if let Some(count) = row.count {
            el = el.a11y_value(count.to_string());
        }
        if sel {
            el = el.current(r::Current::Page);
        }
        if self.rail {
            el = el.justify_center();
        }
        if let Some(a) = row.avatar {
            el = el.child(a.el.a11y_hidden());
        } else if let Some(i) = row.icon {
            el = el.child(
                r::icon(i.rune_icon(), tok::ICON.md)
                    .key(format!("{key}-icon"))
                    .color(colour(if sel { q.accent_text } else { q.text }))
                    .a11y_hidden(),
            );
        }
        if !self.rail {
            el = el.child(
                r::text(row.label)
                    .key(format!("{key}-label"))
                    .font(text_style(tok::Text {
                        weight,
                        ..tok::TYPE.body
                    }))
                    .color(colour(q.text))
                    .truncate()
                    .grow(1.)
                    .shrink()
                    .a11y_hidden(),
            );
            if let Some(n) = row.count {
                el = el.child(
                    r::text(n.to_string())
                        .key(format!("{key}-count"))
                        .font(text_style(tok::Text {
                            line: tok::TYPE.body.line,
                            weight,
                            ..tok::TYPE.callout
                        }))
                        .color(colour(q.text2))
                        .a11y_hidden(),
                );
            }
        }
        if sel {
            el = if self.grouped {
                el.fill(colour(q.card)).border(2., colour(q.accent))
            } else {
                el.fill(colour(q.selected))
                    .border_sides([0., 0., 0., 3.], colour(q.accent))
            }
            .border_layout();
        }
        el = ring(el, self.t, 2.);
        match row.act {
            Some(a) => a.apply(el),
            None => el,
        }
    }
    fn section(&self, s: SidebarSection) -> r::El {
        let q = self.t.tone();
        let key = s.key;
        let mut el = r::col().key(key.clone()).w_full();
        if !self.rail {
            // `.side-group`: callout size and weight 600 on the body's line, text2.
            let small = text_style(tok::Text {
                line: tok::TYPE.body.line,
                weight: 600,
                ..tok::TYPE.callout
            });
            let mut title = r::row()
                .key(format!("{key}-title"))
                .role("heading")
                .label(s.title.clone())
                .mt(tok::SPACE.l)
                .pl(tok::SPACE.s)
                .center_y()
                .child(
                    r::text(s.title)
                        .key(format!("{key}-title-text"))
                        .font(small)
                        .color(colour(q.text2))
                        .truncate()
                        .grow(1.)
                        .a11y_hidden(),
                );
            if let Some(n) = s.count {
                title = title.a11y_value(n.to_string());
                title = title.child(
                    r::text(n.to_string())
                        .key(format!("{key}-count"))
                        .font(small)
                        .color(colour(q.text2))
                        .a11y_hidden(),
                );
            }
            if self.grouped {
                title = title
                    .border_sides([1., 0., 0., 0.], colour(q.sep))
                    .border_layout()
                    .pt(tok::SPACE.s);
            }
            el = el.child(title);
        }
        el.children(s.rows.into_iter().map(|row| self.row(row)))
    }
}

/// A titled group of rows; the title hides on the rail.
pub struct SidebarSection {
    key: String,
    title: String,
    count: Option<usize>,
    rows: Vec<SidebarRow>,
}
impl SidebarSection {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> SidebarSection {
        SidebarSection {
            key: key.into(),
            title: title.into(),
            count: None,
            rows: Vec::new(),
        }
    }
    pub fn count(mut self, n: usize) -> Self {
        self.count = Some(n);
        self
    }
    pub fn row(mut self, r: SidebarRow) -> Self {
        self.rows.push(r);
        self
    }
}

/// One navigation button: icon (or avatar), label and count; a Tab stop, Return and Space pick.
pub struct SidebarRow {
    key: String,
    label: String,
    icon: Option<&'static Icon>,
    avatar: Option<Node>,
    count: Option<usize>,
    selected: bool,
    act: Option<Act>,
}
impl SidebarRow {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> SidebarRow {
        SidebarRow {
            key: key.into(),
            label: label.into(),
            icon: None,
            avatar: None,
            count: None,
            selected: false,
            act: None,
        }
    }
    pub fn icon(mut self, i: &'static Icon) -> Self {
        self.icon = Some(i);
        self
    }
    /// In place of the icon, at the size the app gives (an organization dot or an `Avatar`).
    pub fn avatar(mut self, a: Node) -> Self {
        self.avatar = Some(a);
        self
    }
    pub fn count(mut self, n: usize) -> Self {
        self.count = Some(n);
        self
    }
    pub fn selected(mut self, s: bool) -> Self {
        self.selected = s;
        self
    }
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.act = Some(act(f));
        self
    }
}
