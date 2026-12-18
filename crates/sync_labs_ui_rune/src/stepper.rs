use crate::navigation;
use crate::theme::colour;
use crate::{Node, Theme, Tx};
use rune as r;
use std::collections::HashSet;
use std::rc::Rc;
use sync_labs_ui_tokens as tok;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepStatus {
    Pending,
    Current,
    Completed,
    Error,
}
impl StepStatus {
    fn text(self) -> &'static str {
        match self {
            Self::Pending => "Pendente",
            Self::Current => "Atual",
            Self::Completed => "Concluída",
            Self::Error => "Erro",
        }
    }
}
#[derive(Clone)]
pub struct StepItem {
    pub id: String,
    pub label: String,
    pub status: StepStatus,
    pub disabled: bool,
}
impl StepItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>, status: StepStatus) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            status,
            disabled: false,
        }
    }
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
}
/// Host-controlled step cards. Pending or explicitly disabled steps never emit a pick. Completed steps remain revisitable.
/// ```
/// use sync_labs_ui_rune::{Stepper,StepItem,StepStatus,Theme,Accent};
/// let _=Stepper::new("steps","Setup",&[StepItem::new("one","Start",StepStatus::Current)],0).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Stepper {
    key: String,
    label: String,
    steps: Vec<StepItem>,
    current: usize,
    horizontal: bool,
    pick: Option<Rc<dyn Fn(r::El, usize) -> r::El>>,
}
impl Stepper {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        steps: &[StepItem],
        current: usize,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            steps: steps.to_vec(),
            current,
            horizontal: false,
            pick: None,
        }
    }
    /// Display equal-width cards across the available width, wrapping in narrow panels.
    /// The default remains a vertical list.
    pub fn horizontal(mut self, on: bool) -> Self {
        self.horizontal = on;
        self
    }
    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx<'_>) + 'static) -> Self {
        self.pick = Some(navigation::pick(f));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let mut seen = HashSet::new();
        let mut root = if self.horizontal {
            r::row().flex_wrap().items_stretch()
        } else {
            r::col()
        }
        .key(self.key.clone())
        .role("navigation")
        .label(self.label)
        .w_full()
        .gap(tok::SPACE.s);
        for (i, step) in self.steps.into_iter().enumerate() {
            if step.id.is_empty() || !seen.insert(step.id.clone()) {
                continue;
            }
            let active = i == self.current;
            let status = if active && step.status != StepStatus::Error {
                StepStatus::Current
            } else if !active && step.status == StepStatus::Current {
                StepStatus::Pending
            } else {
                step.status
            };
            let disabled = step.disabled || status == StepStatus::Pending;
            let mut el = if self.horizontal {
                r::col()
                    .grow(1.)
                    .min_w(120.)
                    .min_h(74.)
                    .padding(tok::SPACE.s)
                    .gap(tok::SPACE.xs)
                    .items_start()
                    .border(1., colour(if active { q.accent_text } else { q.sep }))
                    .fill(colour(q.card))
            } else {
                r::row()
                    .min_h(44.)
                    .w_full()
                    .padding(tok::SPACE.m)
                    .gap(tok::SPACE.m)
                    .fill(colour(if active { q.fill2 } else { q.card }))
                    .center_y()
            }
            .key(format!("{}-{}", self.key, step.id))
            .role("button")
            .label(step.label.clone())
            .a11y_value(status.text())
            .radius(tok::RADIUS.card);
            if active {
                el = el.current(r::Current::Step);
            }
            let completed = self.horizontal && status == StepStatus::Completed;
            let mut number = r::row()
                .size(28., 28.)
                .radius(tok::RADIUS.pill)
                .fill(colour(if active { q.accent } else { q.fill }))
                .center();
            if self.horizontal && !active {
                number = if completed {
                    number.fill(colour(q.live))
                } else {
                    number.fill(colour(q.card)).border(1., colour(q.text2))
                };
            }
            let number = number
                .child(
                    r::text(if completed {
                        "✓".into()
                    } else {
                        (i + 1).to_string()
                    })
                    .color(colour(if active {
                        q.on_accent
                    } else if completed {
                        q.on_status
                    } else if disabled {
                        q.text2
                    } else {
                        q.text
                    })),
                )
                .a11y_hidden();
            let label = if self.horizontal {
                r::col().w_full().min_w(0.)
            } else {
                r::col().grow(1.).shrink()
            };
            el = el.child(number).child(
                label
                    .child(
                        navigation::label(
                            step.label,
                            t,
                            !self.horizontal && active && t.dark(),
                            disabled,
                        )
                        .wrap(),
                    )
                    .child(
                        r::text(status.text())
                            .color(colour(if status == StepStatus::Error {
                                q.red_text
                            } else {
                                q.text2
                            }))
                            .a11y_hidden(),
                    ),
            );
            root = root.child(navigation::wire(el, t, disabled, self.pick.as_ref(), i));
        }
        Node::from_el(root)
    }
}
