//! P1 composition candidate scenes: all state and simulated responses are local to the example.
//! The screen uses the shell's neutral public API, not Rune internals; main supplies the bridge.
use sync_labs_ui_core::{
    autosave::{Autosave, Draft, SAVED_FOR},
    one_open::OneOpen,
    submit::Submit,
};
use sync_labs_ui_rune as ui;
use sync_labs_ui_tokens as tok;
use ui::{
    Accent, Avatar, AvatarKind, Button, ChipMenu, ColorTheme, Ctx, EditableText, FitGrid, Node,
    Sidebar, SidebarRow, SidebarSection, Surface, TextEdit, TextField, Theme, TopBar, Tx, col,
    icons, row, text,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Avatar,
    Surface,
    Live,
    ChipMenu,
    PopoverMenu,
    TextField,
    TextError,
    TextPending,
    EditableText,
    EditableError,
    Sidebar,
    SidebarGrouped,
    TopBar,
    FitGrid,
    FitGridNarrow,
    Foundation,
    ImageList,
    Carousel,
    Masonry,
    SplitPane,
    SplitPaneVertical,
    DateTime(DateTimeMode),
    DateRange(RangeMode),
    TimeRange(RangeMode),
    AgendaSchedule(ui::AgendaView),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateTimeMode {
    Normal,
    Invalid,
    Empty,
}

struct DateTimeDemo {
    date: Option<ui::CivilDate>,
    time: Option<ui::CivilTime>,
    month: ui::CivilDate,
    date_open: bool,
    time_open: bool,
    applied: Option<(ui::CivilDate, ui::CivilTime)>,
}

impl DateTimeDemo {
    fn bounds() -> [(ui::CivilDate, ui::CivilTime); 2] {
        [
            (
                ui::CivilDate::new(2026, 12, 18).unwrap(),
                ui::CivilTime::new(9, 0).unwrap(),
            ),
            (
                ui::CivilDate::new(2026, 12, 19).unwrap(),
                ui::CivilTime::new(17, 0).unwrap(),
            ),
        ]
    }

    fn new(mode: DateTimeMode) -> Self {
        let [min, _] = Self::bounds();
        Self {
            date: (mode != DateTimeMode::Empty).then_some(min.0),
            time: match mode {
                DateTimeMode::Normal => ui::CivilTime::new(10, 0),
                DateTimeMode::Invalid => ui::CivilTime::new(8, 0),
                DateTimeMode::Empty => None,
            },
            month: ui::CivilDate::new(2026, 12, 1).unwrap(),
            date_open: false,
            time_open: false,
            applied: None,
        }
    }

    fn candidate(&self) -> Option<(ui::CivilDate, ui::CivilTime)> {
        self.date.zip(self.time)
    }

    fn valid(&self) -> Option<(ui::CivilDate, ui::CivilTime)> {
        let [min, max] = Self::bounds();
        self.candidate()
            .filter(|value| *value >= min && *value <= max)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RangeMode {
    Normal,
    Invalid,
}

struct RangeDemo<T> {
    bounds: [T; 2],
    endpoints: [Option<T>; 2],
    open: Option<usize>,
    applied: Option<[T; 2]>,
}

impl<T: Copy + Ord> RangeDemo<T> {
    fn new(bounds: [T; 2], endpoints: [T; 2], mode: RangeMode) -> Self {
        let endpoints = if mode == RangeMode::Invalid {
            [Some(endpoints[1]), Some(endpoints[0])]
        } else {
            endpoints.map(Some)
        };
        Self {
            bounds,
            endpoints,
            open: None,
            applied: None,
        }
    }

    fn error(&self) -> Option<&'static str> {
        let [min, max] = self.bounds;
        let [Some(start), Some(end)] = self.endpoints else {
            return Some("Preencha os dois limites");
        };
        if min > max || start < min || start > max || end < min || end > max {
            Some("Fora dos limites")
        } else if start > end {
            Some("Início após o fim")
        } else {
            None
        }
    }

    fn valid(&self) -> Option<[T; 2]> {
        self.error()
            .is_none()
            .then(|| [self.endpoints[0].unwrap(), self.endpoints[1].unwrap()])
    }
}

fn new_date_range(mode: RangeMode) -> RangeDemo<ui::CivilDate> {
    let day = |d| ui::CivilDate::new(2026, 12, d).unwrap();
    RangeDemo::new([day(18), day(24)], [day(18), day(20)], mode)
}

fn new_time_range(mode: RangeMode) -> RangeDemo<ui::CivilTime> {
    let hour = |h| ui::CivilTime::new(h, 0).unwrap();
    RangeDemo::new([hour(9), hour(17)], [hour(10), hour(12)], mode)
}
pub struct State {
    scene: Scene,
    base: ColorTheme,
    accent: Accent,
    lifted: bool,
    opens: u32,
    live: bool,
    menu: OneOpen<&'static str>,
    project: Option<usize>,
    priority: Option<usize>,
    edit: TextEdit,
    subject: TextEdit,
    subject_submit: Submit,
    subject_due: Option<f64>,
    submit: Submit,
    submit_due: Option<f64>,
    fail_send: bool,
    title: TextEdit,
    description: TextEdit,
    drafts: Autosave<&'static str>,
    outbox: Vec<(&'static str, String)>,
    responses: Vec<(&'static str, f64)>,
    fail_title: bool,
    now: f64,
    route: usize,
    sidebar_open: bool,
    sidebar_grouped: bool,
    action: &'static str,
    gallery: Vec<ui::CpuPixelSurface>,
    gallery_selected: String,
    masonry_width: f32,
    split_extent: f32,
    split_first: f32,
    date_time: DateTimeDemo,
    date_range: RangeDemo<ui::CivilDate>,
    date_range_month: [ui::CivilDate; 2],
    time_range: RangeDemo<ui::CivilTime>,
    schedule_view: ui::AgendaView,
    schedule_picked: String,
    foundation_selected: usize,
}

impl AsMut<State> for State {
    fn as_mut(&mut self) -> &mut State {
        self
    }
}

impl Default for State {
    fn default() -> Self {
        let mut drafts = Autosave::default();
        for (key, value) in [
            ("title", "Projeto sintético"),
            ("description", "Descrição de exemplo"),
        ] {
            let mut draft = Draft::new(false);
            draft.load(value.into());
            drafts.drafts.insert(key, draft);
        }
        Self {
            scene: Scene::Avatar,
            base: ColorTheme::Standard,
            accent: Accent::Blue,
            lifted: false,
            opens: 0,
            live: true,
            menu: OneOpen::default(),
            project: Some(0),
            priority: None,
            edit: TextEdit::new("Olá, equipe"),
            subject: TextEdit::new("Atualização"),
            subject_submit: Submit::default(),
            subject_due: None,
            submit: Submit::default(),
            submit_due: None,
            fail_send: true,
            title: TextEdit::new("Projeto sintético"),
            description: TextEdit::new("Descrição de exemplo"),
            drafts,
            outbox: Vec::new(),
            responses: Vec::new(),
            fail_title: true,
            now: 0.,
            route: 0,
            sidebar_open: true,
            sidebar_grouped: false,
            action: "Nenhuma ação",
            gallery: Vec::new(),
            gallery_selected: "0".into(),
            masonry_width: 300.,
            split_extent: 300.,
            split_first: 140.,
            date_time: DateTimeDemo::new(DateTimeMode::Normal),
            date_range: new_date_range(RangeMode::Normal),
            date_range_month: [ui::CivilDate::new(2026, 12, 1).unwrap(); 2],
            time_range: new_time_range(RangeMode::Normal),
            schedule_view: ui::AgendaView::Day,
            schedule_picked: String::new(),
            foundation_selected: 0,
        }
    }
}

pub fn start(state: &mut State, scene: Scene) {
    *state = State::default();
    state.scene = scene;
    match scene {
        Scene::PopoverMenu => state.menu.toggle("c-priority"),
        Scene::TextError | Scene::TextPending => {
            state.submit.text = state.edit.text().into();
            let _ = state.submit.submit();
            if scene == Scene::TextError {
                state.submit.failed();
                state.fail_send = false;
            } else {
                state.submit_due = Some(30.);
            }
        }
        Scene::EditableError => {
            if let Some(d) = state.drafts.drafts.get_mut("title") {
                d.edit("Projeto sintético".into(), 0.);
                let _ = d.submit();
                d.failed();
            }
            state.fail_title = false;
        }
        Scene::SidebarGrouped => state.sidebar_grouped = true,
        Scene::AgendaSchedule(view) => state.schedule_view = view,
        Scene::ImageList | Scene::Carousel => state.gallery = gallery_images(),
        Scene::DateTime(mode) => state.date_time = DateTimeDemo::new(mode),
        Scene::DateRange(mode) => state.date_range = new_date_range(mode),
        Scene::TimeRange(mode) => state.time_range = new_time_range(mode),
        _ => {}
    }
}

type SceneSetup = (&'static str, fn(&mut State));
pub const SCENES: &[SceneSetup] = &[
    ("v2-35-avatar", |s| start(s, Scene::Avatar)),
    ("v2-36-surface", |s| start(s, Scene::Surface)),
    ("v2-53-live", |s| start(s, Scene::Live)),
    ("v2-08-chip-menu", |s| start(s, Scene::ChipMenu)),
    ("v2-63-popover-menu", |s| start(s, Scene::PopoverMenu)),
    ("v2-06-text-field", |s| start(s, Scene::TextField)),
    ("v2-06-text-field-error", |s| start(s, Scene::TextError)),
    ("v2-06-text-field-pending", |s| start(s, Scene::TextPending)),
    ("v2-07-editable-text", |s| start(s, Scene::EditableText)),
    ("v2-07-editable-text-error", |s| {
        start(s, Scene::EditableError)
    }),
    ("v2-23-sidebar", |s| start(s, Scene::Sidebar)),
    ("v2-23-sidebar-grouped", |s| start(s, Scene::SidebarGrouped)),
    ("v2-24-top-bar", |s| start(s, Scene::TopBar)),
    ("v2-37-fit-grid", |s| start(s, Scene::FitGrid)),
    ("v2-37-fit-grid-narrow", |s| start(s, Scene::FitGridNarrow)),
    ("v2-37-fit-grid-foundation", |s| start(s, Scene::Foundation)),
    ("v2-90-image-list", |s| start(s, Scene::ImageList)),
    ("v2-91-carousel", |s| start(s, Scene::Carousel)),
    ("v2-92-masonry", |s| start(s, Scene::Masonry)),
    ("v2-93-split-pane", |s| start(s, Scene::SplitPane)),
    ("v2-14-date-picker-range", |s| {
        start(s, Scene::DateRange(RangeMode::Normal))
    }),
    ("v2-14-date-picker-range-invalid", |s| {
        start(s, Scene::DateRange(RangeMode::Invalid))
    }),
    ("v2-15-time-picker-range", |s| {
        start(s, Scene::TimeRange(RangeMode::Normal))
    }),
    ("v2-15-time-picker-range-invalid", |s| {
        start(s, Scene::TimeRange(RangeMode::Invalid))
    }),
    ("v2-14-date-picker-date-time", |s| {
        start(s, Scene::DateTime(DateTimeMode::Normal))
    }),
    ("v2-14-date-picker-date-time-invalid", |s| {
        start(s, Scene::DateTime(DateTimeMode::Invalid))
    }),
    ("v2-14-date-picker-date-time-empty", |s| {
        start(s, Scene::DateTime(DateTimeMode::Empty))
    }),
    ("v2-93-split-pane-vertical", |s| {
        start(s, Scene::SplitPaneVertical)
    }),
    ("v2-96-agenda-schedule", |s| {
        start(s, Scene::AgendaSchedule(ui::AgendaView::Day))
    }),
    ("v2-96-agenda-schedule-week", |s| {
        start(s, Scene::AgendaSchedule(ui::AgendaView::Week))
    }),
    ("v2-96-agenda-schedule-timeline", |s| {
        start(s, Scene::AgendaSchedule(ui::AgendaView::Timeline))
    }),
];

fn theme(s: &State, cx: &Ctx) -> Theme {
    Theme::new(cx.system_dark, s.accent).with_color_theme(s.base)
}
fn label(t: &Theme, s: impl Into<String>) -> Node {
    text(s).color(t.tone().text).style(tok::TYPE.body).wrap()
}
fn caption(t: &Theme, s: impl Into<String>) -> Node {
    text(s)
        .color(t.tone().text2)
        .style(tok::TYPE.caption)
        .wrap()
}
fn heading(t: &Theme, s: &str) -> Node {
    text(s)
        .color(t.tone().text)
        .style(tok::TYPE.large_title)
        .wrap()
        .role(ui::Role::Heading)
}
fn controls<S: AsMut<State> + 'static>(s: &State, t: &Theme) -> Node {
    col()
        .gap(tok::SPACE.xs)
        .child(
            Button::row("c-theme", format!("Tema base: {}", s.base.key()))
                .on_press(|host: &mut S, _| {
                    let s = host.as_mut();
                    s.base = match s.base {
                        ColorTheme::Standard => ColorTheme::SyncLabs,
                        _ => ColorTheme::Standard,
                    }
                })
                .build(t)
                .value(s.base.key()),
        )
        .child(
            Button::row("c-accent", format!("Destaque: {}", s.accent.key()))
                .on_press(|host: &mut S, _| {
                    let s = host.as_mut();
                    s.accent = Accent::ALL[(s.accent as usize + 1) % 5];
                })
                .build(t)
                .value(s.accent.key()),
        )
}

fn avatar(t: &Theme) -> Node {
    col().gap(tok::SPACE.s).w_full().max_w(620.).children(
        [
            ("person", "Pessoa", "Áurea", AvatarKind::Person, false, true),
            (
                "agent",
                "Agente",
                "Agente Alfa",
                AvatarKind::Agent,
                false,
                true,
            ),
            ("self", "Pessoa", "Renata", AvatarKind::Person, true, true),
            (
                "blank",
                "Não identificado",
                "",
                AvatarKind::Person,
                false,
                false,
            ),
            ("unicode", "Agente", "李", AvatarKind::Agent, false, false),
        ]
        .into_iter()
        .map(|(id, kind, name, shape, me, active)| {
            let mut a = Avatar::new(id, name, shape, 36.)
                .active(active)
                .key(format!("c-avatar-{id}"));
            if me {
                a = a.me();
            }
            let detail = match (me, active) {
                (true, true) => format!("Ativo · Você · {kind}"),
                (_, true) => format!("Ativo · {kind}"),
                _ => kind.to_owned(),
            };
            row()
                .w_full()
                .pad(tok::SPACE.s)
                .radius(tok::RADIUS.tile)
                .fill(t.tone().card)
                .border(1., t.tone().sep)
                .gap(tok::SPACE.s)
                .align(ui::Align::Center)
                .child(a.build(t))
                .child(
                    col()
                        .grow(1.)
                        .min_w(0.)
                        .shrink()
                        .gap(2.)
                        .child(
                            label(t, if name.is_empty() { "Sem nome" } else { name }).style(
                                tok::Text {
                                    weight: 650,
                                    ..tok::TYPE.body
                                },
                            ),
                        )
                        .child(caption(t, detail)),
                )
                .child(ui::kind_tag(t, format!("c-kind-{id}"), kind))
        }),
    )
}

fn surfaces<S: AsMut<State> + 'static>(s: &State, cx: &Ctx, t: &Theme) -> Node {
    let body = || {
        label(
            t,
            "Conteúdo longo sintético, com ritmo e leitura em largura estreita.",
        )
    };
    col()
        .gap(tok::SPACE.m)
        .child(
            Surface::flat_card(
                "c-card",
                col()
                    .gap(tok::SPACE.s)
                    .child(heading(t, "Cartão"))
                    .child(body()),
            )
            .build(t)
            .w_full(),
        )
        .child(
            Surface::tile("c-tile", col().child(heading(t, "Bloco")).child(body()))
                .build(t)
                .w_full(),
        )
        .child(
            col()
                .fill(t.tone().tile)
                .pad(tok::SPACE.s)
                .radius(tok::RADIUS.tile)
                .child(
                    Surface::glass("c-glass", col().child(heading(t, "Vidro")).child(body()))
                        .reduced_transparency(cx.reduced_transparency)
                        .build(t)
                        .w_full(),
                ),
        )
        .child(
            Surface::flat_card("c-action-card", label(t, "Abrir detalhes de exemplo"))
                .lifted(s.lifted)
                .on_lift(|s: &mut S, on, _| s.as_mut().lifted = on)
                .action("Abrir detalhes", |s: &mut S, _| s.as_mut().opens += 1)
                .build(t),
        )
        .child(caption(t, format!("Aberturas: {}", s.opens)).role(ui::Role::Status))
}

fn live<S: AsMut<State> + 'static>(s: &State, cx: &Ctx, t: &Theme) -> Node {
    col()
        .max_w(640.)
        .gap(tok::SPACE.m)
        .child(label(t, "Atividade fictícia").style(tok::TYPE.callout_strong))
        .child(caption(t, "Fonte: demonstração local · observação 09:41"))
        .child(
            row()
                .gap(tok::SPACE.s)
                .align(ui::Align::Center)
                .child(ui::live_dot_with_motion(
                    "c-live-dot",
                    if s.live { t.tone().live } else { t.tone().gray },
                    s.live,
                    cx.reduced_motion,
                ))
                .child(
                    label(t, if s.live { "Ativo" } else { "Inativo" })
                        .key("c-live-status")
                        .role(ui::Role::Status),
                ),
        )
        .child(if s.live {
            ui::live_strip_with_motion(t, "c-live-strip", t.tone().live, cx.reduced_motion)
        } else {
            row()
                .key("c-live-strip")
                .w_full()
                .h(tok::LOOP.shimmer.width)
                .radius(tok::LOOP.shimmer.width / 2.)
                .fill(t.tone().fill)
                .decorative()
        })
        .child(
            Button::row("c-live-toggle", "Alternar atividade")
                .on_press(|host: &mut S, _| {
                    let s = host.as_mut();
                    s.live = !s.live;
                })
                .build(t)
                .value(if s.live { "ativo" } else { "inativo" }),
        )
        .child(caption(
            t,
            if cx.reduced_motion {
                "Movimento reduzido: estático"
            } else {
                "Movimento normal"
            },
        ))
}

fn chips<S: AsMut<State> + 'static>(s: &State, t: &Theme, layer: &mut Vec<Node>) -> Node {
    let project = ChipMenu::new("c-project", "Projeto", &["Alfa", "Beta", "Sem vínculo"])
        .current(s.project)
        .open(s.menu.is_open(&"c-project"))
        .on_toggle(|s: &mut S, _| s.as_mut().menu.toggle("c-project"))
        .on_close(|s: &mut S, _| s.as_mut().menu.close())
        .on_pick(|host: &mut S, i, _| {
            let s = host.as_mut();
            s.project = Some(i);
            s.menu.close();
        })
        .build(t, layer);
    let priority = ChipMenu::new("c-priority", "Prioridade", &["Normal", "Alta", "Urgente"])
        .current(s.priority)
        .open(s.menu.is_open(&"c-priority"))
        .on_toggle(|s: &mut S, _| s.as_mut().menu.toggle("c-priority"))
        .on_close(|s: &mut S, _| s.as_mut().menu.close())
        .on_pick(|host: &mut S, i, _| {
            let s = host.as_mut();
            s.priority = Some(i);
            s.menu.close();
        })
        .build(t, layer);
    let empty = ChipMenu::new::<&str>("c-empty", "Sem opções", &[]).build(t, layer);
    col()
        .gap(tok::SPACE.m)
        .child(
            row()
                .wrap_children()
                .gap(tok::SPACE.s)
                .child(project)
                .child(priority)
                .child(empty),
        )
        .child(
            caption(
                t,
                format!("Projeto: {:?} · Prioridade: {:?}", s.project, s.priority),
            )
            .key("c-chip-state")
            .role(ui::Role::Status),
        )
}

fn send<S: AsMut<State> + 'static>(host: &mut S, tx: &mut Tx<'_>) {
    let s = host.as_mut();
    s.submit.text = s.edit.text().into();
    if s.submit.submit().is_some() {
        let due = tx.clock() + 0.4;
        s.submit_due = Some(due);
        tx.wake_at(due);
    }
}
fn send_subject<S: AsMut<State> + 'static>(host: &mut S, tx: &mut Tx<'_>) {
    let s = host.as_mut();
    s.subject_submit.text = s.subject.text().into();
    if s.subject_submit.submit().is_some() {
        let due = tx.clock() + 0.4;
        s.subject_due = Some(due);
        tx.wake_at(due);
    }
}
fn field<S: AsMut<State> + 'static>(s: &State, t: &Theme) -> Node {
    let mut field = TextField::new("c-message", &s.edit, s.submit.locked())
        .label("Comentário")
        .placeholder("Escreva um comentário fictício")
        .multiline()
        .rows(2, 6)
        .sending("Enviando…")
        .on_edit(|s: &mut S| &mut s.as_mut().edit)
        .on_submit(send::<S>);
    if s.submit.retry_needed() {
        field = field
            .error("Falha simulada. O texto foi preservado.")
            .on_retry(send::<S>);
    }
    let mut result = col().w_full().max_w(640.).gap(tok::SPACE.s);
    if s.scene == Scene::TextField {
        result = result
            .child(label(t, "Tarefa").style(tok::TYPE.callout_strong))
            .child(
                row()
                    .w_full()
                    .align(ui::Align::Center)
                    .gap(tok::SPACE.s)
                    .child(
                        TextField::new("c-subject", &s.subject, s.subject_submit.locked())
                            .label("Tarefa")
                            .placeholder("Nova tarefa de exemplo")
                            .sending("Enviando…")
                            .on_edit(|s: &mut S| &mut s.as_mut().subject)
                            .on_submit(send_subject::<S>)
                            .build(t)
                            .grow(1.)
                            .shrink()
                            .min_w(0.),
                    )
                    .child(
                        Button::primary_row("c-subject-send", "Enviar")
                            .disabled(
                                s.subject_submit.locked() || s.subject.text().trim().is_empty(),
                            )
                            .on_press(send_subject::<S>)
                            .build(t)
                            .label("Enviar tarefa")
                            .w(88.),
                    ),
            );
    }
    result
        .child(label(t, "Comentário").style(tok::TYPE.callout_strong))
        .child(
            row()
                .w_full()
                .align(ui::Align::Center)
                .gap(tok::SPACE.s)
                .child(field.build(t).grow(1.).shrink().min_w(0.))
                .child(
                    Button::primary_row("c-message-send", "Enviar")
                        .disabled(s.submit.locked() || s.edit.text().trim().is_empty())
                        .on_press(send::<S>)
                        .build(t)
                        .label("Enviar comentário")
                        .w(88.),
                ),
        )
        .child(caption(
            t,
            "Enter envia; Shift+Enter cria uma linha. Resposta local fictícia.",
        ))
}
fn draft_edit<S: AsMut<State> + 'static>(
    s: &State,
    t: &Theme,
    key: &'static str,
    edit: &TextEdit,
    multiline: bool,
) -> Node {
    let draft = s.drafts.drafts.get(key).expect("example draft");
    let mut field = EditableText::new(format!("c-{key}"), key, edit)
        .label(if key == "title" {
            "Título"
        } else {
            "Descrição"
        })
        .saved("Salvo", draft.saved_visible(s.now))
        .pending(draft.pending())
        .bind(
            move |host: &mut S| {
                let s = host.as_mut();
                if key == "title" {
                    &mut s.title
                } else {
                    &mut s.description
                }
            },
            |s: &mut S| &mut s.as_mut().drafts,
            |s: &mut S| &mut s.as_mut().outbox,
        );
    if multiline {
        field = field.multiline().rows(2, 6);
    }
    if draft.retry_needed() {
        field = field
            .error("Falha simulada no salvamento")
            .on_retry(move |host: &mut S, tx| {
                let s = host.as_mut();
                if let Some(value) = s.drafts.drafts.get_mut(key).and_then(Draft::submit) {
                    s.outbox.push((key, value));
                    tx.wake_at(tx.clock());
                }
            });
    }
    field.build(t)
}

