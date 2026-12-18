use crate::{Button, Node, Role, Theme, Tx, col, row, text};
use std::{collections::BTreeSet, rc::Rc};
use sync_labs_ui_tokens as tok;

/// A host-owned slide with a stable ID, semantic label and content.
pub struct CarouselSlide {
    id: String,
    label: String,
    content: Node,
}

impl CarouselSlide {
    /// Create a slide. A blank label falls back to its ID.
    pub fn new(id: impl Into<String>, label: impl Into<String>, content: Node) -> Self {
        let id = id.into();
        let label = label.into();
        let label = if label.trim().is_empty() {
            id.clone()
        } else {
            label
        };
        Self { id, label, content }
    }
}

type SelectButton = Rc<dyn Fn(Button, String) -> Button>;

/// Host-controlled carousel with stable previous/next buttons and no slide animation or autoplay.
/// The buttons cycle through the valid slides, accept Tab/Space/Return, and preserve focus across
/// selection changes. Blank or repeated IDs are ignored (first occurrence wins). An absent or
/// unknown selection mounts no slide; fewer than two slides or a missing callback disables navigation.
///
/// ```
/// use sync_labs_ui_rune::{Accent, Carousel, CarouselSlide, Theme, text};
/// let _ = Carousel::new("slides", "Slides", Some("a"))
///     .slides([CarouselSlide::new("a", "Intro", text("Intro")),
///         CarouselSlide::new("b", "Details", text("Details"))])
///     .on_select(|selected: &mut String, id, _| *selected = id.into())
///     .build(&Theme::new(false, Accent::Blue));
/// ```
pub struct Carousel {
    key: String,
    label: String,
    selected: Option<String>,
    slides: Vec<CarouselSlide>,
    select: Option<SelectButton>,
}

impl Carousel {
    /// A named carousel with the host's current slide ID, if any.
    pub fn new(key: impl Into<String>, label: impl Into<String>, selected: Option<&str>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            selected: selected.map(str::to_owned),
            slides: Vec::new(),
            select: None,
        }
    }

    /// Append the host's ordered slides.
    pub fn slides(mut self, slides: impl IntoIterator<Item = CarouselSlide>) -> Self {
        self.slides.extend(slides);
        self
    }

    /// Request a selection change. The host can accept or reject the requested ID.
    pub fn on_select<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.select = Some(Rc::new(move |button, id| {
            let f = f.clone();
            button.on_press(move |s, tx| f(s, &id, tx))
        }));
        self
    }

    /// Build the current slide, position and navigation controls.
    pub fn build(self, theme: &Theme) -> Node {
        let mut seen = BTreeSet::new();
        let mut slides: Vec<_> = self
            .slides
            .into_iter()
            .filter(|item| !item.id.trim().is_empty() && seen.insert(item.id.clone()))
            .collect();
        let count = slides.len();
        let selected = slides
            .iter()
            .position(|slide| Some(slide.id.as_str()) == self.selected.as_deref());
        let action = |suffix: &str, label: &str, target: Option<usize>| {
            let button = Button::row(format!("{}-{suffix}", self.key), label).fit_row(true);
            if let (Some(select), Some(target)) = (&self.select, target) {
                select(button, slides[target].id.clone()).build(theme)
            } else {
                button.disabled(true).build(theme)
            }
        };
        let navigable = selected.filter(|_| count > 1);
        let previous = navigable.map(|i| if i == 0 { count - 1 } else { i - 1 });
        let next = navigable.map(|i| (i + 1) % count);
        let controls = row()
            .wrap_children()
            .gap(tok::SPACE.s)
            .child(action("prev", "Anterior", previous))
            .child(action("next", "Próximo", next));
        let position = selected.map_or_else(
            || "Sem item selecionado".to_owned(),
            |i| format!("{} / {count}", i + 1),
        );
        let root = col()
            .key(self.key.clone())
            .role(Role::Group)
            .label(self.label)
            .w_full()
            .gap(tok::SPACE.m)
            .child(
                row()
                    .wrap_children()
                    .gap(tok::SPACE.s)
                    .child(controls)
                    .child(
                        text(position)
                            .key(format!("{}-position", self.key))
                            .style(tok::TYPE.body)
                            .color(theme.tone().text2)
                            .role(Role::Status)
                            .live_region(),
                    ),
            );
        // The slot stays mounted so its children enter and exit instantly even from no selection.
        let mut slot = rune::col()
            .key(format!("{}-slot", self.key))
            .w_full()
            .instant_changes();
        if let Some(i) = selected {
            let slide = slides.swap_remove(i);
            slot = slot.child(
                rune::col()
                    .key(format!("{}-slide", self.key))
                    .role("group")
                    .label(slide.label)
                    .w_full()
                    .child(slide.content.el),
            );
        }
        root.child(Node::from_el(slot))
    }
}
