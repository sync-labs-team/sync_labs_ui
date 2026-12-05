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
            pick: None,
        }
    }
    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx<'_>) + 'static) -> Self {
        self.pick = Some(navigation::pick(f));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let mut seen = HashSet::new();
        let mut root = r::col()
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
            let mut el = r::row()
                .key(format!("{}-{}", self.key, step.id))
                .role("button")
                .label(step.label.clone())
                .a11y_value(status.text())
                .min_h(44.)
                .w_full()
                .padding(tok::SPACE.m)
                .gap(tok::SPACE.m)
                .radius(tok::RADIUS.card)
                .fill(colour(if active { q.fill2 } else { q.card }))
                .center_y();
            if active {
                el = el.current(r::Current::Step);
            }
            el = el
                .child(
                    r::row()
                        .size(28., 28.)
                        .radius(tok::RADIUS.pill)
                        .fill(colour(if active { q.accent } else { q.fill }))
                        .center()
                        .child(r::text((i + 1).to_string()).color(colour(if active {
                            q.on_accent
                        } else if disabled {
                            q.text2
                        } else {
                            q.text
                        })))
                        .a11y_hidden(),
                )
                .child(
                    r::col()
                        .grow(1.)
                        .shrink()
                        .child(
                            navigation::label(step.label, t, active && t.dark(), disabled).wrap(),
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