pub fn poll(s: &mut State, now: f64, tx: &mut Tx<'_>) -> bool {
    let old_saved = s
        .drafts
        .drafts
        .values()
        .filter(|d| d.saved_visible(s.now))
        .count();
    s.now = now;
    let mut changed = false;
    if s.submit_due.is_some_and(|due| now >= due) {
        s.submit_due = None;
        if s.fail_send {
            s.submit.failed();
            s.fail_send = false;
        } else {
            s.submit.done();
            if s.submit.text.is_empty() {
                s.edit.clear();
            }
        }
        changed = true;
    }
    if s.subject_due.is_some_and(|due| now >= due) {
        s.subject_due = None;
        s.subject_submit.done();
        if s.subject_submit.text.is_empty() {
            s.subject.clear();
        }
        changed = true;
    }
    if matches!(s.scene, Scene::EditableText | Scene::EditableError) {
        s.outbox.extend(s.drafts.tick_all(now));
        for (key, _) in std::mem::take(&mut s.outbox) {
            s.responses.push((key, now + 0.3));
            tx.wake_at(now + 0.3);
            changed = true;
        }
        let mut ready = Vec::new();
        s.responses.retain(|(key, due)| {
            if now >= *due {
                ready.push(*key);
                false
            } else {
                true
            }
        });
        for key in ready {
            if let Some(d) = s.drafts.drafts.get_mut(key) {
                if key == "title" && s.fail_title {
                    d.failed();
                    s.fail_title = false;
                } else {
                    d.done(now);
                    tx.wake_after(SAVED_FOR);
                }
            }
            changed = true;
        }
    }
    changed
        || old_saved
            != s.drafts
                .drafts
                .values()
                .filter(|d| d.saved_visible(now))
                .count()
}

