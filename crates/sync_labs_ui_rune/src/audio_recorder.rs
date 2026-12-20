use crate::theme::{colour, text_style};
use crate::{BarSize, Button, ClockSize, Node, ProgressBar, RollClock, Theme, Tx};
use rune as r;
use sync_labs_ui_core::{chart::unit, mmss};
use sync_labs_ui_tokens as tok;
/// Host-controlled recording display. No state implies the library has captured audio.
#[derive(Clone, Debug, PartialEq)]
pub enum RecorderState {
    Idle,
    Recording { elapsed_ms: u64, level: Option<f64> },
    Paused { elapsed_ms: u64, level: Option<f64> },
    Stopped { elapsed_ms: u64 },
    Error { message: String },
}
impl RecorderState {
    fn label(&self) -> &str {
        match self {
            Self::Idle => "Pronto",
            Self::Recording { .. } => "Gravando",
            Self::Paused { .. } => "Pausado",
            Self::Stopped { .. } => "Finalizado",
            Self::Error { .. } => "Erro",
        }
    }
}
type Bind = Box<dyn FnOnce(Button) -> Button>;
/// Recorder controls only. The host supplies state, elapsed time and level; the library never
/// accesses a microphone, prompts for permissions, starts a timer, or records/transfers sound.
/// ```
/// use sync_labs_ui_rune::{AudioRecorder,RecorderState,Theme,Accent};
/// let _=AudioRecorder::new("rec","Voice note",&RecorderState::Idle).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct AudioRecorder<'a> {
    key: String,
    label: String,
    state: &'a RecorderState,
    disabled: bool,
    reduced: bool,
    start_label: String,
    start: Option<Bind>,
    pause: Option<Bind>,
    resume: Option<Bind>,
    stop: Option<Bind>,
    cancel: Option<Bind>,
    retry: Option<Bind>,
}
impl<'a> AudioRecorder<'a> {
    pub fn new(key: impl Into<String>, label: impl Into<String>, state: &'a RecorderState) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            state,
            disabled: false,
            reduced: false,
            start_label: "Iniciar".into(),
            start: None,
            pause: None,
            resume: None,
            stop: None,
            cancel: None,
            retry: None,
        }
    }
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    pub fn reduced_motion(mut self, on: bool) -> Self {
        self.reduced = on;
        self
    }
    /// Customize the start action's visible and accessible label. Blank labels retain the
    /// previous label ("Iniciar" by default).
    pub fn start_label(mut self, label: impl Into<String>) -> Self {
        let label = label.into();
        if !label.trim().is_empty() {
            self.start_label = label;
        }
        self
    }
    pub fn on_start<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.start = Some(Box::new(move |b| b.on_press(f)));
        self
    }
    pub fn on_pause<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.pause = Some(Box::new(move |b| b.on_press(f)));
        self
    }
    pub fn on_resume<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.resume = Some(Box::new(move |b| b.on_press(f)));
        self
    }
    pub fn on_stop<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.stop = Some(Box::new(move |b| b.on_press(f)));
        self
    }
    pub fn on_cancel<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.cancel = Some(Box::new(move |b| b.on_press(f)));
        self
    }
    pub fn on_retry<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.retry = Some(Box::new(move |b| b.on_press(f)));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key;
        let state = self.state;
        let (ms, level) = match state {
            RecorderState::Recording { elapsed_ms, level }
            | RecorderState::Paused { elapsed_ms, level } => (*elapsed_ms, *level),
            RecorderState::Stopped { elapsed_ms } => (*elapsed_ms, None),
            _ => (0, None),
        };
        let level = unit(level);
        let status = state.label();
        let elapsed = mmss::format(ms / 1000);
        let clock = RollClock::new(
            format!("{key}-time"),
            elapsed.clone(),
            ClockSize::Large,
            format!("Tempo {elapsed}"),
        )
        .reduced_motion(self.reduced)
        .build(t)
        .el
        .a11y_value(elapsed.clone());
        let value = level
            .map(|v| format!("{:.1}%", v * 100.).replace(".0%", "%"))
            .unwrap_or_else(|| "Sem dado".into());
        let mut root = r::col()
            .key(key.clone())
            .role("group")
            .label(self.label.clone())
            .a11y_value(format!("{status}; {elapsed}; {value}"))
            .w_full()
            .gap(tok::SPACE.m)
            .padding(tok::SPACE.m)
            .radius(tok::RADIUS.card)
            .border(1., colour(q.sep))
            .fill(colour(q.card))
            .child(
                r::text(self.label)
                    .font(text_style(tok::TYPE.section))
                    .color(colour(q.text))
                    .wrap_anywhere()
                    .shrink(),
            )
            .child(
                r::text(status)
                    .key(format!("{key}-status"))
                    .role("status")
                    .color(colour(
                        if matches!(
                            state,
                            RecorderState::Recording { .. } | RecorderState::Error { .. }
                        ) {
                            q.red_text
                        } else {
                            q.text
                        },
                    )),
            )
            .child(clock);
        let mut meter = r::col()
            .key(format!("{key}-level"))
            .role("group")
            .label(format!("Nivel: {value}"))
            .a11y_value(value.clone())
            .w_full()
            .gap(tok::SPACE.xs)
            .child(r::text(format!("Nivel: {value}")).color(colour(q.text2)));
        if let Some(level) = level {
            meter = meter.child(
                ProgressBar::new(
                    format!("{key}-meter"),
                    (level * 1000.).round() as usize,
                    1000,
                    BarSize::Panel,
                    "Nivel de audio",
                )
                .spoken(value)
                .reduced_motion(self.reduced)
                .build(t)
                .el
                .h(18.)
                .fill(colour(q.fill2)),
            )
        } else {
            meter = meter.child(
                r::el()
                    .key(format!("{key}-meter-empty"))
                    .w_full()
                    .h(18.)
                    .radius(tok::RADIUS.pill)
                    .fill(colour(q.fill2))
                    .a11y_hidden(),
            );
        }
        root = root.child(meter);
        if let RecorderState::Error { message } = state {
            root = root.child(
                r::text(message.clone())
                    .role("alert")
                    .color(colour(q.red_text))
                    .wrap_anywhere()
                    .min_w(0.)
                    .shrink(),
            );
        }
        let mut actions = r::row().w_full().flex_wrap().gap(tok::SPACE.s);
        let mut add = |id: &str, label: &str, wire: Option<Bind>, always: bool| {
            if always || wire.is_some() {
                let button_key = format!("{key}-{id}");
                let mut button = if id == "start" {
                    Button::primary_row(button_key, label).fit_row(true)
                } else {
                    Button::row(button_key, label)
                }
                .disabled(self.disabled || wire.is_none());
                if let Some(f) = wire {
                    button = f(button)
                }
                actions =
                    std::mem::replace(&mut actions, r::row()).child(button.build(t).el.w(132.));
            }
        };
        match state {
            RecorderState::Idle => add("start", &self.start_label, self.start, true),
            RecorderState::Recording { .. } => {
                add("pause", "Pausar", self.pause, false);
                add("stop", "Finalizar", self.stop, true);
                add("cancel", "Cancelar", self.cancel, false)
            }
            RecorderState::Paused { .. } => {
                add("resume", "Retomar", self.resume, false);
                add("stop", "Finalizar", self.stop, true);
                add("cancel", "Cancelar", self.cancel, false)
            }
            RecorderState::Stopped { .. } => {
                add("start", &self.start_label, self.start, true);
                add("cancel", "Descartar", self.cancel, false);
            }
            RecorderState::Error { .. } => {
                add("retry", "Tentar novamente", self.retry, false);
                add("cancel", "Cancelar", self.cancel, false)
            }
        }
        Node::from_el(root.child(actions))
    }
}