fn sidebar<S: AsMut<State> + 'static>(s: &State, t: &Theme) -> Node {
    let route = |i, key: &str, name: &str, glyph: &'static ui::Icon, count| {
        SidebarRow::new(key, name)
            .icon(glyph)
            .selected(s.route == i)
            .count(count)
            .on_select(move |s: &mut S, _| s.as_mut().route = i)
    };
    let mut nav = Sidebar::new(s.sidebar_open)
        .key("c-nav")
        .label("Navegação de exemplo")
        .header(label(t, "Workspace"))
        .row(route(0, "c-route-home", "Hoje", &icons::HOJE, 4))
        .section(
            SidebarSection::new("c-nav-section", "Projetos")
                .count(2)
                .row(route(1, "c-route-alpha", "Alfa", &icons::PROJETOS, 3))
                .row(route(2, "c-route-beta", "Beta", &icons::PROJETOS, 9)),
        )
        .footer(caption(t, "Conta fictícia"));
    if s.sidebar_grouped {
        nav = nav.grouped();
    }
    let toggle = if s.sidebar_open || s.sidebar_grouped {
        Button::row(
            "c-collapse",
            if s.sidebar_open {
                "Recolher"
            } else {
                "Expandir"
            },
        )
        .leading_icon(&icons::BARRA_LATERAL)
    } else {
        Button::icon("c-collapse", &icons::BARRA_LATERAL, "Expandir")
    }
    .expanded(s.sidebar_open)
    .controls("c-nav")
    .on_press(|host: &mut S, tx| {
        let s = host.as_mut();
        s.sidebar_open = !s.sidebar_open;
        tx.animated();
        tx.focus("c-collapse");
    })
    .build(t);
    let mut content = col().grow(1.).shrink().gap(tok::SPACE.s).pad(tok::SPACE.s);
    if s.sidebar_grouped && !s.sidebar_open {
        content = content.child(toggle);
    } else {
        nav = nav.leading_control(toggle);
    }
    row().w_full().h_full().child(nav.build(t)).child(
        content
            .child(
                label(
                    t,
                    format!("Rota: {}", ["Hoje", "Alfa", "Beta"][s.route.min(2)]),
                )
                .key("c-route-current")
                .role(ui::Role::Status),
            )
            .child(controls::<S>(s, t)),
    )
}
fn topbar<S: AsMut<State> + 'static>(s: &State, cx: &Ctx, t: &Theme) -> Node {
    let bar = TopBar::new("c-bar", "Projetos")
        .reduced_transparency(cx.reduced_transparency)
        .leading(
            Button::icon("c-bar-back", &icons::BARRA_LATERAL, "Voltar")
                .on_press(|s: &mut S, _| s.as_mut().action = "Voltar")
                .build(t),
        )
        .trailing(
            Button::icon("c-bar-search", &icons::BUSCAR, "Buscar")
                .on_press(|s: &mut S, _| s.as_mut().action = "Buscar")
                .build(t),
        )
        .build(t);
    col()
        .w_full()
        .h_full()
        .scroll_y()
        .key("c-scroll")
        .child(bar)
        .child(
            col()
                .gap(tok::SPACE.m)
                .pad(tok::SPACE.m)
                .child(heading(t, "Projetos"))
                .child(label(t, s.action).role(ui::Role::Status))
                .child(controls::<S>(s, t))
                .children((0..16).map(|i| {
                    Surface::tile(
                        format!("c-bar-tile-{i}"),
                        label(t, format!("Item sintético {i:02}")),
                    )
                    .build(t)
                    .h(80.)
                })),
        )
}
fn fit(s: &State, t: &Theme) -> Node {
    let mut grid = FitGrid::new(
        "c-grid",
        if s.scene == Scene::FitGridNarrow {
            240.
        } else {
            170.
        },
        tok::SPACE.m,
    )
    .cells((0..5).map(|i| {
        Surface::card(
            format!("c-grid-card-{i}"),
            label(t, format!("Indicador {i:02}")),
        )
        .build(t)
        .h(80.)
    }));
    if s.scene == Scene::FitGridNarrow {
        grid = grid.available_width(300.);
    }
    col()
        .w_full()
        .gap(tok::SPACE.m)
        .child(grid.build())
        .child(caption(
            t,
            "Última linha preenche a largura; tamanho conhecido limita o mínimo.",
        ))
}

const FOUNDATION_ITEMS: [(&str, &str); 6] = [
    ("Visão geral", "Resumo do projeto"),
    ("Equipe", "Pessoas e funções"),
    ("Entrega", "Etapas da entrega"),
    ("Material", "Referências locais"),
    ("Revisão", "Itens de conferência"),
    ("Arquivo", "Histórico fictício"),
];

fn foundation<S: AsMut<State> + 'static>(s: &State, t: &Theme) -> Node {
    let q = t.tone();
    let grid = FitGrid::new("foundation-grid", 175., tok::SPACE.s).cells(
        FOUNDATION_ITEMS
            .iter()
            .enumerate()
            .map(|(i, (name, detail))| {
                let mut body = col()
                    .w_full()
                    .gap(tok::SPACE.s)
                    .child(
                        text(*name)
                            .style(tok::TYPE.callout_strong)
                            .color(q.text)
                            .wrap()
                            .role(ui::Role::Heading),
                    )
                    .child(caption(t, *detail));
                if s.foundation_selected == i {
                    body = body.child(
                        text("Selecionado")
                            .key(format!("foundation-marker-{i}"))
                            .style(tok::TYPE.caption_strong)
                            .color(q.accent_text)
                            .fill(q.selected)
                            .radius(tok::RADIUS.control)
                            .pad(tok::SPACE.xs),
                    );
                }
                body = body.child(
                    Button::row(
                        format!("foundation-action-{i}"),
                        format!("Selecionar {name}"),
                    )
                    .on_press(move |host: &mut S, _| host.as_mut().foundation_selected = i)
                    .build(t),
                );
                Surface::flat_card(format!("foundation-card-{i}"), body)
                    .build(t)
                    .min_h(118.)
            }),
    );
    col()
        .w_full()
        .max_w(680.)
        .gap(tok::SPACE.m)
        .child(heading(t, "Seções do projeto fictício").key("foundation-heading"))
        .child(
            row().wrap_children().gap(tok::SPACE.s).child(
                caption(t, "Tab para navegar; Enter ou Espaço para selecionar.")
                    .key("foundation-key-hint"),
            ),
        )
        .child(
            col()
                .key("foundation-scroll")
                .role(ui::Role::Group)
                .label("Seções roláveis")
                .w_full()
                .h(260.)
                .scroll_y()
                .child(grid.build()),
        )
        .child(
            caption(
                t,
                format!(
                    "Seção selecionada: {}",
                    FOUNDATION_ITEMS[s.foundation_selected].0
                ),
            )
            .key("foundation-status")
            .role(ui::Role::Status),
        )
}
fn gallery_images() -> Vec<ui::CpuPixelSurface> {
    [
        ([36, 68, 93], [111, 175, 186]),
        ([79, 53, 77], [199, 142, 126]),
        ([36, 84, 68], [145, 181, 108]),
        ([91, 70, 42], [209, 176, 95]),
    ]
    .into_iter()
    .map(|(bg, fg)| {
        let mut image = ui::CpuPixelSurface::new(80, 60).unwrap();
        image
            .draw(
                bg,
                &[
                    ui::OpaqueRect::new(8, 34, 64, 18, fg),
                    ui::OpaqueRect::new(45, 10, 18, 18, fg),
                ],
            )
            .unwrap();
        image
    })
    .collect()
}

fn image_list(s: &State, t: &Theme) -> Node {
    let names = ["Costa", "Aurora", "Jardim", "Deserto"];
    ui::ImageList::new("gallery", "Galeria", 300., 140.)
        .items(
            s.gallery
                .iter()
                .zip(names)
                .enumerate()
                .map(|(i, (image, label))| {
                    ui::ImageItem::new(
                        i.to_string(),
                        label,
                        image.node(format!("image-{i}"), label).h(90.),
                    )
                }),
        )
        .build(t)
}

fn carousel<S: AsMut<State> + 'static>(s: &State, t: &Theme) -> Node {
    let names = ["Costa", "Aurora", "Jardim", "Deserto"];
    ui::Carousel::new("carousel", "Galeria", Some(&s.gallery_selected))
        .slides(
            s.gallery
                .iter()
                .zip(names)
                .enumerate()
                .map(|(i, (image, label))| {
                    ui::CarouselSlide::new(
                        i.to_string(),
                        label,
                        col()
                            .gap(tok::SPACE.s)
                            .w_full()
                            .max_w(440.)
                            .child(
                                image
                                    .node(format!("carousel-image-{i}"), label)
                                    .w_full()
                                    .h(180.)
                                    .clip(tok::RADIUS.card),
                            )
                            .child(heading(t, label)),
                    )
                }),
        )
        .on_select(|s: &mut S, id, _| s.as_mut().gallery_selected = id.into())
        .build(t)
}

fn masonry<S: AsMut<State> + 'static>(s: &State, t: &Theme) -> Node {
    let items = [
        ("Pesquisa", 120.),
        ("Identidade", 190.),
        ("Rascunho", 140.),
        ("Revisão", 165.),
        ("Entrega", 110.),
        ("Arquivo", 160.),
    ];
    col()
        .w_full()
        .max_w(650.)
        .on_layout(|s: &mut S, rect| s.as_mut().masonry_width = rect.w)
        .gap(tok::SPACE.s)
        .child(label(t, s.action).role(ui::Role::Status))
        .child(
            ui::Masonry::new("masonry", "Projetos", s.masonry_width, 150.)
                .items(items.into_iter().enumerate().map(|(i, (name, height))| {
                    ui::MasonryItem::new(
                        i.to_string(),
                        name,
                        height,
                        Surface::flat_card(
                            format!("masonry-card-{i}"),
                            Button::row(format!("masonry-action-{i}"), name)
                                .on_press(move |host: &mut S, _| host.as_mut().action = name)
                                .build(t),
                        )
                        .build(t)
                        .w_full()
                        .h(height),
                    )
                }))
                .build(),
        )
}

fn split_pane<S: AsMut<State> + 'static>(s: &State, t: &Theme) -> Node {
    let horizontal = s.scene == Scene::SplitPane;
    let pane = |name, title| {
        Surface::flat_card(name, heading(t, title))
            .build(t)
            .w_full()
            .h_full()
    };
    let split = ui::SplitPane::new(
        "split",
        "Redimensionar painéis",
        if horizontal {
            ui::SplitAxis::Horizontal
        } else {
            ui::SplitAxis::Vertical
        },
        if horizontal { s.split_extent } else { 340. },
        s.split_first,
        [
            pane("split-card-first", "Primeiro"),
            pane("split-card-second", "Segundo"),
        ],
    )
    .minimums(100., 100.)
    .on_resize(|s: &mut S, value, _| s.as_mut().split_first = value)
    .build(t);
    col()
        .w_full()
        .max_w(650.)
        .on_layout(|s: &mut S, rect| s.as_mut().split_extent = rect.w)
        .child(if horizontal { split.h(240.) } else { split })
}

fn date_time<S: AsMut<State> + 'static>(s: &State, t: &Theme) -> Node {
    let draft = &s.date_time;
    let [min, max] = DateTimeDemo::bounds();
    let date = ui::DatePicker::new("combined-date", "Data", draft.date, draft.month)
        .min(min.0)
        .max(max.0)
        .open(draft.date_open)
        .on_toggle(|host: &mut S, open, _| {
            let state = &mut host.as_mut().date_time;
            state.date_open = open;
            if open {
                state.time_open = false;
            }
        })
        .on_month(|host: &mut S, month, _| host.as_mut().date_time.month = month)
        .on_pick(|host: &mut S, date, tx| {
            let state = &mut host.as_mut().date_time;
            state.date = Some(date);
            state.date_open = false;
            tx.focus("combined-date");
        })
        .build(t);
    let time = ui::TimePicker::new("combined-time", "Hora", draft.time)
        .open(draft.time_open)
        .on_toggle(|host: &mut S, open, _| {
            let state = &mut host.as_mut().date_time;
            state.time_open = open;
            if open {
                state.date_open = false;
            }
        })
        .on_pick(|host: &mut S, time, _| host.as_mut().date_time.time = Some(time))
        .build(t);
    let mut group = col()
        .key("combined-date-time")
        .role(ui::Role::Group)
        .label("Data e hora")
        .w_full()
        .max_w(480.)
        .gap(tok::SPACE.m)
        .child(caption(
            t,
            "Data civil DD/MM/AAAA · relógio 24h · sem conversão de fuso",
        ))
        .child(caption(
            t,
            format!(
                "De {} {} a {} {}",
                min.0.display(),
                min.1.display(),
                max.0.display(),
                max.1.display()
            ),
        ))
        .child(date)
        .child(time);
    if draft.valid().is_none() {
        let error = draft.candidate().is_some();
        group = group.child(
            text(if error {
                "Fora do intervalo"
            } else {
                "Escolha data e hora"
            })
            .key("combined-status")
            .role(if error {
                ui::Role::Alert
            } else {
                ui::Role::Status
            })
            .style(tok::TYPE.callout)
            .color(if error {
                t.tone().red_text
            } else {
                t.tone().text2
            })
            .wrap(),
        );
    }
    group = group.child(
        row()
            .wrap_children()
            .gap(tok::SPACE.s)
            .child(
                Button::row("combined-apply", "Aplicar")
                    .disabled(draft.valid().is_none())
                    .on_press(|host: &mut S, _| {
                        let state = &mut host.as_mut().date_time;
                        if let Some(value) = state.valid() {
                            state.applied = Some(value);
                        }
                    })
                    .build(t)
                    .w(144.),
            )
            .child(
                Button::row("combined-clear", "Limpar")
                    .on_press(|host: &mut S, _| {
                        let state = &mut host.as_mut().date_time;
                        state.date = None;
                        state.time = None;
                        state.date_open = false;
                        state.time_open = false;
                    })
                    .build(t)
                    .w(110.),
            ),
    );
    if let Some((date, time)) = draft.applied {
        group = group.child(
            label(
                t,
                format!("Aplicado: {} {}", date.display(), time.display()),
            )
            .key("combined-applied")
            .role(ui::Role::Status),
        );
    }
    group
}
fn range_footer<S: 'static, T: Copy + Ord + 'static>(
    key: &str,
    state: &RangeDemo<T>,
    t: &Theme,
    access: impl for<'a> Fn(&'a mut S) -> &'a mut RangeDemo<T> + Copy + 'static,
    display: impl Fn(T) -> String,
) -> Node {
    let mut footer = col().gap(tok::SPACE.s);
    if let Some(error) = state.error() {
        let incomplete = state.endpoints.iter().any(Option::is_none);
        footer = footer.child(
            text(error)
                .key(format!("{key}-status"))
                .role(if incomplete {
                    ui::Role::Status
                } else {
                    ui::Role::Alert
                })
                .style(tok::TYPE.callout)
                .color(if incomplete {
                    t.tone().text2
                } else {
                    t.tone().red_text
                })
                .wrap(),
        );
    }
    footer = footer.child(
        row()
            .wrap_children()
            .gap(tok::SPACE.s)
            .child(
                Button::row(format!("{key}-apply"), "Aplicar")
                    .disabled(state.valid().is_none())
                    .on_press(move |host: &mut S, _| {
                        let state = access(host);
                        if let Some(value) = state.valid() {
                            state.applied = Some(value);
                        }
                    })
                    .build(t)
                    .w(144.),
            )
            .child(
                Button::row(format!("{key}-clear"), "Limpar")
                    .on_press(move |host: &mut S, _| {
                        let state = access(host);
                        state.endpoints = [None, None];
                        state.open = None;
                    })
                    .build(t)
                    .w(110.),
            ),
    );
    if let Some([start, end]) = state.applied {
        footer = footer.child(
            label(
                t,
                format!("Aplicado: {} a {}", display(start), display(end)),
            )
            .role(ui::Role::Status),
        );
    }
    footer
}

fn date_range<S: AsMut<State> + 'static>(s: &State, t: &Theme) -> Node {
    let state = &s.date_range;
    let mut group = col()
        .role(ui::Role::Group)
        .label("Intervalo de datas")
        .w_full()
        .max_w(480.)
        .gap(tok::SPACE.m)
        .child(caption(
            t,
            format!(
                "De {} a {} · datas civis inclusivas",
                state.bounds[0].display(),
                state.bounds[1].display()
            ),
        ));
    for (i, (suffix, name)) in [("start", "Data inicial"), ("end", "Data final")]
        .into_iter()
        .enumerate()
    {
        let key = format!("range-date-{suffix}");
        let focus = key.clone();
        group = group.child(label(t, name).decorative()).child(
            ui::DatePicker::new(key, name, state.endpoints[i], s.date_range_month[i])
                .min(state.bounds[0])
                .max(state.bounds[1])
                .open(state.open == Some(i))
                .on_toggle(move |host: &mut S, open, _| {
                    host.as_mut().date_range.open = open.then_some(i)
                })
                .on_month(move |host: &mut S, month, _| host.as_mut().date_range_month[i] = month)
                .on_pick(move |host: &mut S, date, tx| {
                    let state = &mut host.as_mut().date_range;
                    state.endpoints[i] = Some(date);
                    state.open = None;
                    tx.focus(&focus);
                })
                .build(t),
        );
    }
    group.child(range_footer(
        "range-date",
        state,
        t,
        |s: &mut S| &mut s.as_mut().date_range,
        ui::CivilDate::display,
    ))
}

fn time_range<S: AsMut<State> + 'static>(s: &State, t: &Theme) -> Node {
    let state = &s.time_range;
    let mut group = col()
        .role(ui::Role::Group)
        .label("Intervalo de horas")
        .w_full()
        .max_w(480.)
        .gap(tok::SPACE.m)
        .child(caption(
            t,
            format!(
                "De {} a {} · mesmo dia civil · relógio 24h",
                state.bounds[0].display(),
                state.bounds[1].display()
            ),
        ));
    for (i, (suffix, name)) in [("start", "Hora inicial"), ("end", "Hora final")]
        .into_iter()
        .enumerate()
    {
        group = group.child(label(t, name).decorative()).child(
            ui::TimePicker::new(format!("range-time-{suffix}"), name, state.endpoints[i])
                .open(state.open == Some(i))
                .on_toggle(move |host: &mut S, open, _| {
                    host.as_mut().time_range.open = open.then_some(i)
                })
                .on_pick(move |host: &mut S, time, _| {
                    host.as_mut().time_range.endpoints[i] = Some(time)
                })
                .build(t),
        );
    }
    group.child(range_footer(
        "range-time",
        state,
        t,
        |s: &mut S| &mut s.as_mut().time_range,
        ui::CivilTime::display,
    ))
}

fn agenda_schedule<S: AsMut<State> + 'static>(s: &State, t: &Theme) -> Node {
    use ui::{AgendaSchedule, AgendaView, CivilDate, CivilTime, ScheduledEvent};
    let date = |d| CivilDate::new(2026, 12, d).unwrap();
    let time = |h, m| CivilTime::new(h, m).unwrap();
    let days = [date(18), date(19), date(20)];
    let events = [
        ScheduledEvent::new(
            days[0],
            "planning",
            "Planejamento",
            time(9, 0),
            time(10, 30),
        )
        .recurrence("Semanal"),
        ScheduledEvent::new(days[0], "interview", "Entrevista", time(9, 45), time(11, 0)),
        ScheduledEvent::new(days[0], "review", "Revisao", time(12, 0), time(13, 0)),
        ScheduledEvent::new(days[1], "training", "Treinamento", time(10, 0), time(12, 0)),
        ScheduledEvent::new(days[2], "delivery", "Entrega", time(13, 0), time(14, 0)),
    ];
    col()
        .w_full()
        .max_w(840.)
        .gap(tok::SPACE.s)
        .children(
            [
                ("day", "Dia", AgendaView::Day),
                ("week", "Semana", AgendaView::Week),
                ("timeline", "Linha do tempo", AgendaView::Timeline),
            ]
            .into_iter()
            .map(|(key, title, view)| {
                Button::row(format!("schedule-mode-{key}"), title)
                    .on_press(move |host: &mut S, _| host.as_mut().schedule_view = view)
                    .build(t)
                    .value(if s.schedule_view == view {
                        "Ativo"
                    } else {
                        "Inativo"
                    })
            }),
        )
        .child(
            AgendaSchedule::new(
                "schedule",
                "Agenda",
                s.schedule_view,
                &days,
                &events,
                [time(9, 0), time(15, 0)],
            )
            .on_event(|host: &mut S, id, _| host.as_mut().schedule_picked = id.into())
            .build(t),
        )
        .child(caption(
            t,
            if s.schedule_picked.is_empty() {
                "Selecione um evento".into()
            } else {
                format!("Evento: {}", s.schedule_picked)
            },
        ))
}

pub fn view<S: AsMut<State> + 'static>(s: &State, cx: &Ctx) -> Node {
    let t = theme(s, cx);
    let mut layer = Vec::new();
    if matches!(s.scene, Scene::Sidebar | Scene::SidebarGrouped) {
        return sidebar::<S>(s, &t).fill(t.tone().page);
    }
    if s.scene == Scene::TopBar {
        return topbar::<S>(s, cx, &t).fill(t.tone().page);
    }
    let (title, body) = match s.scene {
        Scene::Avatar => ("Avatar", avatar(&t)),
        Scene::Surface => ("Surface", surfaces::<S>(s, cx, &t)),
        Scene::Live => ("Live", live::<S>(s, cx, &t)),
        Scene::ChipMenu | Scene::PopoverMenu => {
            ("ChipMenu / Popover", chips::<S>(s, &t, &mut layer))
        }
        Scene::TextField | Scene::TextError | Scene::TextPending => {
            ("TextField", field::<S>(s, &t))
        }
        Scene::EditableText | Scene::EditableError => (
            "EditableText",
            col()
                .gap(tok::SPACE.l)
                .child(draft_edit::<S>(s, &t, "title", &s.title, false))
                .child(draft_edit::<S>(s, &t, "description", &s.description, true)),
        ),
        Scene::FitGrid | Scene::FitGridNarrow => ("FitGrid", fit(s, &t)),
        Scene::Foundation => ("Composição", foundation::<S>(s, &t)),
        Scene::ImageList => ("ImageList", image_list(s, &t)),
        Scene::Carousel => ("Carousel", carousel::<S>(s, &t)),
        Scene::Masonry => ("Masonry", masonry::<S>(s, &t)),
        Scene::SplitPane | Scene::SplitPaneVertical => ("SplitPane", split_pane::<S>(s, &t)),
        Scene::DateTime(_) => ("Data e hora", date_time::<S>(s, &t)),
        Scene::DateRange(_) => ("Intervalo de datas", date_range::<S>(s, &t)),
        Scene::TimeRange(_) => ("Intervalo de horas", time_range::<S>(s, &t)),
        Scene::AgendaSchedule(_) => ("AgendaSchedule", agenda_schedule::<S>(s, &t)),
        Scene::Sidebar | Scene::SidebarGrouped | Scene::TopBar => unreachable!(),
    };
    ui::root(
        col().w_full().h_full().fill(t.tone().page).child(
            col()
                .w_full()
                .h_full()
                .scroll_y()
                .pad(tok::SPACE.m)
                .gap(tok::SPACE.m)
                .child(heading(&t, title))
                .child(caption(&t, "Candidato privado 2.0 · dados fictícios"))
                .child(controls::<S>(s, &t))
                .child(body),
        ),
        layer,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use ui::testing::{Harness, Key};
    fn scene(which: Scene) -> Harness<State> {
        let mut s = State::default();
        start(&mut s, which);
        Harness::new(s, view::<State>, (360., 800.), false).with_poll(poll)
    }

    #[test]
    fn date_time_composition_enforces_combined_bounds_and_explicit_apply() {
        let mut h = scene(Scene::DateTime(DateTimeMode::Normal));
        assert_eq!(h.find("combined-date").unwrap().label, "Data");
        assert_eq!(h.find("combined-time").unwrap().label, "Hora");
        h.press("combined-apply");
        let first = h.state().date_time.applied.unwrap();
        assert_eq!(first.0, ui::CivilDate::new(2026, 12, 18).unwrap());
        assert_eq!(first.1, ui::CivilTime::new(10, 0).unwrap());
        h.press("combined-time");
        h.frame(1.);
        h.update(|_, tx| tx.focus("combined-time-hour-8"));
        h.key(Key::Enter);
        h.frame(0.);
        assert_eq!(h.state().date_time.time, ui::CivilTime::new(8, 0));
        assert_eq!(h.find("combined-status").unwrap().text, "Fora do intervalo");
        h.key(Key::Escape);
        h.frame(1.);
        assert!(h.find("combined-time").unwrap().focused);
        h.press("combined-apply");
        assert_eq!(h.state().date_time.applied, Some(first));
        h.press("combined-date");
        h.frame(1.);
        h.press("combined-date-day-17");
        assert_eq!(h.state().date_time.date, Some(first.0));
        h.press("combined-date-day-19");
        h.frame(1.);
        assert_eq!(h.state().date_time.date, ui::CivilDate::new(2026, 12, 19));
        h.press("combined-apply");
        assert_eq!(
            h.state().date_time.applied,
            Some((
                ui::CivilDate::new(2026, 12, 19).unwrap(),
                ui::CivilTime::new(8, 0).unwrap()
            ))
        );
        let upper = DateTimeDemo::bounds()[1];
        h.update(|s, _| s.date_time.time = Some(upper.1));
        h.frame(1.);
        h.press("combined-apply");
        assert_eq!(h.state().date_time.applied, Some(upper));
        h.update(|s, _| s.date_time.time = Some(upper.1.step_minutes(1)));
        h.frame(1.);
        assert_eq!(h.find("combined-status").unwrap().text, "Fora do intervalo");
        h.press("combined-apply");
        assert_eq!(h.state().date_time.applied, Some(upper));
        h.press("combined-clear");
        assert_eq!(h.state().date_time.date, None);
        assert_eq!(h.state().date_time.time, None);
        assert_eq!(
            h.find("combined-status").unwrap().text,
            "Escolha data e hora"
        );
        assert!(h.state().date_time.applied.is_some());
        let invalid = scene(Scene::DateTime(DateTimeMode::Invalid));
        assert_eq!(
            invalid.find("combined-status").unwrap().text,
            "Fora do intervalo"
        );
        let empty = scene(Scene::DateTime(DateTimeMode::Empty));
        assert_eq!(
            empty.find("combined-status").unwrap().text,
            "Escolha data e hora"
        );
    }
    #[test]
    fn range_validation_includes_equal_endpoints_and_rejects_reversed_bounds() {
        let low = ui::CivilTime::new(9, 0).unwrap();
        let high = ui::CivilTime::new(17, 0).unwrap();
        let mut state = RangeDemo::new([low, high], [low, low], RangeMode::Normal);
        assert_eq!(state.valid(), Some([low, low]));
        state.endpoints = [Some(high), Some(high)];
        assert_eq!(state.valid(), Some([high, high]));
        state.bounds = [high, low];
        assert_eq!(state.valid(), None);
        assert_eq!(state.error(), Some("Fora dos limites"));
    }
    #[test]
    fn ordered_date_and_time_ranges_keep_host_endpoints_and_reject_invalid_apply() {
        let mut date = scene(Scene::DateRange(RangeMode::Normal));
        assert_eq!(date.find("range-date-start").unwrap().label, "Data inicial");
        assert_eq!(date.find("range-date-end").unwrap().label, "Data final");
        date.press("range-date-apply");
        let initial = date.state().date_range.applied.unwrap();
        date.press("range-date-end");
        date.frame(1.);
        date.press("range-date-end-day-17");
        assert_eq!(date.state().date_range.endpoints[1], Some(initial[1]));
        date.press("range-date-end-day-20");
        date.frame(1.);
        date.press("range-date-start");
        date.frame(1.);
        date.press("range-date-start-day-22");
        date.frame(1.);
        assert_eq!(
            date.find("range-date-status").unwrap().text,
            "Início após o fim"
        );
        date.press("range-date-apply");
        assert_eq!(date.state().date_range.applied, Some(initial));
        date.press("range-date-end");
        date.frame(1.);
        date.press("range-date-end-day-24");
        date.frame(1.);
        date.press("range-date-apply");
        assert_eq!(
            date.state().date_range.applied,
            Some([
                ui::CivilDate::new(2026, 12, 22).unwrap(),
                ui::CivilDate::new(2026, 12, 24).unwrap()
            ])
        );
        date.press("range-date-clear");
        assert_eq!(date.state().date_range.endpoints, [None, None]);
        assert_eq!(
            date.find("range-date-status").unwrap().text,
            "Preencha os dois limites"
        );

        let mut time = scene(Scene::TimeRange(RangeMode::Normal));
        assert_eq!(time.find("range-time-start").unwrap().label, "Hora inicial");
        assert_eq!(time.find("range-time-end").unwrap().label, "Hora final");
        time.press("range-time-apply");
        let initial = time.state().time_range.applied.unwrap();
        time.press("range-time-start");
        time.frame(1.);
        time.update(|_, tx| tx.focus("range-time-start-hour-13"));
        time.key(Key::Enter);
        time.frame(0.);
        assert_eq!(
            time.state().time_range.endpoints[0],
            ui::CivilTime::new(13, 0)
        );
        time.key(Key::Escape);
        time.frame(1.);
        assert!(time.find("range-time-start").unwrap().focused);
        assert_eq!(
            time.find("range-time-status").unwrap().text,
            "Início após o fim"
        );
        time.press("range-time-apply");
        assert_eq!(time.state().time_range.applied, Some(initial));
        time.update(|s, _| s.time_range.endpoints[1] = ui::CivilTime::new(17, 0));
        time.frame(1.);
        time.press("range-time-apply");
        let valid = time.state().time_range.applied.unwrap();
        assert_eq!(
            valid,
            [
                ui::CivilTime::new(13, 0).unwrap(),
                ui::CivilTime::new(17, 0).unwrap()
            ]
        );
        time.update(|s, _| s.time_range.endpoints[1] = ui::CivilTime::new(17, 1));
        time.frame(1.);
        assert_eq!(
            time.find("range-time-status").unwrap().text,
            "Fora dos limites"
        );
        time.press("range-time-apply");
        assert_eq!(time.state().time_range.applied, Some(valid));
        time.press("range-time-clear");
        assert_eq!(time.state().time_range.endpoints, [None, None]);
        assert_eq!(
            scene(Scene::DateRange(RangeMode::Invalid))
                .find("range-date-status")
                .unwrap()
                .text,
            "Início após o fim"
        );
        assert_eq!(
            scene(Scene::TimeRange(RangeMode::Invalid))
                .find("range-time-status")
                .unwrap()
                .text,
            "Início após o fim"
        );
    }
    #[test]
    fn agenda_schedule_scene_switches_and_requests_events() {
        let mut h = scene(Scene::AgendaSchedule(ui::AgendaView::Day));
        h.frame(1.);
        h.press("schedule-event-planning");
        assert_eq!(h.state().schedule_picked, "planning");
        h.press("schedule-mode-week");
        assert_eq!(h.state().schedule_view, ui::AgendaView::Week);
        assert!(h.find("schedule-event-training").is_some());
        h.press("schedule-mode-timeline");
        assert_eq!(h.state().schedule_view, ui::AgendaView::Timeline);
        assert!(h.find("schedule-event-delivery").is_some());
    }

    #[test]
    fn v2_c_scene_manifest_and_identity_surface_live() {
        assert_eq!(SCENES.len(), 31);
        let mut split = scene(Scene::SplitPane);
        split.frame(1.);
        assert!(split.state().split_extent > 300.);
        split.update(|_, tx| tx.focus("split-handle"));
        split.key(Key::Right);
        split.frame(0.);
        assert!(split.state().split_first > 140.);
        let vertical = scene(Scene::SplitPaneVertical);
        assert!(
            vertical.find("split-second").unwrap().rect.y
                > vertical.find("split-first").unwrap().rect.y
        );
        let mut masonry = scene(Scene::Masonry);
        masonry.frame(1.);
        assert!(masonry.state().masonry_width > 300.);
        assert!(
            masonry.find("masonry-1").unwrap().rect.x > masonry.find("masonry-0").unwrap().rect.x
        );
        masonry.press("masonry-action-1");
        assert_eq!(masonry.state().action, "Identidade");
        let mut carousel = scene(Scene::Carousel);
        carousel.press("carousel-prev");
        assert_eq!(carousel.state().gallery_selected, "3");
        assert_eq!(carousel.find("carousel-slide").unwrap().label, "Deserto");
        let gallery = scene(Scene::ImageList);
        assert_eq!(gallery.state().gallery.len(), 4);
        assert_eq!(gallery.find("gallery-0").unwrap().label, "Costa");
        assert_eq!(gallery.find("gallery-3").unwrap().label, "Deserto");
        let avatar = scene(Scene::Avatar);
        assert_eq!(avatar.find("c-avatar-unicode").unwrap().label, "李");
        let mut surface = scene(Scene::Surface);
        surface.press("c-action-card");
        assert_eq!(surface.state().opens, 1);
        let mut live = scene(Scene::Live);
        live.reduced_motion(true);
        live.frame(0.);
        assert!(live.find("c-live-dot-ring").is_none());
        live.press("c-live-toggle");
        assert_eq!(live.find("c-live-status").unwrap().text, "Inativo");
    }
    #[test]
    fn v2_live_explicit_reduced_motion_scene_active_and_inactive() {
        let mut live = scene(Scene::Live);
        live.reduced_motion(true);
        live.frame(0.);
        assert_eq!(live.find("c-live-status").unwrap().text, "Ativo");
        assert!(!live.find("c-live-strip-static").unwrap().moving);
        assert!(live.find("c-live-strip-sweep").is_none());
        live.press("c-live-toggle");
        assert_eq!(live.find("c-live-status").unwrap().text, "Inativo");
        assert!(live.find("c-live-strip").is_some());
        assert!(live.find("c-live-strip-static").is_none());
        assert!(live.find("c-live-strip-sweep").is_none());
    }
    #[test]
    fn v2_c_scene_chip_selection_and_menu_return() {
        let mut h = scene(Scene::PopoverMenu);
        h.frame(0.01);
        assert!(h.find("c-priority-menu").is_some());
        h.key(Key::Down);
        h.frame(0.01);
        h.key(Key::Enter);
        h.frame(0.01);
        assert_eq!(h.state().priority, Some(1));
        assert!(h.find("c-priority-menu").is_none());
        assert!(h.find("c-priority").unwrap().focused);
    }
    #[test]
    fn v2_c_scene_retries_use_fictitious_app_state() {
        let mut h = scene(Scene::TextError);
        assert!(h.state().submit.retry_needed());
        h.press("c-message-retry");
        assert!(h.state().submit.locked());
        h.frame(0.5);
        assert!(!h.state().submit.locked());
        assert!(h.state().edit.text().is_empty());
        let mut h = scene(Scene::EditableError);
        h.press("c-title-retry");
        h.frame(0.01);
        assert!(h.state().drafts.drafts["title"].pending());
        h.frame(0.5);
        assert!(!h.state().drafts.drafts["title"].retry_needed());
        assert_eq!(h.state().description.text(), "Descrição de exemplo");
    }
    #[test]
    fn text_field_scene_has_independent_send_buttons() {
        let mut h = scene(Scene::TextField);
        for (key, name) in [
            ("c-subject-send", "Enviar tarefa"),
            ("c-message-send", "Enviar comentário"),
        ] {
            let button = h.find(key).expect("send button");
            assert_eq!(button.label, name);
            assert_eq!(button.role, "button");
        }
        assert_eq!(h.find("c-subject-input").unwrap().label, "Tarefa");
        assert_eq!(h.find("c-message-input").unwrap().label, "Coment\u{e1}rio");
        let previous_comment = h.state().edit.text().to_owned();
        h.press("c-subject-send");
        assert!(h.find("c-subject-sending").is_some());
        h.frame(0.5);
        assert!(h.state().subject.text().is_empty());
        assert_eq!(h.state().edit.text(), previous_comment);
        h.press("c-message-send");
        assert!(h.state().submit.locked());
        h.frame(0.5);
        assert!(h.state().submit.retry_needed());
        assert_eq!(h.state().edit.text(), previous_comment);
    }
    #[test]
    fn sidebar_toggle_is_inside_open_panel_and_icon_rail() {
        let mut h = scene(Scene::Sidebar);
        for open in [true, false, true] {
            h.frame(1.);
            let nav = h.find("c-nav").unwrap().rect;
            let toggle = h.find("c-collapse").unwrap().rect;
            assert!(toggle.x >= nav.x && toggle.x + toggle.w <= nav.x + nav.w + 0.5);
            assert!(toggle.y >= nav.y && toggle.y + toggle.h <= nav.y + 60.);
            assert!(h.find("c-collapse-icon").is_some());
            assert_eq!(h.state().sidebar_open, open);
            h.press("c-collapse");
        }
        let mut h = scene(Scene::SidebarGrouped);
        h.press("c-collapse");
        h.frame(1.);
        assert!(h.find("c-nav").unwrap().rect.w.abs() < 0.5);
        h.press("c-collapse");
        h.frame(2.);
        assert!(h.state().sidebar_open);
    }

    #[test]
    fn v2_c_scene_sidebar_topbar_fit() {
        let mut h = scene(Scene::SidebarGrouped);
        h.press("c-route-alpha");
        h.press("c-collapse");
        h.frame(1.);
        assert_eq!(h.state().route, 1);
        assert!(h.find("c-nav").unwrap().rect.w.abs() < 0.5);
        let mut h = scene(Scene::TopBar);
        h.wheel("c-scroll", -60.);
        h.frame(0.);
        assert!(h.find("c-bar-title").unwrap().opacity > 0.9);
        let h = scene(Scene::FitGridNarrow);
        assert!((h.find("c-grid-card-0").unwrap().rect.w - 300.).abs() < 0.5);
    }

    #[test]
    fn foundation_composes_responsive_cards_scroll_and_host_keyboard_actions() {
        for dark in [false, true] {
            let mut s = State::default();
            start(&mut s, Scene::Foundation);
            let mut h = Harness::new(s, view::<State>, (360., 800.), dark);
            assert_eq!(h.find("foundation-heading").unwrap().role, "heading");
            assert!(
                h.find("foundation-key-hint")
                    .unwrap()
                    .text
                    .contains("Enter")
            );
            assert_eq!(h.find("foundation-action-0").unwrap().role, "button");
            assert!(h.find("foundation-marker-0").is_some());
            let viewport = h.find("foundation-scroll").unwrap().rect;
            let a = h.find("foundation-card-0").unwrap().rect;
            let b = h.find("foundation-card-1").unwrap().rect;
            assert!(a.x >= 0. && a.x + a.w <= 360.5);
            assert!(b.y > a.y, "narrow cards wrap");
            h.update(|_, tx| tx.focus("foundation-action-0"));
            h.frame(0.);
            h.key(Key::Tab);
            h.frame(0.);
            assert!(h.find("foundation-action-1").unwrap().focused);
            h.key(Key::Enter);
            h.frame(0.);
            assert_eq!(h.state().foundation_selected, 1);
            assert!(h.find("foundation-marker-0").is_none());
            assert!(h.find("foundation-marker-1").is_some());
            assert_eq!(h.find("foundation-status").unwrap().role, "status");
            h.wheel_at(viewport.x + 20., viewport.y + 20., 0., -900.);
            for _ in 0..30 {
                h.frame(1. / 60.);
            }
            let last = h.find("foundation-action-5").unwrap().rect;
            assert!(last.y >= viewport.y && last.y + last.h <= viewport.y + viewport.h + 2.);
            h.update(|_, tx| tx.focus("foundation-action-5"));
            h.frame(0.);
            h.key(Key::Space);
            h.frame(0.);
            assert_eq!(h.state().foundation_selected, 5);
            assert!(h.find("foundation-marker-5").is_some());
        }
    }
}
