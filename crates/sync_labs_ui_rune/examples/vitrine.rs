use rune as r;
use sync_labs_ui_core::autosave::{Autosave, Draft, SAVED_FOR};
use sync_labs_ui_core::delayed::Delayed;
use sync_labs_ui_core::notice::{Feed, Notices};
use sync_labs_ui_core::one_open::OneOpen;
use sync_labs_ui_core::search;
use sync_labs_ui_core::sheet::{Origin, SheetState};
use sync_labs_ui_core::submit::Submit;
use sync_labs_ui_core::tween::Tween;
use sync_labs_ui_rune::{
    Accent, Avatar, AvatarKind, Banner, BannerKind, BarSize, Button, CheckBox, CheckCircle,
    ChipMenu, ClockSize, ColorTheme, CommandPalette, ContextMenu, CountUp, DropZone, EditableText,
    FONTS, FitGrid, Icon, Markdown, MenuItem, MenuStatus, Node, PaletteRow, Preset, ProgressBar,
    Ring, RingSize, RollClock, Segmented, Sheet, Sidebar, SidebarRow, SidebarSection, Surface,
    Switch, TextEdit, TextField, Theme, Toast, Tone, TopBar, bridge, col, drag_copy, fold_matches,
    icons, kind_tag, live_dot, live_strip, row, spacer, text, toast_stack,
};
use sync_labs_ui_tokens as tok;

mod vitrine_v2;
use vitrine_v2::Section as V2Section;

#[derive(Clone, Copy, Default)]
enum Scene {
    #[default]
    Overview,
    Palette,
    Brand,
    Typography,
    Springs,
    Shape,
    Icons,
    Kit,
    Controls,
    Identity,
    Fields,
    Frame,
    Today,
    Board,
    Panel,
    ThemeV2,
    ControlsV2,
    CompositionV2,
    ExistingV2,
    NewP2V2,
    FormsV2,
    NavigationV2,
    DataV2,
    FeedbackV2,
    ChartsMediaV2,
    MarketV2,
}

#[derive(Default)]
struct State {
    scene: Scene,
    moved: bool,
    reduced_motion: bool,
    qualification_surface: Option<sync_labs_ui_rune::CpuPixelSurface>,
    qualification_surface_updated: bool,
    /// `--glass-pure`: with RUNE_REDUCE_TRANSPARENCY=1 the menu keeps the translucent glass (Rune alone, no opaque fix), for the C6 vote.
    glass_pure: bool,
    view: usize,
    status: usize,
    on: bool,
    done: bool,
    checked: bool,
    searches: usize,
    projects_opened: usize,
    lifted: bool,
    card_opened: u32,
    live_active: bool,
    chips: OneOpen<&'static str>,
    prio: usize,
    proj: usize,
    task: TextEdit,
    task_submit: Submit,
    task_due: Option<f64>,
    comment: TextEdit,
    comment_submit: Submit,
    comment_due: Option<f64>,
    titulo: TextEdit,
    descricao: TextEdit,
    codigo: TextEdit,
    drafts: Autosave<&'static str>,
    outbox: Vec<(&'static str, String)>,
    now: f64,
    side_open: bool,
    grouped: bool,
    page: usize,
    bar_action: &'static str,
    hoje: Hoje,
    quadro: Quadro,
    painel: Painel,
    v2_theme: vitrine_v2::ThemeState,
    v2_controls: vitrine_v2::b::State,
    v2_composition: vitrine_v2::c::State,
    v2_existing: vitrine_v2::d::State,
    p2_new: vitrine_v2::p2_new::SampleState,
    forms: vitrine_v2::forms::SampleState,
    navigation: vitrine_v2::navigation::State,
    data: vitrine_v2::data::State,
    feedback: vitrine_v2::feedback::State,
    charts_media: vitrine_v2::charts_media::State,
    market: vitrine_v2::market::State,
}

impl AsMut<vitrine_v2::b::State> for State {
    fn as_mut(&mut self) -> &mut vitrine_v2::b::State {
        &mut self.v2_controls
    }
}
impl AsMut<vitrine_v2::c::State> for State {
    fn as_mut(&mut self) -> &mut vitrine_v2::c::State {
        &mut self.v2_composition
    }
}

impl AsMut<vitrine_v2::d::State> for State {
    fn as_mut(&mut self) -> &mut vitrine_v2::d::State {
        &mut self.v2_existing
    }
}

fn color(tok::Rgba(r, g, b, a): tok::Rgba) -> r::Color {
    r::color::hex(&format!("#{r:02X}{g:02X}{b:02X}{a:02X}")).unwrap()
}

fn hex(tok::Rgba(r, g, b, a): tok::Rgba) -> String {
    if a == 255 {
        format!("#{r:02X}{g:02X}{b:02X}")
    } else {
        format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
    }
}

fn style(token: tok::Text) -> r::TextStyle {
    r::TextStyle::new(token.size, f32::from(token.weight))
        .lh(token.line)
        .tracking(token.tracking)
        .features(if token.tnum { "'tnum' 1" } else { "" })
}

fn label(text: impl Into<String>, token: tok::Text, paint: tok::Rgba) -> r::El {
    r::text(text).font(style(token)).color(color(paint))
}

fn section(title: &str, t: &Tone) -> r::El {
    label(title, tok::TYPE.section, t.text)
}

fn shadow(t: &Tone, x: tok::ShadowLayer) -> r::Shadow {
    let c = match x.color {
        tok::ShadowColor::Color(c) => color(c),
        // The accepted shape uses only sep as its surface-dependent colour.
        tok::ShadowColor::Token("sep") => color(t.sep),
        tok::ShadowColor::Token(name) => panic!("unhandled approved shadow role: {name}"),
        tok::ShadowColor::AccentAlpha(alpha) => color(t.accent).alpha(alpha),
    };
    r::Shadow {
        x: x.x,
        y: x.y,
        blur: x.blur,
        spread: x.spread,
        color: c,
        inset: false,
    }
}

const ACCENTS: [(&str, Accent); 5] = [
    ("Azul", Accent::Blue),
    ("Índigo", Accent::Indigo),
    ("Brasa", Accent::Ember),
    ("Floresta", Accent::Forest),
    ("Sync Labs", Accent::SyncLabs),
];

fn palette_card(dark: bool, palette: ColorTheme, detail: bool) -> r::El {
    let theme = Theme::new(dark, Accent::Blue).with_color_theme(palette);
    let t = theme.tone();
    let title = if palette == ColorTheme::Standard {
        "Padrão · Grafite frio"
    } else {
        "Sync Labs · Essência Brandbook"
    };
    let id = if palette == ColorTheme::Standard {
        "standard"
    } else {
        "brand"
    };
    let mut panel = r::col()
        .key(format!("palette-{id}"))
        .w(412.)
        .padding(tok::SPACE.m)
        .gap(tok::SPACE.s)
        .fill(color(t.page))
        .radius(tok::RADIUS.card)
        .border(1., color(t.sep))
        .child(section(title, t))
        .child(label(
            format!("Página {} · texto {}", hex(t.page), hex(t.text)),
            tok::TYPE.callout,
            t.text2,
        ));
    for (name, accent) in ACCENTS {
        let a = theme.with_accent(accent).tone();
        let key = format!("{id}-{}", name.to_lowercase().replace(' ', "-"));
        let sample = r::row()
            .key(key)
            .center_y()
            .gap(tok::SPACE.s)
            .padding(tok::SPACE.xs)
            .radius(tok::RADIUS.row)
            .fill(color(t.card))
            .child(
                r::el()
                    .size(34., 24.)
                    .radius(tok::RADIUS.control)
                    .fill(color(a.accent))
                    .center()
                    .child(label("Aa", tok::TYPE.ui_strong, a.on_accent)),
            )
            .child(
                r::col()
                    .w(160.)
                    .gap(tok::SPACE.xxs)
                    .child(label(name, tok::TYPE.ui_strong, a.accent_text))
                    .child(label(
                        format!("{} · {}", hex(a.accent), hex(a.accent_text)),
                        tok::TYPE.callout,
                        a.text2,
                    )),
            );
        panel = panel.child(sample);
    }
    if detail {
        let colours = [
            ("Navegação", t.side),
            ("Bloco", t.tile),
            ("Cartão", t.card),
            ("Menu", t.menu),
            ("Painel", t.sheet),
            ("Seleção", t.selected),
        ];
        panel = panel
            .child(section("Superfícies", t))
            .child(
                r::row()
                    .gap(tok::SPACE.xs)
                    .children(colours.into_iter().map(|(name, c)| {
                        r::col()
                            .w(60.)
                            .gap(tok::SPACE.xxs)
                            .child(
                                r::el()
                                    .size(58., 28.)
                                    .radius(tok::RADIUS.check)
                                    .fill(color(c))
                                    .border(1., color(t.sep)),
                            )
                            .child(label(name, tok::TYPE.badge, t.text2))
                    })),
            );
        let states = [
            ("Ao vivo", t.live),
            ("Espera", t.orange),
            ("Urgente", t.red),
            ("Revisão", t.purple),
            ("Arquivada", t.gray),
        ];
        panel =
            panel
                .child(section("Estados", t))
                .child(r::row().gap(tok::SPACE.xs).children(states.into_iter().map(
                    |(name, c)| {
                        r::col()
                            .center()
                            .gap(tok::SPACE.xxs)
                            .child(
                                r::el()
                                    .size(22., 22.)
                                    .radius(tok::RADIUS.pill)
                                    .fill(color(c))
                                    .center()
                                    .child(label("✓", tok::TYPE.badge, t.on_status)),
                            )
                            .child(label(name, tok::TYPE.badge, t.text2))
                    },
                )));
        panel = panel.child(section("Avatares", t)).child(
            r::row().gap(tok::SPACE.s).children(
                t.avatar
                    .into_iter()
                    .chain([t.me])
                    .enumerate()
                    .map(|(i, c)| {
                        r::el()
                            .size(28., 28.)
                            .radius(tok::RADIUS.pill)
                            .fill(color(c))
                            .center()
                            .child(label(
                                ((b'A' + i as u8) as char).to_string(),
                                tok::TYPE.callout_strong,
                                tok::Rgba(255, 255, 255, 255),
                            ))
                    }),
            ),
        );
    }
    panel
}

fn palettes(dark: bool, brand_only: bool, detail: bool) -> r::El {
    let a = palette_card(dark, ColorTheme::Standard, detail);
    let b = palette_card(dark, ColorTheme::SyncLabs, detail);
    if brand_only {
        r::row().center().gap(tok::SPACE.l).child(b).child(a)
    } else {
        r::row().gap(tok::SPACE.l).child(a).child(b)
    }
}

fn typography(t: &Tone, detail: bool) -> r::El {
    let ty = tok::TYPE;
    let full = [
        ("Título grande", ty.large_title),
        ("Número", ty.number),
        ("Título do painel", ty.sheet_title),
        ("Título do diálogo", ty.dialog_title),
        ("Relógio maior", ty.clock_l),
        ("Seção", ty.section),
        ("Busca", ty.palette_input),
        ("Projeto", ty.project),
        ("Cabeçalho", ty.headline),
        ("Corpo", ty.body),
        ("Corpo ênfase", ty.body_emph),
        ("Corpo forte", ty.body_strong),
        ("Interface", ty.ui),
        ("Interface forte", ty.ui_strong),
        ("Metadados", ty.callout),
        ("Meta forte", ty.callout_strong),
        ("Relógio", ty.clock),
        ("Legenda", ty.caption),
        ("Legenda forte", ty.caption_strong),
        ("Selo", ty.badge),
    ];
    let sample = |(name, token): (&str, tok::Text)| {
        let string = if token.tnum {
            format!("{name} 012345")
        } else {
            name.to_owned()
        };
        r::row()
            .key(format!("type-{name}"))
            .center_y()
            .gap(tok::SPACE.s)
            .child(label(string, token, t.text))
            .child(label(
                format!("{} / {}", token.size, token.weight),
                ty.callout,
                t.text2,
            ))
    };
    if detail {
        r::row()
            .gap(tok::SPACE.x3)
            .child(
                r::col()
                    .w(400.)
                    .gap(tok::SPACE.xs)
                    .children(full[..10].iter().copied().map(sample)),
            )
            .child(
                r::col()
                    .w(400.)
                    .gap(tok::SPACE.xs)
                    .children(full[10..].iter().copied().map(sample)),
            )
    } else {
        r::col()
            .gap(tok::SPACE.xs)
            .child(section("Tipografia", t))
            .children([full[0], full[1], full[5], full[9]].into_iter().map(sample))
    }
}

fn springs(s: &State, t: &Tone, detail: bool) -> r::El {
    let tokens = tok::SPRING;
    let all = [
        ("press", tokens.press),
        ("pop", tokens.pop),
        ("toggle", tokens.toggle),
        ("slide", tokens.slide),
        ("glide", tokens.glide),
        ("sheet", tokens.sheet),
        ("banner", tokens.banner),
        ("fill", tokens.fill),
    ];
    let cell = |(name, spring): (&str, tok::SpringSpec)| {
        let w = if detail { 380. } else { 190. };
        r::col()
            .w(w)
            .gap(tok::SPACE.xxs)
            .child(label(
                format!(
                    "{name} · {:.2}s · quique {}",
                    spring.duration, spring.bounce
                ),
                tok::TYPE.callout,
                t.text,
            ))
            .child(
                r::el()
                    .key(format!("track-{name}"))
                    .w(w)
                    .h(32.)
                    .radius(tok::RADIUS.pill)
                    .fill(color(t.fill))
                    .child(
                        r::el()
                            .key(format!("spring-{name}"))
                            .size(24., 24.)
                            .radius(tok::RADIUS.pill)
                            .fill(color(t.accent))
                            .absolute(if s.moved { w - 28. } else { 4. }, 4.)
                            .motion(r::Spring::new(spring.duration, spring.bounce)),
                    ),
            )
    };
    let button = r::row()
        .key("motion-trigger")
        .center()
        .padding(tok::SPACE.s)
        .radius(tok::RADIUS.pill)
        .fill(color(t.accent))
        .role("button")
        .label("Ver transições")
        .focusable(true)
        .child(label("Ver transições", tok::TYPE.ui_strong, t.on_accent))
        .on_press(|s: &mut State| s.moved = !s.moved);
    if detail {
        r::col()
            .gap(tok::SPACE.m)
            .child(button)
            .child(
                r::row()
                    .gap(tok::SPACE.xl)
                    .child(
                        r::col()
                            .gap(tok::SPACE.m)
                            .children(all[..4].iter().copied().map(cell)),
                    )
                    .child(
                        r::col()
                            .gap(tok::SPACE.m)
                            .children(all[4..].iter().copied().map(cell)),
                    ),
            )
            .child(label(
                "Animações contínuas: brilho, pulso, fluxo",
                tok::TYPE.section,
                t.text,
            ))
            .child(loop_examples(t))
    } else {
        r::col()
            .gap(tok::SPACE.xs)
            .child(section("Molas", t))
            .child(button)
            .children([all[0], all[3]].into_iter().map(cell))
    }
}

// The three approved continuous motion samples use Rune's actual periodic tracks.
fn loop_examples(t: &Tone) -> r::El {
    let [shimmer, pulse, flow] = [
        tok::LOOP.shimmer.period,
        tok::LOOP.pulse.period,
        tok::LOOP.flow.period,
    ];
    let s = tok::LOOP.shimmer;
    let p = tok::LOOP.pulse;
    let f = tok::LOOP.flow;
    let accent = color(t.accent);
    let transparent = r::Color { a: 0., ..accent };
    let sample = |name: &str, period: f32, child: r::El| {
        r::col()
            .w(246.)
            .gap(tok::SPACE.xs)
            .child(label(
                format!("{name} - {period:.1}s"),
                tok::TYPE.body_strong,
                t.text,
            ))
            .child(
                r::el()
                    .w_full()
                    .h(48.)
                    .center()
                    .radius(tok::RADIUS.control)
                    .fill(color(t.fill))
                    .child(child),
            )
    };
    // Full-width gradient moves from -100% to +100%, clipped to the approved 3pt stripe.
    let stripe_w = 210.;
    let stripe = r::el()
        .key("loop-shimmer-track")
        .size(stripe_w, s.width)
        .fill(r::Color {
            a: s.base_alpha,
            ..accent
        })
        .clip_rounded(s.width / 2.)
        .child(
            r::el()
                .key("loop-shimmer")
                .size(stripe_w, s.width)
                .linear_gradient(
                    std::f32::consts::FRAC_PI_2,
                    [(0., transparent), (0.5, accent), (1., transparent)],
                )
                .looping(
                    r::LoopSpec::slide(f64::from(s.period), s.from, s.to).easing(r::Easing::LINEAR),
                ),
        );
    // A fixed live point surrounded by the approved opacity halo.
    let dot = r::el()
        .size(18., 18.)
        .child(
            r::el()
                .key("loop-pulse")
                .size(18., 18.)
                .radius(tok::RADIUS.pill)
                .fill(color(t.live))
                .looping(r::LoopSpec::opacity(f64::from(p.period), 0., p.low, p.high)),
        )
        .child(
            r::el()
                .size(10., 10.)
                .radius(tok::RADIUS.pill)
                .fill(color(t.live))
                .absolute(4., 4.),
        );
    // Shift one complete dash + gap per period; an extra dash at each edge
    // makes the repeat seamless while the viewport clips the moving strip.
    let step = f.dash[0] + f.dash[1];
    let dash_count = 16;
    let strip_w = step * dash_count as f32;
    let dash_track = r::el()
        .key("loop-flow-track")
        .size(step * 13., 2.)
        .clip_rounded(1.)
        .child(
            r::row()
                .key("loop-flow")
                .size(strip_w, 2.)
                .gap(f.dash[1])
                .absolute(-step, 0.)
                .children((0..dash_count).map(|_| r::el().size(f.dash[0], 2.).fill(accent)))
                .looping(
                    r::LoopSpec::slide(f64::from(f.period), [0., 0.], [step / strip_w, 0.])
                        .easing(r::Easing::LINEAR),
                ),
        );
    r::row().gap(tok::SPACE.l).children([
        sample("Brilho", shimmer, stripe),
        sample("Pulso", pulse, dot),
        sample("Fluxo", flow, dash_track),
    ])
}

fn shape(t: &Tone, dark: bool, detail: bool) -> r::El {
    let radius = tok::RADIUS;
    let all = [
        ("check", radius.check),
        ("control", radius.control),
        ("row", radius.row),
        ("field", radius.field),
        ("card", radius.card),
        ("menu", radius.menu),
        ("tile", radius.tile),
        ("group", radius.group),
        ("sheet", radius.sheet),
        ("column", radius.column),
        ("dialog", radius.dialog),
        ("chart", radius.chart),
        ("pill", radius.pill),
    ];
    let cell = |(name, value): (&str, f32)| {
        r::col()
            .center()
            .gap(tok::SPACE.xxs)
            .child(
                r::el()
                    .size(48., 48.)
                    .fill(color(t.card))
                    .radius(value)
                    .border(1., color(t.sep)),
            )
            .child(label(format!("{name} {value}"), tok::TYPE.callout, t.text2))
    };
    let layers = if dark {
        tok::SHADOW.card.dark
    } else {
        tok::SHADOW.card.light
    };
    let card = layers.into_iter().fold(
        r::el()
            .size(150., 68.)
            .radius(radius.card)
            .fill(color(t.card))
            .center()
            .child(label("Sombra do cartão", tok::TYPE.ui, t.text)),
        |e, x| e.box_shadow(shadow(t, x)),
    );
    if detail {
        r::col()
            .gap(tok::SPACE.l)
            .child(
                r::row()
                    .gap(tok::SPACE.m)
                    .children(all[..7].iter().copied().map(cell)),
            )
            .child(
                r::row()
                    .gap(tok::SPACE.m)
                    .children(all[7..].iter().copied().map(cell)),
            )
            .child(section("Espaçamento", t))
            .child(
                r::row().center_y().gap(tok::SPACE.m).children(
                    [
                        tok::SPACE.xxs,
                        tok::SPACE.xs,
                        tok::SPACE.s,
                        tok::SPACE.m,
                        tok::SPACE.l,
                        tok::SPACE.xl,
                        tok::SPACE.xxl,
                        tok::SPACE.x3,
                        tok::SPACE.x4,
                    ]
                    .into_iter()
                    .map(|w| {
                        r::col()
                            .center()
                            .gap(tok::SPACE.xs)
                            .child(r::el().size(w, 28.).fill(color(t.accent)))
                            .child(label(w.to_string(), tok::TYPE.callout, t.text2))
                    }),
                ),
            )
            .child(section("Superfícies", t))
            .child(card)
    } else {
        r::col()
            .gap(tok::SPACE.s)
            .child(section("Forma", t))
            .child(card)
    }
}

const fn rune_icon(i: &Icon) -> r::Icon {
    r::Icon {
        name: i.name(),
        view: i.view(),
        body: i.body(),
    }
}
static SAMPLES: [r::Icon; 10] = [
    rune_icon(&icons::HOJE),
    rune_icon(&icons::TAREFAS),
    rune_icon(&icons::PROJETOS),
    rune_icon(&icons::AGENTES),
    rune_icon(&icons::ROTINAS),
    rune_icon(&icons::BUSCAR),
    rune_icon(&icons::AJUSTES),
    rune_icon(&icons::BARRA_LATERAL),
    rune_icon(&icons::MAIS),
    rune_icon(&icons::VISTO),
];
const ICON_LABELS: [&str; 10] = [
    "Hoje",
    "Tarefas",
    "Projetos",
    "Agentes",
    "Rotinas",
    "Buscar",
    "Preferências",
    "Barra lateral",
    "Nova tarefa",
    "Concluir",
];

fn icon_samples(t: &Tone, detail: bool) -> r::El {
    let draw = |i: usize| {
        let sample = r::col()
            .key(format!("icon-{}", SAMPLES[i].name))
            .center()
            .gap(tok::SPACE.xs)
            .child(r::icon(&SAMPLES[i], if detail { 40. } else { 24. }).color(color(t.text)))
            .child(label(ICON_LABELS[i], tok::TYPE.callout, t.text2));
        if detail {
            sample.child(r::row().center().gap(tok::SPACE.m).children(
                [16., 24., 32.].map(|size| r::icon(&SAMPLES[i], size).color(color(t.accent_text))),
            ))
        } else {
            sample
        }
    };
    if detail {
        r::col()
            .gap(tok::SPACE.xl)
            .child(r::row().justify_between().children((0..5).map(draw)))
            .child(r::row().justify_between().children((5..10).map(draw)))
    } else {
        r::col()
            .gap(tok::SPACE.s)
            .child(section("Ícones", t))
            .child(r::row().gap(tok::SPACE.m).children((0..5).map(draw)))
    }
}

/// L6 controls with the accepted R1 options; the marked checks prove `on_status` in `--tree`.
fn controls(s: &State, theme: &Theme) -> r::El {
    let t = theme.tone();
    let status = [t.accent, t.live, t.orange, t.red, t.gray][s.status];
    let ink = if s.status == 0 {
        t.on_accent
    } else {
        t.on_status
    };
    let gap = tok::SPACE.l;
    bridge::el(
        col()
            .gap(gap)
            .w(340.)
            .child(
                row()
                    .gap(tok::SPACE.s)
                    .align(sync_labs_ui_rune::Align::Center)
                    .child(
                        Button::accent_round("ctl-round", &icons::MAIS, "Nova tarefa")
                            .on_press(|s: &mut State, _| s.done = !s.done)
                            .build(theme),
                    )
                    .child(
                        Button::icon("ctl-icon", &icons::BUSCAR, "Buscar")
                            .on_press(|s: &mut State, _| s.searches += 1)
                            .build(theme),
                    )
                    .child(
                        Button::icon("ctl-off", &icons::AJUSTES, "Preferências")
                            .disabled(true)
                            .build(theme),
                    ),
            )
            .child(
                Button::row("ctl-row", "Abrir projetos")
                    .leading_icon(&icons::PROJETOS)
                    .on_press(|s: &mut State, _| s.projects_opened += 1)
                    .build(theme),
            )
            // Rune text defaults to white; demo text takes the theme's text colour.
            .child(
                sync_labs_ui_rune::text(format!(
                    "Buscas: {} | Projetos abertos: {}",
                    s.searches, s.projects_opened
                ))
                .color(t.text),
            )
            .child(
                Segmented::new("ctl-seg", &["Quadro", "Lista"], s.view)
                    .width(220.)
                    .label("Vista")
                    .on_pick(|s: &mut State, i, _| s.view = i)
                    .build(theme),
            )
            .child(
                Segmented::new(
                    "ctl-status",
                    &["A fazer", "Fazendo", "Aguarda", "Urgente", "Feito"],
                    s.status,
                )
                .width(340.)
                .label("Status")
                .tint(status, ink)
                .on_pick(|s: &mut State, i, _| s.status = i)
                .build(theme),
            )
            .child(
                row()
                    .gap(gap)
                    .align(sync_labs_ui_rune::Align::Center)
                    .child(
                        Switch::new("ctl-switch", s.on, "Notificações")
                            .on_toggle(|s: &mut State, _| s.on = !s.on)
                            .build(theme),
                    )
                    .child(
                        CheckCircle::new("ctl-circle", s.done, "Concluir tarefa")
                            .on_press(|s: &mut State, _| s.done = !s.done)
                            .build(theme),
                    )
                    .child(
                        CheckBox::new("ctl-box", s.checked, "Marcar tarefa")
                            .on_toggle(|s: &mut State, _| s.checked = !s.checked)
                            .build(theme),
                    ),
            ),
    )
}

/// L7 identity pieces with the accepted R2 options (avatar 3, surface 1, live 2); texts from the
/// accepted HTML. Rune text defaults to white, so every text takes a theme colour.
fn identity(s: &State, theme: &Theme) -> r::El {
    let t = theme.tone();
    let say = |words: &str, token: tok::Text, paint: tok::Rgba| {
        sync_labs_ui_rune::text(words).style(token).color(paint)
    };
    let strong = tok::Text {
        weight: 700,
        ..tok::TYPE.body
    };
    // `.caption`/`small` in the HTML: callout size on the body's line.
    let small = tok::Text {
        line: tok::TYPE.body.line,
        ..tok::TYPE.callout
    };
    let title = |words: &str| say(words, tok::TYPE.section, t.text);
    let body = |words: &str| say(words, tok::TYPE.body, t.text).wrap();
    let caption = |words: &str| say(words, small, t.text2);

    let people = [
        ("p1", "Ana", AvatarKind::Person, "Pessoa"),
        ("p2", "Bruno", AvatarKind::Person, "Pessoa"),
        ("a1", "Agente Alfa", AvatarKind::Agent, "Agente"),
        ("a2", "Agente Beta", AvatarKind::Agent, "Agente"),
        ("me", "Você", AvatarKind::Person, "Seu perfil"),
        ("empty", "", AvatarKind::Person, "Sem nome"),
    ];
    let list = people.iter().map(|&(id, name, kind, kind_name)| {
        let shown = if name.is_empty() { "Sem nome" } else { name };
        let mut av = Avatar::new(id, name, kind, 36.).label(format!("{shown} · {kind_name}"));
        if id == "me" {
            av = av.me();
        }
        row()
            .gap(tok::SPACE.m)
            .pad(tok::SPACE.xs)
            .align(sync_labs_ui_rune::Align::Center)
            .child(av.build(theme).key(format!("av-{id}-36")))
            .child(say(shown, strong, t.text))
            .child(spacer())
            .child(kind_tag(theme, format!("tag-{id}"), kind_name))
    });
    let sizes = |prefix: &str, kind: AvatarKind, id: &str, name: &str| {
        row()
            .gap(tok::SPACE.s)
            .align(sync_labs_ui_rune::Align::End)
            .children(tok::SIZE.avatar.iter().map(|&n| {
                col()
                    .gap(tok::SPACE.xs)
                    .align(sync_labs_ui_rune::Align::Center)
                    .child(
                        Avatar::new(id, name, kind, n)
                            .build(theme)
                            .key(format!("av-{prefix}-{n}")),
                    )
                    .child(caption(&n.to_string()))
            }))
    };
    let avatars = col()
        .key("id-avatar")
        .w(300.)
        .gap(tok::SPACE.s)
        .child(title("Na lista"))
        .children(list)
        .child(title("Todos os tamanhos"))
        .child(caption("Pessoa"))
        .child(sizes("p", AvatarKind::Person, "p1", "Ana"))
        .child(caption("Agente"))
        .child(sizes("a", AvatarKind::Agent, "a1", "Agente Alfa"));

    let heading = |name: &str, note: &str| {
        row()
            .gap(tok::SPACE.s)
            .justify_between()
            .wrap_children()
            .align(sync_labs_ui_rune::Align::Center)
            .child(say(name, strong, t.text))
            .child(caption(note))
    };
    let mut surfaces = col()
        .key("id-surface")
        .w(260.)
        .gap(tok::SPACE.m)
        .child(title("Cartão interativo"))
        .child(
            Surface::card(
                "sup-card",
                col()
                    .gap(tok::SPACE.m)
                    .child(heading("Revisão de projeto Alfa", "3 tarefas"))
                    .child(body(
                        "Um conteúdo mais longo permite conferir como o cartão se adapta quando o \
                         texto ocupa várias linhas na tela.",
                    ))
                    .child(say(
                        "Abrir detalhes →",
                        tok::Text {
                            weight: 600,
                            ..tok::TYPE.body
                        },
                        t.accent_text,
                    )),
            )
            .lifted(s.lifted)
            .on_lift(|s: &mut State, on, _| s.lifted = on)
            .action("Abrir detalhes", |s: &mut State, _| s.card_opened += 1)
            .build(theme),
        );
    if s.card_opened > 0 {
        surfaces = surfaces.child(say(
            &format!("Detalhes abertos · {}", s.card_opened),
            tok::TYPE.body,
            t.green_text,
        ));
    }
    let surfaces = surfaces.child(title("Bloco informativo")).child(
        Surface::tile(
            "sup-tile",
            col()
                .gap(tok::SPACE.m)
                .child(heading("Resumo semanal", "Org Alfa"))
                .child(body(
                    "Um conteúdo mais longo permite conferir como o bloco se adapta quando o \
                     texto ocupa várias linhas na tela.",
                ))
                .child(caption("Apenas informativo · sem ação")),
        )
        .build(theme),
    );

    // `.live-card`: tile, radius 16, padding 16; the strip lies on the bottom 3 of the padding.
    let live_card = |key: &str, active: bool, state: &str, lines: Vec<Node>| {
        let inner = col()
            .gap(tok::SPACE.s)
            .pad_sides(
                tok::SPACE.l,
                tok::SPACE.l,
                if active {
                    tok::SPACE.l - tok::LOOP.shimmer.width
                } else {
                    tok::SPACE.l
                },
                tok::SPACE.l,
            )
            .child(
                row()
                    .gap(tok::SPACE.s)
                    .align(sync_labs_ui_rune::Align::Center)
                    .child(live_dot(
                        format!("{key}-dot"),
                        if active { t.live } else { t.gray },
                        active,
                    ))
                    .child(say(state, strong, t.text)),
            )
            .children(lines);
        let card = col()
            .key(key)
            .fill(t.tile)
            .radius(tok::RADIUS.tile)
            .clip(tok::RADIUS.tile)
            .child(inner);
        if active {
            card.child(live_strip(theme, format!("{key}-strip"), t.live))
        } else {
            card
        }
    };
    let on = s.live_active;
    let live = col()
        .key("id-live")
        .w(260.)
        .gap(tok::SPACE.m)
        .child(title("Exemplo interativo"))
        .child(live_card(
            "live-on",
            on,
            if on { "Em andamento" } else { "Parado" },
            vec![
                body("Agente Alfa · preparando relatório"),
                caption("Atividade atualizada"),
            ],
        ))
        .child(
            Button::row(
                "live-toggle",
                if on {
                    "Pausar demonstração"
                } else {
                    "Ativar demonstração"
                },
            )
            .on_press(|s: &mut State, _| s.live_active = !s.live_active)
            .build(theme),
        )
        .child(title("Compare"))
        .child(live_card(
            "live-off",
            false,
            "Parado",
            vec![caption("Agente Gama")],
        ));

    bridge::el(
        row()
            .gap(tok::SPACE.l)
            .align(sync_labs_ui_rune::Align::Start)
            .child(avatars)
            .child(surfaces)
            .child(live),
    )
}

/// A field that sends: the demo server answers 0.75 s later (as the accepted HTML).
const REPLY: f64 = 0.75;

/// L8 fields with the accepted R3 options (chip menu 2, text field 1, editable text 3); texts
/// from the accepted HTML. The open menu goes into `layer`.
fn fields(s: &State, theme: &Theme, layer: &mut Vec<Node>) -> r::El {
    let t = theme.tone();
    let say = |words: &str, token: tok::Text, paint: tok::Rgba| {
        sync_labs_ui_rune::text(words).style(token).color(paint)
    };
    let small = tok::Text {
        line: tok::TYPE.body.line,
        ..tok::TYPE.callout
    };
    let title = |words: &str| say(words, tok::TYPE.section, t.text);
    let caption = |words: &str| say(words, small, t.text2).wrap();
    let state = |words: &str| say(words, tok::TYPE.body, t.text2).wrap();
    let card = if theme.dark() {
        tok::SHADOW.card.dark
    } else {
        tok::SHADOW.card.light
    };
    // `.panel`: card, radius 14, padding 16, gap 12.
    let panel = |key: &str| {
        col()
            .key(key)
            .w(420.)
            .gap(tok::SPACE.m)
            .pad(tok::SPACE.l)
            .fill(t.card)
            .radius(tok::RADIUS.card)
            .shadow(theme, &card)
    };

    let mut chip = |key: &'static str, label: &str, items: &[&str], cur: usize| {
        ChipMenu::new(key, label, items)
            .current(Some(cur))
            .open(s.chips.is_open(&key))
            .on_toggle(move |s: &mut State, _| s.chips.toggle(key))
            .on_pick(move |s: &mut State, i, _| {
                if key == "cm-prioridade" {
                    s.prio = i
                } else {
                    s.proj = i
                }
                s.chips.close()
            })
            .on_close(|s: &mut State, _| s.chips.close())
            .build(theme, layer)
    };
    let prio = chip(
        "cm-prioridade",
        "Prioridade",
        &["Normal", "Alta", "Urgente"],
        s.prio,
    );
    let proj = chip(
        "cm-projeto",
        "Projeto",
        &["Org Alfa", "Org Beta", "Org Gama"],
        s.proj,
    );
    let open = if s.chips.is_open(&"cm-prioridade") {
        "Menu de Prioridade aberto."
    } else if s.chips.is_open(&"cm-projeto") {
        "Menu de Projeto aberto."
    } else {
        "Nenhum menu aberto."
    };
    // The open menu is an overlay: the minimum height keeps it inside this panel's crop.
    let chips = panel("cf-chip-menu")
        .min_h(256.)
        .child(title("Detalhe de uma tarefa"))
        .child(caption("Abra Prioridade ou Projeto; o outro menu fecha."))
        .child(row().gap(tok::SPACE.s).child(prio).child(proj))
        .child(
            Button::row("cm-fora", "Área fora dos menus")
                .on_press(|s: &mut State, _| s.chips.close())
                .build(theme),
        )
        .child(state(open).live_region());

    let sent = |submit: &Submit, idle: &'static str| {
        if submit.locked() { "Enviando…" } else { idle }
    };
    let task = TextField::new("tf-task", &s.task, s.task_submit.locked())
        .icon(&icons::MAIS)
        .placeholder("Ex.: revisar relatório")
        .label("Texto da tarefa")
        .sending("Enviando…")
        .on_edit(|s: &mut State| &mut s.task)
        .on_submit(|s: &mut State, tx| {
            s.task_submit.text = s.task.text().into();
            if s.task_submit.submit().is_some() {
                s.task_due = Some(tx.clock() + REPLY);
                tx.wake_after(REPLY);
            }
        })
        .build(theme);
    let comment = TextField::new("tf-comment", &s.comment, s.comment_submit.locked())
        .icon(&icons::MAIS)
        .placeholder("Digite ou cole texto")
        .label("Seu comentário")
        .sending("Enviando…")
        .multiline()
        .rows(1, 6)
        .on_edit(|s: &mut State| &mut s.comment)
        .on_submit(|s: &mut State, tx| {
            s.comment_submit.text = s.comment.text().into();
            if s.comment_submit.submit().is_some() {
                s.comment_due = Some(tx.clock() + REPLY);
                tx.wake_after(REPLY);
            }
        })
        .build(theme);
    let texts = panel("cf-text-field")
        .child(title("Nova tarefa"))
        .child(caption("Texto da tarefa"))
        .child(task)
        .child(state(sent(&s.task_submit, "Pressione Enter para enviar.")).live_region())
        .child(caption("Seu comentário"))
        .child(comment)
        .child(
            state(sent(
                &s.comment_submit,
                "Enter envia. Shift+Enter quebra a linha.",
            ))
            .live_region(),
        );

    let saved = |k: &'static str| {
        s.drafts
            .drafts
            .get(k)
            .is_some_and(|d| d.saved_visible(s.now))
    };
    let titulo = EditableText::new("et-titulo", "titulo", &s.titulo)
        .label("Título")
        .style(tok::TYPE.sheet_title)
        .saved("Salvo", saved("titulo"))
        .bind(
            |s: &mut State| &mut s.titulo,
            |s| &mut s.drafts,
            |s| &mut s.outbox,
        )
        .build(theme);
    let descricao = EditableText::new("et-descricao", "descricao", &s.descricao)
        .label("Descrição")
        .multiline()
        .rows(2, 12)
        .saved("Salvo", saved("descricao"))
        .bind(
            |s: &mut State| &mut s.descricao,
            |s| &mut s.drafts,
            |s| &mut s.outbox,
        )
        .build(theme);
    let codigo = EditableText::new("et-codigo", "codigo", &s.codigo)
        .label("Identificador")
        .saved("Salvo", saved("codigo"))
        .bind(
            |s: &mut State| &mut s.codigo,
            |s| &mut s.drafts,
            |s| &mut s.outbox,
        )
        .build(theme);
    let editable = panel("cf-editable-text")
        .child(title("Detalhe da tarefa"))
        .child(titulo)
        .child(state("Edite o título."))
        .child(descricao)
        .child(state("O texto salva após a pausa."))
        .child(title("Campo estruturado"))
        .child(codigo)
        .child(state("Salva apenas ao pressionar Enter ou sair."))
        .child(caption(
            "Nenhum botão de salvar. A confirmação desaparece depois de 1,5 s.",
        ));

    bridge::el(
        row()
            .gap(tok::SPACE.xl)
            .align(sync_labs_ui_rune::Align::Start)
            .child(col().gap(tok::SPACE.m).child(chips).child(texts))
            .child(editable),
    )
}

/// The `campos` scene: drafts loaded as the server sent them; Prioridade open for the capture.
fn campos(s: &mut State) {
    s.scene = Scene::Fields;
    s.chips.toggle("cm-prioridade");
    for (key, edit, text, structured) in [
        ("titulo", &mut s.titulo, "Planejar revisão", false),
        (
            "descricao",
            &mut s.descricao,
            "Organizar os próximos passos.",
            false,
        ),
        ("codigo", &mut s.codigo, "ALFA-01", true),
    ] {
        let mut d = Draft::new(structured);
        d.load(text.into());
        s.drafts.drafts.insert(key, d);
        edit.set_text(text);
    }
}

/// The `campos` scene's app side: autosave ticks and the demo server's answers.
fn poll(s: &mut State, now: f64, tx: &mut r::Tx) -> bool {
    if let Scene::FeedbackV2 = s.scene {
        return vitrine_v2::feedback::poll(&mut s.feedback, now, tx);
    }
    if let Scene::ExistingV2 = s.scene {
        return vitrine_v2::d::poll(&mut s.v2_existing, now, &mut bridge::tx(tx));
    }

    if let Scene::ControlsV2 = s.scene {
        return vitrine_v2::b::poll(&mut s.v2_controls, now, &mut bridge::tx(tx));
    }
    if let Scene::CompositionV2 = s.scene {
        return vitrine_v2::c::poll(&mut s.v2_composition, now, &mut bridge::tx(tx));
    }

    if let Scene::Today = s.scene {
        return hoje_poll(&mut s.hoje, now, tx);
    }
    if let Scene::Board = s.scene {
        return quadro_poll(&mut s.quadro, now, tx);
    }
    if let Scene::Panel = s.scene {
        return painel_poll(&mut s.painel, now, tx);
    }
    if !matches!(s.scene, Scene::Fields) {
        return false;
    }
    let shown = |s: &State, t: f64| {
        s.drafts
            .drafts
            .values()
            .filter(|d| d.saved_visible(t))
            .count()
    };
    let before = shown(s, s.now);
    s.now = now;
    let due = s.drafts.tick_all(now);
    s.outbox.extend(due);
    let mut changed = !s.outbox.is_empty();
    // The demo server accepts every draft at once.
    for (k, _) in std::mem::take(&mut s.outbox) {
        if let Some(d) = s.drafts.drafts.get_mut(k) {
            d.done(now);
        }
        tx.wake_after(std::time::Duration::from_secs_f64(SAVED_FOR));
    }
    for (due, submit, edit) in [
        (&mut s.task_due, &mut s.task_submit, &mut s.task),
        (&mut s.comment_due, &mut s.comment_submit, &mut s.comment),
    ] {
        if due.is_some_and(|d| now >= d) {
            *due = None;
            submit.done();
            if submit.text.is_empty() {
                edit.clear()
            }
            changed = true;
        }
    }
    changed || shown(s, now) != before
}

const PAGES: [&str; 7] = [
    "Hoje", "Tarefas", "Projetos", "Agentes", "Rotinas", "Org Alfa", "Org Beta",
];

/// The `moldura` scene (R4): sidebar, top bar and fit grid as one window, built only from the
/// library's layout and components. Texts from `sidebar-3.html`, `top-bar-1.html` and
/// `fit-grid-2.html`.
fn moldura(s: &State, theme: &Theme, glass_off: bool) -> Node {
    let t = theme.tone();
    let say = |words: &str, token: tok::Text, paint: tok::Rgba| {
        sync_labs_ui_rune::text(words).style(token).color(paint)
    };
    let strong = tok::Text {
        weight: 700,
        ..tok::TYPE.body
    };
    // `.caption`/`small` in the HTML: callout size on the body's line.
    let small = tok::Text {
        line: tok::TYPE.body.line,
        ..tok::TYPE.callout
    };
    let page = |i: usize, key: &str, icon: &'static Icon| {
        SidebarRow::new(key, PAGES[i])
            .icon(icon)
            .selected(s.page == i)
            .on_select(move |s: &mut State, _| s.page = i)
    };
    let mut side = Sidebar::new(s.side_open);
    if s.grouped {
        side = side.grouped();
    }
    let side = side
        .label("Navegação de exemplo")
        .header(col().child(say("Org Alfa", strong, t.text)).child(say(
            "Espaço de trabalho",
            small,
            t.text2,
        )))
        .row(page(0, "sb-hoje", &icons::HOJE).count(4))
        .row(page(1, "sb-tarefas", &icons::TAREFAS).count(12))
        .row(page(2, "sb-projetos", &icons::PROJETOS).count(3))
        .row(page(3, "sb-agentes", &icons::AGENTES).count(2))
        .row(page(4, "sb-rotinas", &icons::ROTINAS))
        .section(
            SidebarSection::new("sb-orgs", "Organizações")
                .row(page(5, "sb-org-alfa", &icons::PROJETOS).count(8))
                .row(page(6, "sb-org-beta", &icons::PROJETOS).count(5)),
        )
        .footer(
            col().child(say("Sincronizado", small, t.text2)).child(
                row()
                    .gap(tok::SPACE.s)
                    .align(sync_labs_ui_rune::Align::Center)
                    .child(sync_labs_ui_rune::icon(&icons::AGENTES, 16.).color(t.text))
                    .child(say("Você", strong, t.text)),
            ),
        )
        .build(theme);

    let toggle = if s.side_open {
        "Recolher barra lateral"
    } else {
        "Abrir barra lateral"
    };
    let bar = TopBar::new("bar", PAGES[s.page])
        .reduced_transparency(glass_off && !s.glass_pure)
        .leading(
            Button::icon("bar-sidebar", &icons::BARRA_LATERAL, toggle)
                .expanded(s.side_open)
                .controls("sidebar")
                .on_press(|s: &mut State, _| s.side_open = !s.side_open)
                .build(theme),
        )
        .trailing(
            Button::icon("bar-search", &icons::BUSCAR, "Buscar")
                .on_press(|s: &mut State, _| s.bar_action = "Buscar")
                .build(theme),
        )
        .trailing(
            Button::accent_round("bar-new", &icons::MAIS, "Criar tarefa")
                .on_press(|s: &mut State, _| s.bar_action = "Criar tarefa")
                .build(theme),
        )
        .build(theme);

    let cards = [
        ("Em andamento", 4),
        ("Aguardando revisão", 12),
        ("Concluídas", 8),
        ("Projetos com texto mais longo", 3),
        ("Rotinas", 6),
    ];
    let grid = FitGrid::new("fg-grid", 240., tok::SPACE.m)
        .cells(cards.iter().enumerate().map(|(i, &(name, n))| {
            col()
                .key(format!("fg-{i}"))
                .pad(tok::SPACE.m)
                .radius(tok::RADIUS.card)
                .fill(t.tile)
                .gap(tok::SPACE.xs)
                .child(say(&n.to_string(), tok::TYPE.number, t.text))
                .child(say(name, strong, t.text).wrap())
                .child(say("Org Alfa", small, t.text2))
        }))
        .build();
    let mut content = col()
        .key("frame-content")
        .w_full()
        .pad(tok::SPACE.l)
        .gap(tok::SPACE.m)
        .child(say("Sync Labs / Org Alfa", small, t.text2))
        .child(say(PAGES[s.page], tok::TYPE.large_title, t.text).key("frame-title"))
        .child(grid);
    if !s.bar_action.is_empty() {
        content = content.child(
            say(&format!("Ação: {}", s.bar_action), tok::TYPE.body, t.text2)
                .key("frame-state")
                .live_region(),
        );
    }
    let content = content.children((1..=9).map(|i| {
        col()
            .key(format!("proj-{i}"))
            .pad(tok::SPACE.m)
            .radius(tok::RADIUS.tile)
            .fill(t.tile)
            .min_h(90.)
            .child(say(&format!("Projeto {i}"), strong, t.text))
            .child(say("Tarefas e progresso de exemplo", small, t.text2))
    }));
    row()
        .key("frame")
        .w_full()
        .h_full()
        .fill(t.page)
        .child(side)
        .child(
            col()
                .key("frame-main")
                .grow(1.)
                .min_w(0.)
                .h_full()
                .scroll_y()
                .animate(tok::SPRING.glide)
                .child(col().key("frame-body").w_full().child(bar).child(content)),
        )
}

/// The `hoje` scene (R5): the Hoje screen with the four accepted pieces (count-up 1, ring 4,
/// toast 4, roll-clock 2) among the pieces already accepted. Texts and values from the accepted
/// HTMLs; demo buttons as theirs.
#[derive(Default)]
struct Hoje {
    opened: bool,
    /// `hoje-aviso`: one notice shown at once and held, as the HTML's still capture.
    held_toast: bool,
    now: f64,
    counts: [Option<Tween>; 3],
    week: Option<Tween>,
    proj: Option<Tween>,
    clock_from: f64,
    clock_base: u64,
    done: [bool; 3],
    pending: [bool; 3],
    sending: Delayed<usize>,
    notices: Notices<usize>,
}

const COUNTS: [(&str, u64, &str); 3] = [
    ("Em andamento", 9, "agentes trabalhando agora"),
    ("Para você", 0, "tarefas suas abertas"),
    ("Concluídas na semana", 128, "em Org Alfa"),
];
const TASKS: [(&str, &str); 3] = [
    ("ALF-15", "Revisar material de lançamento"),
    ("ALF-16", "Ajustar texto do convite"),
    ("ALF-17", "Conferir lista de presença"),
];
/// 1b:432: the check sends 0.9 s after the press.
const SEND_AFTER: f64 = 0.9;

fn tween(from: f64, to: f64, now: f64, d: f32) -> Option<Tween> {
    let mut t = Tween::new(from);
    t.retarget(to, now, f64::from(d));
    Some(t)
}

/// Opening the screen: counts from 0 and rings from 0 to their values.
fn hoje_open(h: &mut Hoje, now: f64) {
    for (c, (_, v, _)) in h.counts.iter_mut().zip(COUNTS) {
        *c = tween(0., v as f64, now, tok::TWEEN.count);
    }
    h.week = tween(0., 0.64, now, tok::TWEEN.ring);
    h.proj = tween(0., 0.40, now, tok::TWEEN.ring);
}

fn hoje_change(h: &mut Hoje, now: f64, d: i64) {
    let c = h.counts[0].get_or_insert(Tween::new(9.));
    let to = (c.target() as i64 + d).max(0) as f64;
    c.retarget(to, now, f64::from(tok::TWEEN.count));
}

fn hoje_rings(h: &mut Hoje, now: f64, from: f64, to: f64) {
    h.week = tween(from, to, now, tok::TWEEN.ring);
    h.proj = tween(from, to, now, tok::TWEEN.ring);
}

fn hoje_clock(h: &mut Hoje, now: f64, secs: u64) {
    h.clock_from = now;
    h.clock_base = secs;
}

fn hoje_poll(h: &mut Hoje, now: f64, tx: &mut r::Tx) -> bool {
    h.now = now;
    if !h.opened {
        h.opened = true;
        hoje_open(h, now);
        h.clock_from = now;
        h.clock_base = 12 * 60 + 3;
        if h.held_toast {
            h.done[0] = true;
            let id = h.notices.show(0, now);
            h.notices.hold(id, true, now);
        }
    }
    for i in h.sending.due(now) {
        h.pending[i] = false;
        h.done[i] = true;
        h.notices.show(i, now);
    }
    h.notices.tick(now);
    let moving = h
        .counts
        .iter()
        .chain([&h.week, &h.proj])
        .flatten()
        .any(|t| !t.settled(now));
    if moving || h.notices.next_due(now).is_some() {
        tx.wake_after(std::time::Duration::ZERO);
    }
    // The clock ticks on whole seconds from its start.
    tx.wake_at(h.clock_from + (now - h.clock_from).floor() + 1.);
    true
}

fn spoken(secs: u64) -> String {
    match secs / 60 {
        1 => "1 minuto".into(),
        m if m < 60 => format!("{m} minutos"),
        m => format!("{} h {} min", m / 60, m % 60),
    }
}

/// `FitGrid`'s layout (a wrapping row, cells `grow(1)` from basis 0 with `min_w`) for cells the
/// showcase composes in Rune directly.
fn fit(key: &str, min: f32, gap: f32, cells: impl IntoIterator<Item = r::El>) -> r::El {
    r::row()
        .key(key.to_owned())
        .w_full()
        .gap(gap)
        .flex_wrap()
        .items_stretch()
        .children(cells.into_iter().map(|c| c.grow(1.).min_w(min)))
}

fn hoje(s: &State, theme: &Theme, reduced: bool, layer: &mut Vec<Node>) -> r::El {
    let h = &s.hoje;
    let t = theme.tone();
    let sp = tok::SPACE;
    let say = |words: &str, token: tok::Text, paint: tok::Rgba| label(words, token, paint);
    // `.eyebrow`: callout size, 600, on the body line.
    let eyebrow = tok::Text {
        weight: 600,
        line: tok::TYPE.body.line,
        ..tok::TYPE.callout
    };
    let dot = |c: tok::Rgba| r::el().size(sp.s, sp.s).radius(sp.s / 2.).fill(color(c));
    let tl = |words: &str, c: Option<tok::Rgba>| {
        let mut e = r::row().gap(sp.xs).center_y();
        if let Some(c) = c {
            e = e.child(dot(c));
        }
        e.child(say(words, tok::TYPE.callout_strong, t.text2))
    };
    // `.x-tile`: tile, radius 16, padding 14 × 16, gap 4.
    let tile = |key: &str| {
        r::col()
            .key(key.to_owned())
            .gap(sp.xs)
            .px(sp.l)
            .py(sp.m + sp.xxs)
            .radius(tok::RADIUS.tile)
            .fill(color(t.tile))
    };
    let card = |key: &str| {
        let cards = if theme.dark() {
            tok::SHADOW.card.dark
        } else {
            tok::SHADOW.card.light
        };
        cards
            .iter()
            .fold(r::col().key(key.to_owned()), |e, l| {
                e.box_shadow(shadow(t, *l))
            })
            .gap(sp.m)
            .padding(sp.l)
            .radius(tok::RADIUS.card)
            .fill(color(t.card))
    };
    let now = h.now;
    let shown = |tw: &Option<Tween>| tw.map(|x| x.value(now, false));

    // Blocks with CountUp.
    let accents = [t.live, t.accent, t.gray];
    let blocks = fit(
        "hoje-blocos",
        170.,
        sp.m + sp.xxs,
        COUNTS.iter().enumerate().map(|(i, &(name, value, sub))| {
            let target = h.counts[i].map_or(value, |x| x.target() as u64);
            let n = shown(&h.counts[i]).map_or(target, |v| v.round() as u64);
            tile(&format!("cu-{i}"))
                .child(tl(name, Some(accents[i])))
                .child(bridge::el(
                    CountUp::new(format!("cu-n{i}"), target)
                        .shown(n)
                        .label(name)
                        .reduced_motion(reduced)
                        .build(theme),
                ))
                .child(say(sub, tok::TYPE.callout, t.text2))
        }),
    );

    // Rings: the Semana tile (76) and the Projeto Alfa card (56).
    let ring = |key: &str, tw: &Option<Tween>, fallback: f32, size, name: &str, on_tile: bool| {
        let target = tw.map_or(fallback, |x| x.target() as f32);
        bridge::el(
            Ring::new(key, target, size, name)
                .shown(shown(tw).map_or(target, |v| v as f32))
                .on_tile(on_tile)
                .reduced_motion(reduced)
                .build(theme),
        )
    };
    let week = tile("rg-week-tile").child(
        r::row()
            .grow(1.)
            .gap(sp.l)
            .center_y()
            .child(ring(
                "rg-week",
                &h.week,
                0.64,
                RingSize::Large,
                "Semana",
                true,
            ))
            .child(
                r::col()
                    .shrink()
                    .gap(sp.xs)
                    .child(tl("Semana", None))
                    .child(say("9 de 14 tarefas prontas", tok::TYPE.body_strong, t.text).wrap()),
            ),
    );
    let avatar = |id: &str, name: &str, kind, size: f32| {
        bridge::el(Avatar::new(id, name, kind, size).build(theme))
    };
    let overlap = -(sp.xs + sp.xxs);
    // Accepted `.x-avs .x-av { box-shadow: 0 0 0 2px card }` (the agent's clip-path cuts it off).
    let gap_ring = r::Shadow {
        x: 0.,
        y: 0.,
        blur: 0.,
        spread: 2.,
        color: color(t.card),
        inset: false,
    };
    let project = card("rg-proj-card")
        .child(
            r::row()
                .gap(sp.s)
                .center_y()
                .child(
                    r::col()
                        .grow(1.)
                        .child(say("Projeto Alfa", tok::TYPE.project, t.text))
                        .child(
                            r::row()
                                .gap(sp.xs)
                                .center_y()
                                .child(dot(t.avatar[0]))
                                .child(
                                    say("Org Alfa · 4 de 10 tarefas", tok::TYPE.callout, t.text2)
                                        .wrap()
                                        .shrink(),
                                ),
                        ),
                )
                .child(ring(
                    "rg-proj",
                    &h.proj,
                    0.40,
                    RingSize::Small,
                    "Projeto Alfa",
                    false,
                )),
        )
        .child(
            r::row()
                .child(avatar("ana", "Ana", AvatarKind::Person, 24.).box_shadow(gap_ring))
                .child(
                    avatar("bruno", "Bruno", AvatarKind::Person, 24.)
                        .ml(overlap)
                        .box_shadow(gap_ring),
                )
                .child(avatar("o1", "Agente Alfa", AvatarKind::Agent, 24.).ml(overlap)),
        );
    let rings = fit("hoje-aneis", 170., sp.m + sp.xxs, [week, project]);

    // Working now: the clock, small on the card and large on the panel.
    let secs = h.clock_base + (now - h.clock_from).max(0.).floor() as u64;
    let clock = sync_labs_ui_core::mmss::format(secs);
    let heard = format!("trabalhando há {}", spoken(secs));
    let agent = |id: &str, name: &str, live: bool| {
        let mut e = r::el().child(avatar(id, name, AvatarKind::Agent, 28.));
        if live {
            e = e
                .child(bridge::el(live_dot(format!("{id}-live"), t.live, true)).absolute(22., 22.));
        }
        e
    };
    let who = |id: &str, live: bool, title: &str, sub: &str| {
        r::row()
            .gap(sp.s)
            .center_y()
            .child(agent(id, title, live))
            .child(
                r::col()
                    .grow(1.)
                    .child(say(title, tok::TYPE.ui_strong, t.text))
                    .child(say(sub, tok::TYPE.callout, t.text2)),
            )
    };
    let alfa = card("ck-card")
        .child(who("o1", true, "Agente Alfa", "PC").child(bridge::el(
            RollClock::new("ck", &clock, ClockSize::Small, heard.clone()).build(theme),
        )))
        .child(say(
            "ALF-15 · Revisar material de lançamento",
            tok::TYPE.body_strong,
            t.text,
        ))
        // Accepted `.x-card { overflow: hidden }`: the strip follows the corners (a clip on
        // the card itself would cut its shadow).
        .child(
            r::el()
                .pin(Some(0.), Some(0.), Some(0.), Some(0.))
                .clip_rounded(tok::RADIUS.card)
                .child(bridge::el(live_strip(theme, "ck-strip", t.live)).pin(
                    Some(0.),
                    None,
                    Some(0.),
                    Some(0.),
                )),
        );
    let beta = card("ck-beta")
        .child(who(
            "a1",
            false,
            "Agente Beta",
            "Notebook · ainda sem início",
        ))
        .child(say(
            "ALF-16 · Ajustar texto do convite",
            tok::TYPE.body_strong,
            t.text,
        ));
    let working = fit("hoje-trabalhando", 220., sp.m, [alfa, beta]);
    let panel = card("ck-panel").child(
        who(
            "o1",
            true,
            "Agente Alfa está trabalhando",
            "PC · reserva até 14:30",
        )
        .child(bridge::el(
            RollClock::new("ckl", &clock, ClockSize::Large, heard).build(theme),
        )),
    );
    let section = |title: &str, body: r::El| {
        r::col()
            .gap(sp.m)
            .child(say(title, tok::TYPE.section, t.text))
            .child(body)
    };
    let screen = r::col()
        .key("hoje-tela")
        .grow(1.)
        .gap(sp.xxl)
        .padding(sp.l)
        .radius(tok::RADIUS.card)
        .border(1., color(t.sep))
        .fill(color(t.page))
        .child(
            r::row()
                .justify_between()
                .items_end()
                .child(r::col().child(say("Org Alfa", eyebrow, t.text2)).child(say(
                    "Hoje",
                    tok::TYPE.large_title,
                    t.text,
                )))
                .child(bridge::el(
                    Button::accent_round("hoje-nova", &icons::MAIS, "Nova tarefa").build(theme),
                )),
        )
        .child(blocks)
        .child(rings)
        .child(section("Trabalhando agora", working))
        .child(section("Painel da tarefa ALF-15", panel));

    // Para você: the check sends after 0.9 s and the notice shows; Desfazer brings it back.
    let rows = TASKS.iter().enumerate().map(|(i, &(id, name))| {
        let done = h.done[i];
        r::row()
            .key(format!("pv-row-{i}"))
            .gap(sp.m)
            .center_y()
            .py(sp.s)
            .border_sides([0., 0., 1., 0.], color(t.sep))
            .child(bridge::el(
                CheckCircle::new(
                    format!("pv-{i}"),
                    done || h.pending[i],
                    format!("Concluir {id}"),
                )
                .on_press(move |s: &mut State, tx| {
                    let h = &mut s.hoje;
                    if h.done[i] {
                        h.done[i] = false;
                    } else if h.sending.press(i, tx.clock(), SEND_AFTER) {
                        h.pending[i] = true;
                        tx.wake_after(SEND_AFTER);
                    }
                })
                .build(theme),
            ))
            .child(
                r::text(format!("{id} {name}"))
                    .font(style(tok::TYPE.body))
                    // Completed stays readable: secondary ink, never a faded layer.
                    .color(color(if done { t.text2 } else { t.text }))
                    .grow(1.)
                    .wrap(),
            )
            .child(bridge::el(kind_tag(
                theme,
                format!("pv-tag-{i}"),
                if done { "Concluída" } else { "A fazer" },
            )))
    });
    let quiet = |key: &str, words: &str, f: fn(&mut Hoje, f64)| {
        bridge::el(
            Button::row(key, words)
                .on_press(move |s: &mut State, tx| f(&mut s.hoje, tx.clock()))
                .build(theme),
        )
    };
    let side = r::col()
        .key("hoje-lado")
        .w(380.)
        .gap(sp.m)
        .padding(sp.l)
        .radius(tok::RADIUS.card)
        .border(1., color(t.sep))
        .fill(color(t.page))
        .child(say("Para você", tok::TYPE.section, t.text))
        .child(r::col().key("pv-lista").children(rows))
        .child(
            r::row()
                .key("hoje-demo")
                .gap(sp.s)
                .flex_wrap()
                .child(quiet("cu-open", "Abrir a tela de novo", hoje_open))
                .child(quiet("cu-plus", "+3", |h, now| hoje_change(h, now, 3)))
                .child(quiet("cu-minus", "−3", |h, now| hoje_change(h, now, -3)))
                .child(quiet("rg-up", "Anel 40 → 70", |h, now| {
                    hoje_rings(h, now, 0.4, 0.7)
                }))
                .child(quiet("rg-down", "Anel 70 → 40", |h, now| {
                    hoje_rings(h, now, 0.7, 0.4)
                }))
                .child(quiet("ck-958", "Pular para 09:58", |h, now| {
                    hoje_clock(h, now, 598)
                }))
                .child(quiet("ck-5958", "Pular para 59:58", |h, now| {
                    hoje_clock(h, now, 3598)
                })),
        );

    let toasts = h.notices.visible().iter().map(|n| {
        let (id, i) = (n.id(), *n.item());
        let task = TASKS[i].0;
        let toast = if n.undone() {
            Toast::new(format!("toast-{id}"), format!("Desfeito: {task} voltou"))
        } else {
            Toast::new(format!("toast-{id}"), format!("{task} concluída"))
                .action("Desfazer", move |s: &mut State, tx| {
                    let now = tx.clock();
                    if let Some(&i) = s.hoje.notices.undo(id, now) {
                        s.hoje.done[i] = false;
                    }
                })
                .remaining(n.fraction(now) as f32)
        };
        toast
            .on_hold(move |s: &mut State, held, tx| {
                let now = tx.clock();
                s.hoje.notices.hold(id, held, now)
            })
            .build(theme)
    });
    toast_stack("hoje-avisos", toasts, reduced, layer);

    r::col()
        .key("hoje")
        .w_full()
        .h_full()
        .padding(sp.xl)
        .fill(color(t.page))
        .scroll(r::ScrollSpec {
            stick_bottom: false,
        })
        .child(
            r::row()
                .w_full()
                .gap(sp.l)
                .items_start()
                .child(screen)
                .child(side),
        )
}

/// The `quadro` scene (R6): the Tarefas board with the three accepted pieces (progress-bar 4,
/// context-menu 3, drop-zone 4) among the pieces already accepted. Texts and cards from the
/// accepted HTMLs; demo buttons as theirs. `quadro-menu` opens the menu on ALF-15 and
/// `quadro-arraste` holds ALF-15 mid-drag over "Em revisão", as the HTMLs start.
#[derive(Default)]
struct Quadro {
    started: bool,
    start: Option<QuadroStart>,
    now: f64,
    cols: [Vec<&'static str>; 5],
    urgent: Vec<&'static str>,
    mine: Vec<&'static str>,
    cancelled: Vec<&'static str>,
    checks: [bool; 3],
    menu: Option<(&'static str, [f32; 2])>,
    no_person: bool,
    drag: Option<Grab>,
    /// The card last released with nowhere to land, and the count `DropZone::released` wants.
    back: Option<(&'static str, u32)>,
    backs: u32,
    by_keys: bool,
    rects: std::collections::HashMap<String, [f32; 4]>,
    notices: Notices<(&'static str, usize, usize, usize)>,
    said: String,
}

#[derive(Clone, Copy, PartialEq)]
enum QuadroStart {
    Menu,
    Drag,
}

#[derive(Clone, Copy)]
struct Grab {
    id: &'static str,
    from: usize,
    moved: bool,
    grab: [f32; 2],
    at: [f32; 2],
    over: Option<usize>,
    index: usize,
}

/// Columns of the board: key, name and its status colour (`Tone` field).
const COLS: [(&str, &str); 5] = [
    ("backlog", "Backlog"),
    ("todo", "A fazer"),
    ("doing", "Em andamento"),
    ("review", "Em revisão"),
    ("done", "Concluídas"),
];
/// id, title, priority ("alta", or "" — Urgente is the menu's), who.
const CARDS: [(&str, &str, &str, &str); 7] = [
    ("BET-3", "Organizar arquivos da Org Beta", "", "bruno"),
    ("ALF-12", "Ajustar texto do convite", "alta", "ana"),
    ("ALF-15", "Revisar material de lançamento", "", "agente"),
    ("ALF-16", "Conferir lista de presença", "", ""),
    ("ALF-9", "Enviar resumo da semana", "", "ana"),
    ("ALF-7", "Atualizar lista de contatos", "", "bruno"),
    ("BET-1", "Publicar calendário da Org Beta", "", "agente"),
];
const CHECKLIST: [&str; 3] = [
    "Conferir textos do folheto",
    "Revisar imagens da apresentação",
    "Aprovar com a Org Beta",
];
/// Rune's `DRAG_THRESHOLD` on Windows and macOS (`rune/src/drag_out/mod.rs:45`): a press that
/// travels less opens the card (1b 5.11).
const DRAG_START: f32 = 4.;

fn quadro_reset(q: &mut Quadro) {
    let start = q.start;
    *q = Quadro {
        start,
        started: q.started,
        now: q.now,
        rects: std::mem::take(&mut q.rects),
        cols: [
            vec!["BET-3"],
            vec!["ALF-12"],
            vec!["ALF-15"],
            vec!["ALF-16"],
            vec!["ALF-9", "ALF-7", "BET-1"],
        ],
        urgent: vec!["ALF-16"],
        checks: [true, true, false],
        ..Quadro::default()
    };
}

fn status_of(q: &Quadro, id: &str) -> Option<usize> {
    q.cols.iter().position(|c| c.contains(&id))
}

fn take_card(q: &mut Quadro, id: &str) -> Option<(usize, usize)> {
    let col = status_of(q, id)?;
    let at = q.cols[col].iter().position(|x| *x == id)?;
    q.cols[col].remove(at);
    Some((col, at))
}

fn move_card(q: &mut Quadro, id: &'static str, to: usize, at: usize) {
    take_card(q, id);
    let at = at.min(q.cols[to].len());
    q.cols[to].insert(at, id);
}

/// The accepted `openAt`: a pointer open at 45% × 55% of the card.
fn quadro_open_menu(q: &mut Quadro, id: &'static str, fx: f32, fy: f32) {
    if let Some(r) = q.rects.get(&format!("qd-card-{id}")) {
        q.menu = Some((id, [r[0] + r[2] * fx, r[1] + r[3] * fy]));
    }
}

/// The accepted `freeze('col')`: ALF-15 held over "Em revisão", the slot in sight behind the copy.
fn quadro_freeze(q: &mut Quadro) -> bool {
    let (Some(card), Some(col)) = (q.rects.get("qd-card-ALF-15"), q.rects.get("qd-col-3")) else {
        return false;
    };
    let (card, col) = (*card, *col);
    let last = q.cols[3]
        .iter()
        .filter_map(|c| q.rects.get(&format!("qd-card-{c}")))
        .map(|r| r[1] + r[3])
        .fold(None, |a: Option<f32>, b| Some(a.map_or(b, |a| a.max(b))));
    let slot_y = last.map_or(col[1] + 40., |b| b + 10.);
    q.drag = Some(Grab {
        id: "ALF-15",
        from: 2,
        moved: true,
        grab: [card[2] / 2., 10.],
        at: [col[0] + col[2] / 2. + 20., slot_y + card[3] * 0.45],
        over: Some(3),
        index: q.cols[3].len(),
    });
    true
}

fn quadro_drop(q: &mut Quadro, now: f64) {
    let Some(g) = q.drag.take() else { return };
    let Some(to) = g.over else {
        q.said = "Soltou fora de outra coluna: nada foi enviado.".into();
        return;
    };
    let (from, at) = take_card(q, g.id).unwrap_or((g.from, 0));
    q.cols[to].insert(g.index.min(q.cols[to].len()), g.id);
    q.notices.show((g.id, from, at, to), now);
    q.said = format!("{} foi para {}.", g.id, COLS[to].1);
}

fn quadro_drag(
    q: &mut Quadro,
    id: &'static str,
    d: &sync_labs_ui_rune::Drag,
    tx: &mut sync_labs_ui_rune::Tx<'_>,
) {
    use sync_labs_ui_core::drag;
    let p = d.window_point();
    match d.phase {
        sync_labs_ui_rune::Phase::Down => {
            let Some(r) = q.rects.get(&format!("qd-card-{id}")) else {
                return;
            };
            q.drag = Some(Grab {
                id,
                from: status_of(q, id).unwrap_or(0),
                moved: false,
                grab: [p[0] - r[0], p[1] - r[1]],
                at: p,
                over: None,
                index: 0,
            });
        }
        sync_labs_ui_rune::Phase::Move => {
            let Some(mut g) = q.drag else { return };
            if !g.moved && d.dx.hypot(d.dy) < DRAG_START {
                return;
            }
            g.moved = true;
            g.at = p;
            let cols: Vec<[f32; 4]> = (0..5)
                .map(|i| {
                    q.rects
                        .get(&format!("qd-col-{i}"))
                        .copied()
                        .unwrap_or_default()
                })
                .collect();
            g.over = drag::drop_to(g.from, drag::slot_at(p, &cols));
            g.index = g.over.map_or(0, |o| {
                let centres: Vec<f32> = q.cols[o]
                    .iter()
                    .filter(|&&c| c != id)
                    .filter_map(|c| q.rects.get(&format!("qd-card-{c}")))
                    .map(|r| r[1] + r[3] / 2.)
                    .collect();
                drag::index_at(p[1], &centres)
            });
            q.drag = Some(g);
            q.menu = None;
            // Rune lands a drag's Move commits at once unless asked: the neighbours slide.
            tx.animated();
        }
        sync_labs_ui_rune::Phase::Up => {
            let Some(g) = q.drag else { return };
            if g.moved && (d.cancelled() || g.over.is_none()) {
                q.backs += 1;
                q.back = Some((id, q.backs));
            }
            if d.cancelled() {
                q.drag = None;
                q.said = "Arraste cancelado: nada foi enviado.".into();
            } else if !g.moved {
                q.drag = None;
                q.said = format!("Abriria {id}: clicar sem arrastar abre o painel da tarefa.");
            } else if g.over.is_none() {
                q.drag = None;
                q.said = "Soltou na própria coluna ou fora do quadro: nada foi enviado.".into();
            } else {
                quadro_drop(q, tx.clock());
            }
        }
    }
}

fn quadro_poll(q: &mut Quadro, now: f64, tx: &mut r::Tx) -> bool {
    q.now = now;
    let mut changed = false;
    if !q.started {
        q.started = true;
        quadro_reset(q);
        changed = true;
    }
    // The starting state waits for the first layout (the menu opens at the card).
    let ready = match q.start {
        Some(QuadroStart::Menu) => {
            q.menu.is_none() && q.rects.contains_key("qd-card-ALF-15") && {
                quadro_open_menu(q, "ALF-15", 0.45, 0.55);
                true
            }
        }
        Some(QuadroStart::Drag) => q.drag.is_none() && quadro_freeze(q),
        None => false,
    };
    if ready {
        q.start = None;
        changed = true;
    } else if q.start.is_some() {
        // The first layout has not reported yet.
        tx.wake_after(std::time::Duration::from_millis(16));
    }
    changed |= q.notices.tick(now);
    if q.notices.next_due(now).is_some() {
        tx.wake_after(std::time::Duration::ZERO);
    }
    changed
}

fn quadro(
    s: &State,
    theme: &Theme,
    reduced: bool,
    glass_off: bool,
    layer: &mut Vec<Node>,
) -> r::El {
    let q = &s.quadro;
    let t = theme.tone();
    let sp = tok::SPACE;
    let say = |words: &str, token: tok::Text, paint: tok::Rgba| label(words, token, paint);
    let eyebrow = tok::Text {
        weight: 600,
        line: tok::TYPE.body.line,
        ..tok::TYPE.callout
    };
    let dot = |c: tok::Rgba| r::el().size(sp.s, sp.s).radius(sp.s / 2.).fill(color(c));
    let tints = [t.gray, t.accent, t.orange, t.purple, t.live];
    let lifted = q.drag.filter(|g| g.moved);
    let back = q.back.map(|(id, n)| (format!("qd-card-{id}"), n));
    let checks_done = q.checks.iter().filter(|c| **c).count();
    let card = |id: &'static str| -> Node {
        let (_, title, prio, who) = CARDS.iter().copied().find(|c| c.0 == id).unwrap();
        let urgent = q.urgent.contains(&id);
        let who = if q.mine.contains(&id) { "eu" } else { who };
        let in_col = status_of(q, id).unwrap_or(0);
        let shadows = if theme.dark() {
            tok::SHADOW.card.dark
        } else {
            tok::SHADOW.card.light
        };
        let ndot = |c: tok::Rgba| {
            sync_labs_ui_rune::layers()
                .w(sp.s)
                .h(sp.s)
                .radius(sp.s / 2.)
                .fill(c)
        };
        // Accepted `.r6-meta`: caption sizes, proportional digits.
        let small = |w: &str| {
            text(w)
                .style(tok::Text {
                    tnum: false,
                    ..tok::TYPE.caption
                })
                .color(t.text2)
        };
        let mut meta = row()
            .w_full()
            .gap(sp.s)
            .align(sync_labs_ui_rune::Align::Center)
            .child(small(id));
        if urgent || prio == "alta" {
            meta = meta.child(
                row()
                    .gap(sp.xs)
                    .align(sync_labs_ui_rune::Align::Center)
                    .child(ndot(if urgent { t.red } else { t.orange }))
                    .child(small(if urgent { "Urgente" } else { "Alta" })),
            );
        }
        meta = meta.child(spacer());
        let person = match who {
            "ana" => Some(("ana", "Ana", AvatarKind::Person)),
            "bruno" => Some(("bruno", "Bruno", AvatarKind::Person)),
            "agente" => Some(("agente", "Agente Alfa", AvatarKind::Agent)),
            "eu" => Some(("eu", "Você", AvatarKind::Person)),
            _ => None,
        };
        if let Some((pid, name, kind)) = person {
            let av = Avatar::new(pid, name, kind, 24.);
            meta = meta.child(if pid == "eu" { av.me() } else { av }.build(theme));
        }
        let mut body = col()
            .shadow(theme, &shadows)
            .w_full()
            .gap(10.)
            .pad_sides(sp.m, sp.m, 11., sp.m)
            .radius(tok::RADIUS.card)
            .fill(t.card)
            .child(text(title).style(tok::TYPE.body_emph).color(t.text).wrap());
        if id == "ALF-15" {
            body = body.child(
                ProgressBar::new(
                    "qd-bar-card",
                    checks_done,
                    3,
                    BarSize::Card,
                    "Checklist de ALF-15 no cartão",
                )
                .spoken(format!("{checks_done} de 3 itens"))
                .reduced_motion(reduced)
                .build(theme),
            );
        }
        let prio_said = if urgent {
            " · Urgente"
        } else if prio == "alta" {
            " · Alta"
        } else {
            ""
        };
        body.child(meta)
            .key(format!("qd-card-{id}"))
            .role(sync_labs_ui_rune::Role::Button)
            .label(format!("{id} · {title} · em {}{prio_said}", COLS[in_col].1))
            .focusable(true)
            .on_layout(move |s: &mut State, r| {
                s.quadro
                    .rects
                    .insert(format!("qd-card-{id}"), [r.x, r.y, r.w, r.h]);
            })
            .on_secondary_press(move |s: &mut State, p, tx| {
                s.quadro.menu = Some((id, p));
                s.quadro.by_keys = tx.by_keys();
                s.quadro.said = format!("Menu aberto em {id}.");
            })
            .on_drag(move |s: &mut State, d, tx| quadro_drag(&mut s.quadro, id, d, tx))
    };
    let columns = COLS.iter().enumerate().map(|(i, &(_, name))| {
        let mut zone = DropZone::new(format!("qd-list-{i}"))
            .lifted(lifted.map(|g| format!("qd-card-{}", g.id)).as_deref())
            .reduced_motion(reduced)
            .released(back.as_ref().map(|(k, n)| (k.as_str(), *n)));
        let slot = lifted.filter(|g| g.over == Some(i));
        if let Some(g) = slot {
            let h = q
                .rects
                .get(&format!("qd-card-{}", g.id))
                .map_or(80., |r| r[3]);
            zone = zone.slot(Some(g.index), h);
        }
        for &id in &q.cols[i] {
            zone = zone.card(format!("qd-card-{id}"), card(id));
        }
        let mut column = r::col()
            .key(format!("qd-col-{i}"))
            .grid_cell(i)
            .min_w(168.)
            .min_h(160.)
            .gap(10.)
            .padding(sp.m)
            .radius(tok::RADIUS.column)
            .fill(color(t.side))
            .on_layout(move |s: &mut State, r| {
                s.quadro.rects.insert(format!("qd-col-{i}"), r);
            })
            .child(
                r::row()
                    .gap(sp.s)
                    .center_y()
                    .my(sp.xxs)
                    .mx(sp.xs)
                    .child(dot(tints[i]))
                    .child(say(name, tok::TYPE.ui_strong, t.text))
                    .child(say(
                        &q.cols[i].len().to_string(),
                        tok::Text {
                            tnum: true,
                            ..tok::TYPE.ui
                        },
                        t.text2,
                    )),
            )
            .child(bridge::el(zone.build::<State>(theme)));
        if q.cols[i].is_empty() && slot.is_none() {
            column = column.child(
                say("Solte uma tarefa aqui.", tok::TYPE.callout, t.text2)
                    .mx(sp.xs)
                    .my(sp.xs),
            );
        }
        column
    });
    let top = r::row()
        .w_full()
        .justify_between()
        .items_end()
        .child(r::col().child(say("Org Alfa", eyebrow, t.text2)).child(say(
            "Tarefas",
            tok::TYPE.section,
            t.text,
        )))
        .child(bridge::el(
            Segmented::new("qd-vista", &["Quadro", "Lista"], 0)
                .label("Vista")
                .width(220.)
                .build(theme),
        ));
    let frame = r::col()
        .key("qd-quadro")
        .w_full()
        .gap(sp.m)
        .padding(sp.l)
        .radius(tok::RADIUS.card)
        .border(1., color(t.sep))
        .fill(color(t.page))
        .child(top)
        .child(
            r::row()
                .key("qd-colunas")
                .w_full()
                .gap(sp.m)
                .items_start()
                .equal_columns(COLS.len())
                .children(columns),
        );

    // Panel excerpt: the checklist with three CheckBox and the bar.
    let bar = ProgressBar::new(
        "qd-bar-panel",
        checks_done,
        3,
        BarSize::Panel,
        "Checklist de ALF-15 no painel",
    )
    .spoken(format!("{checks_done} de 3 itens"))
    .reduced_motion(reduced);
    let items = CHECKLIST.iter().enumerate().map(|(i, &item)| {
        r::row()
            .gap(sp.m)
            .py(sp.xs)
            .center_y()
            .child(bridge::el(
                CheckBox::new(format!("qd-chk-{i}"), q.checks[i], item)
                    .on_toggle(move |s: &mut State, _| {
                        s.quadro.checks[i] = !s.quadro.checks[i];
                        let n = s.quadro.checks.iter().filter(|c| **c).count();
                        s.quadro.said = format!("Checklist de ALF-15 com {n} de 3 itens feitos.");
                    })
                    .build(theme),
            ))
            .child(say(item, tok::TYPE.body, t.text))
    });
    let shadows = if theme.dark() {
        tok::SHADOW.card.dark
    } else {
        tok::SHADOW.card.light
    };
    let panel = shadows
        .iter()
        .fold(r::col().key("qd-painel"), |e, l| {
            e.box_shadow(shadow(t, *l))
        })
        .w(380.)
        .gap(sp.m)
        .padding(sp.l)
        .radius(tok::RADIUS.card)
        .fill(color(t.card))
        .child(say("Painel de ALF-15 · trecho", eyebrow, t.text2))
        .child(say(
            "Revisar material de lançamento",
            tok::TYPE.sheet_title,
            t.text,
        ))
        .child(
            r::col()
                .gap(sp.s)
                .child(
                    r::row()
                        .gap(sp.s)
                        .center_y()
                        .child(say("Checklist", tok::TYPE.headline, t.text).grow(1.))
                        .child(bridge::el(bar.count(theme))),
                )
                .child(bridge::el(bar.build(theme)))
                .child(r::col().gap(sp.xxs).children(items)),
        );
    let quiet = |key: &str, words: &str, f: fn(&mut Quadro, f64)| {
        bridge::el(
            Button::row(key, words)
                .on_press(move |s: &mut State, tx| f(&mut s.quadro, tx.clock()))
                .build(theme),
        )
        .w(260.)
    };
    let demo = r::col()
        .key("qd-demo")
        .gap(sp.s)
        .grow(1.)
        .child(
            r::row()
                .gap(sp.s)
                .flex_wrap()
                .child(quiet("qd-marcar", "Marcar item", |q, _| {
                    if let Some(c) = q.checks.iter_mut().find(|c| !**c) {
                        *c = true;
                    }
                }))
                .child(quiet("qd-desmarcar", "Desmarcar", |q, _| {
                    if let Some(c) = q.checks.iter_mut().rev().find(|c| **c) {
                        *c = false;
                    }
                }))
                .child(quiet("qd-menu", "Abrir menu em ALF-15", |q, _| {
                    quadro_open_menu(q, "ALF-15", 0.45, 0.55)
                }))
                .child(quiet("qd-borda", "Abrir perto da borda", |q, _| {
                    let id = q.cols[4].last().copied().unwrap_or("ALF-15");
                    quadro_open_menu(q, id, 0.92, 0.9)
                }))
                .child(quiet(
                    "qd-sem-pessoa",
                    "Sem pessoa (Atribuir desligado)",
                    |q, _| {
                        q.no_person = !q.no_person;
                        quadro_open_menu(q, "ALF-15", 0.45, 0.55)
                    },
                ))
                .child(quiet(
                    "qd-arrastar",
                    "Arrastar ALF-15 sobre Em revisão",
                    |q, _| {
                        quadro_freeze(q);
                    },
                ))
                .child(quiet("qd-soltar", "Soltar", quadro_drop))
                .child(quiet("qd-repetir", "Repetir", |q, _| quadro_reset(q))),
        )
        .child(say(&q.said, tok::TYPE.callout, t.text2).key("qd-estado"));

    // The open menu (context-menu 3).
    if let Some((id, at)) = q.menu {
        let cur = status_of(q, id).unwrap_or(0);
        let title = CARDS.iter().find(|c| c.0 == id).map_or("", |c| c.1);
        let mut status = MenuStatus::new(format!("Status de {id}"), "Status", cur).on_pick(
            move |s: &mut State, i, _| {
                move_card(&mut s.quadro, id, i, usize::MAX);
                s.quadro.said = format!("{id} foi para {}. O menu continua aberto.", COLS[i].1);
            },
        );
        for (i, &(_, name)) in COLS.iter().enumerate() {
            status = status.option(name, tints[i]);
        }
        let assign = MenuItem::new("assign", "Atribuir a mim").icon(&icons::AGENTES);
        let assign = if q.no_person {
            assign.disabled("Sem pessoa definida no app")
        } else {
            assign.on_pick(move |s: &mut State, _| {
                s.quadro.mine.push(id);
                s.quadro.menu = None;
                s.quadro.said = format!("{id} atribuída a você.");
            })
        };
        ContextMenu::new("qd-ctx", format!("Ações de {id}"), at)
            .from(format!("qd-card-{id}"))
            .opened_by_keys(s.quadro.by_keys)
            .title(format!("{id} · {title}"))
            .status(status)
            .separator()
            .item(
                MenuItem::new("open", "Abrir")
                    .icon(&icons::TAREFAS)
                    .leaves()
                    .on_pick(move |s: &mut State, _| {
                        s.quadro.menu = None;
                        s.quadro.said = format!("Abriria {id}: o painel da tarefa.");
                    }),
            )
            .item(assign)
            .item(
                MenuItem::new("urgent", "Urgente")
                    .dot(t.red)
                    .checked(q.urgent.contains(&id))
                    .on_pick(move |s: &mut State, _| {
                        let q = &mut s.quadro;
                        if q.urgent.contains(&id) {
                            q.urgent.retain(|x| *x != id);
                        } else {
                            q.urgent.push(id);
                        }
                        q.menu = None;
                    }),
            )
            .separator()
            .item(
                MenuItem::new("cancel", "Cancelar tarefa")
                    .icon_turned(&icons::MAIS)
                    .danger()
                    .leaves()
                    .on_pick(move |s: &mut State, _| {
                        take_card(&mut s.quadro, id);
                        s.quadro.cancelled.push(id);
                        s.quadro.menu = None;
                        s.quadro.said = format!("{id} cancelada: sai do quadro.");
                    }),
            )
            .reduced_transparency(glass_off && !s.glass_pure)
            .on_close(|s: &mut State, _| s.quadro.menu = None)
            .build(theme, layer);
    }
    // The copy that follows the pointer (drop-zone 4).
    if let Some(g) = lifted {
        let key = format!("qd-card-{}", g.id);
        let w = q.rects.get(&key).map_or(200., |r| r[2]);
        drag_copy(
            &key,
            card(g.id),
            [g.at[0] - g.grab[0], g.at[1] - g.grab[1], w],
            theme,
            layer,
        );
    }
    // The notice with Desfazer (toast 4, R5).
    let toasts = q.notices.visible().iter().map(|n| {
        let (nid, (id, from, at, to)) = (n.id(), *n.item());
        let toast = if n.undone() {
            Toast::new(
                format!("qd-toast-{nid}"),
                format!("Desfeito: {id} voltou para {}", COLS[from].1),
            )
        } else {
            Toast::new(
                format!("qd-toast-{nid}"),
                format!("{id} foi para {}", COLS[to].1),
            )
            .action("Desfazer", move |s: &mut State, tx| {
                let now = tx.clock();
                if s.quadro.notices.undo(nid, now).is_some() {
                    move_card(&mut s.quadro, id, from, at);
                }
            })
            .remaining(n.fraction(q.now) as f32)
        };
        toast
            .on_hold(move |s: &mut State, held, tx| {
                let now = tx.clock();
                s.quadro.notices.hold(nid, held, now)
            })
            .build(theme)
    });
    toast_stack("qd-avisos", toasts, reduced, layer);

    r::col()
        .key("quadro")
        .w_full()
        .h_full()
        .padding(sp.xl)
        .gap(sp.l)
        .fill(color(t.page))
        .child(frame)
        .child(
            r::row()
                .w_full()
                .gap(sp.l)
                .items_start()
                .child(panel)
                .child(demo),
        )
}

/// The `painel` scene (R7): the Tarefas board in its window with the three accepted pieces
/// (sheet 1, command-palette 3, banner 3). Texts and data from the accepted HTMLs; demo buttons as
/// theirs. `painel` opens ALF-15 from its card, `painel-paleta` opens Ctrl K empty,
/// `painel-paleta-revisao` with "revisao", `painel-notificacao` holds an activity on screen and
/// `painel-erro` shows two errors ("+1 erro"), as the HTMLs start.
#[derive(Default)]
struct Painel {
    started: bool,
    start: Option<PainelStart>,
    now: f64,
    sheet: SheetState<&'static str>,
    opener: String,
    palette: bool,
    palette_opener: String,
    query: TextEdit,
    sel: usize,
    feed: Feed<Aviso>,
    /// Activities due later ("3 seguidas"): clock, which.
    due: Vec<(f64, usize)>,
    pool: usize,
    /// Held on screen until the first "Chegar outra" (the HTML's parked start).
    parked: bool,
    status: [usize; 6],
    checks: [bool; 3],
    comment: TextEdit,
    said: String,
}

#[derive(Clone, Copy, PartialEq)]
enum PainelStart {
    Sheet,
    Palette,
    Revisao,
    Banner,
    Erro,
}

/// error, title, text, task.
type Aviso = (bool, &'static str, &'static str, &'static str);

const PN_STATUS: [&str; 5] = ["Backlog", "A fazer", "Fazendo", "Revisão", "Feita"];
/// id, title, column (status), who: (id, name, agent), avatar index.
const PN_CARDS: [(&str, &str, usize, &str, &str, bool); 6] = [
    (
        "ALF-16",
        "Conferir as cópias diárias",
        1,
        "ana",
        "Ana",
        false,
    ),
    (
        "ALF-19",
        "Atualizar o guia de marca",
        1,
        "bruno",
        "Bruno",
        false,
    ),
    (
        "ALF-15",
        "Revisar material de lançamento",
        2,
        "alfa",
        "Agente Alfa",
        true,
    ),
    (
        "ALF-17",
        "Preparar a apresentação para a Org Beta",
        2,
        "beta",
        "Agente Beta",
        true,
    ),
    (
        "ALF-18",
        "Revisão do contrato de suporte",
        3,
        "ana",
        "Ana",
        false,
    ),
    (
        "ALF-12",
        "Revisão de acessos do time",
        4,
        "bruno",
        "Bruno",
        false,
    ),
];
/// The palette's actions: label, icon, shortcut.
const PN_ACTIONS: [(&str, &str, &Icon, &str); 7] = [
    ("nova", "Nova tarefa", &icons::MAIS, "Ctrl N"),
    ("hoje", "Ir para Hoje", &icons::HOJE, ""),
    ("tarefas", "Ir para Tarefas", &icons::TAREFAS, ""),
    ("projetos", "Ir para Projetos", &icons::PROJETOS, ""),
    ("agentes", "Ir para Agentes", &icons::AGENTES, ""),
    ("rotinas", "Ir para Rotinas", &icons::ROTINAS, ""),
    ("prefs", "Preferências", &icons::AJUSTES, ""),
];
/// The palette's tasks: id, title, status (0 backlog … 4 feita, 5 cancelada), org (0 Alfa, 1 Beta).
const PN_TASKS: [(&str, &str, usize, usize); 13] = [
    ("ALF-15", "Revisar material de lançamento", 2, 0),
    ("ALF-16", "Conferir as cópias diárias", 1, 0),
    ("ALF-17", "Preparar a apresentação para a Org Beta", 2, 0),
    ("ALF-18", "Revisão do contrato de suporte", 3, 0),
    ("ALF-19", "Atualizar o guia de marca", 1, 0),
    ("ALF-20", "Planejar a revisão trimestral", 0, 0),
    ("ALF-21", "Revisar textos do aplicativo", 1, 0),
    ("ALF-22", "Separar fotos para o catálogo", 0, 0),
    ("BET-04", "Organizar a agenda de entrevistas", 1, 1),
    ("BET-07", "Revisar orçamento da campanha", 3, 1),
    ("ALF-12", "Revisão de acessos do time", 4, 0),
    ("ALF-09", "Revisão antiga do site", 5, 0),
    ("BET-02", "Migrar planilhas antigas", 4, 1),
];
const PN_POOL: [Aviso; 4] = [
    (false, "Agente Alfa", "moveu ALF-15 para Revisão", "ALF-15"),
    (
        false,
        "Agente Beta",
        "comentou em ALF-17: “Subi a nova versão dos slides.”",
        "ALF-17",
    ),
    (
        false,
        "Org Beta (cliente)",
        "aprovou o orçamento em BET-07",
        "BET-07",
    ),
    (
        false,
        "Agente Alfa",
        "marcou 2 itens do checklist em ALF-15",
        "ALF-15",
    ),
];
const PN_ERRORS: [Aviso; 2] = [
    (
        true,
        "Não deu para mover ALF-15",
        "A coluna Revisão não aceitou o cartão; ele voltou para Fazendo.",
        "ALF-15",
    ),
    (
        true,
        "Agendamento inválido",
        "Rotina Relatório semanal: “61 * * * *” não é um horário válido.",
        "rotina",
    ),
];
const PN_CHECKS: [&str; 3] = ["Conferir a capa", "Revisar os textos", "Separar as fotos"];

fn painel_reset(p: &mut Painel) {
    let (start, started, now) = (p.start, p.started, p.now);
    *p = Painel {
        start,
        started,
        now,
        status: [1, 1, 2, 2, 3, 4],
        checks: [true, false, false],
        pool: 1,
        ..Painel::default()
    };
}

fn painel_open_card(p: &mut Painel, id: &'static str) {
    p.sheet.open(id, Origin::Card);
    p.opener = format!("pn-card-{id}");
    p.said = format!("Painel aberto: {id} (o cartão virou o painel).");
}

fn painel_show(p: &mut Painel, a: Aviso, now: f64) {
    if a.0 {
        p.feed.error(a, now);
    } else if !p.feed.activity(a, now) {
        p.said = format!(
            "A atividade de {} foi para a lista: o erro continua na tela.",
            a.1
        );
    }
}

fn painel_next(p: &mut Painel, now: f64) {
    p.parked = false;
    let a = PN_POOL[p.pool % PN_POOL.len()];
    p.pool += 1;
    painel_show(p, a, now);
}

fn painel_poll(p: &mut Painel, now: f64, tx: &mut r::Tx) -> bool {
    p.now = now;
    let mut changed = false;
    if !p.started {
        p.started = true;
        painel_reset(p);
        match p.start.take() {
            Some(PainelStart::Sheet) => painel_open_card(p, "ALF-15"),
            Some(PainelStart::Palette) => p.palette = true,
            Some(PainelStart::Revisao) => {
                p.palette = true;
                p.query.set_text("revisao");
            }
            Some(PainelStart::Banner) => {
                p.parked = true;
                painel_show(p, PN_POOL[0], now);
            }
            Some(PainelStart::Erro) => {
                painel_show(p, PN_ERRORS[0], now);
                painel_show(p, PN_ERRORS[1], now);
            }
            None => {}
        }
        changed = true;
    }
    let ready: Vec<usize> = p.due.iter().filter(|d| d.0 <= now).map(|d| d.1).collect();
    if !ready.is_empty() {
        p.due.retain(|d| d.0 > now);
        for i in ready {
            painel_show(p, PN_POOL[i % PN_POOL.len()], now);
        }
        changed = true;
    }
    if !p.parked {
        changed |= p.feed.tick(now);
    }
    let next = p
        .due
        .iter()
        .map(|d| d.0)
        .chain(if p.parked { None } else { p.feed.next_due(now) });
    if let Some(t) = next.reduce(f64::min) {
        tx.wake_after(std::time::Duration::from_secs_f64((t - now).max(0.)));
    }
    changed
}

fn painel(
    s: &State,
    theme: &Theme,
    reduced: bool,
    glass_off: bool,
    layer: &mut Vec<Node>,
) -> r::El {
    let p = &s.painel;
    let t = theme.tone();
    let sp = tok::SPACE;
    let say = |words: &str, token: tok::Text, paint: tok::Rgba| label(words, token, paint);
    let tints = [t.gray, t.accent, t.orange, t.purple, t.live, t.red];
    let inks = |st: usize| if st == 1 { t.on_accent } else { t.on_status };
    let eyebrow = tok::Text {
        weight: 600,
        line: tok::TYPE.body.line,
        ..tok::TYPE.callout
    };
    let card_shadows = if theme.dark() {
        tok::SHADOW.card.dark
    } else {
        tok::SHADOW.card.light
    };

    // The board: four columns of cards (the HTMLs' frame, not in the vote).
    let card = |&(id, title, _, who, name, agent): &(
        &'static str,
        &'static str,
        usize,
        &str,
        &str,
        bool,
    )|
     -> r::El {
        let key = format!("pn-card-{id}");
        if p.sheet.placeholder(&id) {
            // The slot the card left: it became the panel.
            return r::el()
                .key(format!("pn-slot-{id}"))
                .w_full()
                .h(86.)
                .a11y_hidden();
        }
        let kind = if agent {
            AvatarKind::Agent
        } else {
            AvatarKind::Person
        };
        bridge::el(
            col()
                .shadow(theme, &card_shadows)
                .w_full()
                .gap(sp.s)
                .pad(sp.m)
                .radius(tok::RADIUS.card)
                .fill(t.card)
                .child(text(title).style(tok::TYPE.ui_strong).color(t.text).wrap())
                .child(
                    row()
                        .w_full()
                        .align(sync_labs_ui_rune::Align::Center)
                        .child(
                            text(id)
                                .style(tok::Text {
                                    tnum: false,
                                    ..tok::TYPE.caption
                                })
                                .color(t.text2),
                        )
                        .child(spacer())
                        .child(Avatar::new(who, name, kind, 24.).build(theme)),
                )
                .key(key.clone())
                .role(sync_labs_ui_rune::Role::Button)
                .label(format!("{id} · {title}"))
                .focusable(true)
                .matched(key)
                .on_press(move |s: &mut State, _| {
                    let p = &mut s.painel;
                    if p.sheet.current().is_some() {
                        p.sheet.open(id, Origin::Card);
                        p.opener = format!("pn-card-{id}");
                    } else {
                        painel_open_card(p, id);
                    }
                }),
        )
    };
    let cols = [
        (1, "A fazer"),
        (2, "Fazendo"),
        (3, "Revisão"),
        (4, "Feitas"),
    ]
    .map(|(st, name)| {
        r::col()
            .gap(sp.s)
            .child(
                r::row()
                    .gap(sp.xs)
                    .center_y()
                    .child(
                        r::el()
                            .size(sp.s, sp.s)
                            .radius(sp.s / 2.)
                            .fill(color(tints[st])),
                    )
                    .child(say(name, tok::TYPE.callout_strong, t.text2)),
            )
            .children(PN_CARDS.iter().filter(|c| c.2 == st).map(card))
    });
    let bar = TopBar::new("pn-bar", "Tarefas")
        .reduced_transparency(glass_off && !s.glass_pure)
        .leading(Button::icon("pn-side", &icons::BARRA_LATERAL, "Abrir barra lateral").build(theme))
        .trailing(
            Button::icon("pn-buscar", &icons::BUSCAR, "Buscar (Ctrl K)")
                .on_press(|s: &mut State, _| {
                    s.painel.palette = true;
                    s.painel.palette_opener = "pn-buscar".into();
                })
                .build(theme),
        )
        .trailing(Button::accent_round("pn-criar", &icons::MAIS, "Criar tarefa").build(theme))
        .build(theme);
    let board = r::col()
        .key("pn-board")
        .w_full()
        .gap(sp.m)
        .px(sp.l)
        .pt(sp.xs)
        .child(r::col().child(say("Org Alfa", eyebrow, t.text2)).child(say(
            "Tarefas",
            tok::TYPE.large_title,
            t.text,
        )))
        .child(
            r::row()
                .w_full()
                .gap(sp.m)
                .items_start()
                .equal_columns(4)
                .children(cols),
        );
    let quiet = |key: &str, words: &str, f: fn(&mut Painel, f64)| {
        bridge::el(
            Button::row(key, words)
                .on_press(move |s: &mut State, tx| f(&mut s.painel, tx.clock()))
                .build(theme),
        )
        .w(240.)
    };
    let demo = r::col()
        .key("pn-demo")
        .gap(sp.s)
        .px(sp.l)
        .child(
            r::row()
                .gap(sp.s)
                .flex_wrap()
                .child(quiet("pn-abrir-cartao", "Abrir pelo cartão", |p, _| {
                    painel_open_card(p, "ALF-15")
                }))
                .child(quiet("pn-abrir-outro", "Abrir de outro lugar", |p, _| {
                    p.sheet.open("ALF-16", Origin::Elsewhere);
                    p.opener = "pn-abrir-outro".into();
                    p.said = "Painel aberto: ALF-16 (entrou pela borda).".into();
                }))
                .child(quiet("pn-trocar", "Trocar de tarefa", |p, _| {
                    let to = if p.sheet.current() == Some(&"ALF-16") {
                        "ALF-15"
                    } else {
                        "ALF-16"
                    };
                    let origin = p.sheet.origin().unwrap_or(Origin::Elsewhere);
                    p.sheet.open(to, origin);
                }))
                .child(quiet("pn-paleta", "Abrir a paleta (Ctrl K)", |p, _| {
                    p.palette = true;
                    p.palette_opener = "pn-paleta".into();
                }))
                .child(quiet("pn-revisao", "Digitar “revisao”", |p, _| {
                    p.palette = true;
                    p.palette_opener = "pn-revisao".into();
                    p.query.set_text("revisao");
                    p.sel = 0;
                }))
                .child(quiet("pn-nada", "Sem resultado", |p, _| {
                    p.palette = true;
                    p.palette_opener = "pn-nada".into();
                    p.query.set_text("qwz");
                    p.sel = 0;
                }))
                .child(quiet("pn-chegar", "Chegar outra", painel_next))
                .child(quiet("pn-tres", "3 seguidas", |p, now| {
                    p.parked = false;
                    for (k, dt) in [0., 0.4, 0.8].into_iter().enumerate() {
                        p.due.push((now + dt, p.pool + k));
                    }
                    p.pool += 3;
                }))
                .child(quiet("pn-pessoa", "Atividade de pessoa", |p, _| {
                    p.said =
                        "Ana (pessoa) moveu ALF-16: atividade de pessoa não mostra notificação."
                            .into();
                }))
                .child(quiet("pn-erro1", "Erro ao mover cartão", |p, now| {
                    p.parked = false;
                    painel_show(p, PN_ERRORS[0], now);
                }))
                .child(quiet("pn-erro2", "Agendamento inválido", |p, now| {
                    p.parked = false;
                    painel_show(p, PN_ERRORS[1], now);
                }))
                .child(quiet("pn-repetir", "Repetir", |p, _| painel_reset(p))),
        )
        .child(say(&p.said, tok::TYPE.callout, t.text2).key("pn-estado"));

    // The panel (sheet 1).
    if let Some(&id) = p.sheet.current() {
        let (_, title, _, _, _, _) = PN_CARDS
            .iter()
            .copied()
            .find(|c| c.0 == id)
            .unwrap_or(PN_CARDS[2]);
        let ci = PN_CARDS.iter().position(|c| c.0 == id).unwrap_or(2);
        let st = p.status[ci];
        let head = col_title(title, t);
        let done = p.checks.iter().filter(|c| **c).count();
        let bar = ProgressBar::new(
            "pn-bar-chk",
            done,
            3,
            BarSize::Panel,
            format!("Checklist de {id}"),
        )
        .spoken(format!("{done} de 3 itens"))
        .reduced_motion(reduced);
        let items = PN_CHECKS.iter().enumerate().map(|(i, &item)| {
            row()
                .gap(sp.m)
                .pad_xy(0., sp.xs)
                .align(sync_labs_ui_rune::Align::Center)
                .child(
                    CheckBox::new(format!("pn-chk-{i}"), p.checks[i], item)
                        .on_toggle(move |s: &mut State, _| s.painel.checks[i] = !s.painel.checks[i])
                        .build(theme),
                )
                .child(
                    text(item)
                        .color(if p.checks[i] { t.text2 } else { t.text })
                        .strike(p.checks[i]),
                )
        });
        let event = |who: &str, name: &str, agent: bool, what: &str| {
            let kind = if agent {
                AvatarKind::Agent
            } else {
                AvatarKind::Person
            };
            row()
                .gap(sp.m)
                .align(sync_labs_ui_rune::Align::Center)
                .child(Avatar::new(who, name, kind, 24.).build(theme))
                .child(
                    text(format!("{name} {what}"))
                        .style(tok::TYPE.callout)
                        .color(t.text2)
                        .wrap()
                        .shrink(),
                )
        };
        let mut sheet = Sheet::new("pn-sheet", "Detalhe da tarefa")
            .opener(p.opener.clone())
            .showing(id)
            .header(
                row()
                    .gap(sp.xs)
                    .align(sync_labs_ui_rune::Align::Center)
                    .child(
                        sync_labs_ui_rune::layers()
                            .w(sp.s)
                            .h(sp.s)
                            .radius(sp.s / 2.)
                            .fill(t.avatar[0]),
                    )
                    .child(
                        text(format!("Org Alfa · {id}"))
                            .style(tok::TYPE.caption)
                            .color(t.text2),
                    ),
            )
            .close_label("Fechar")
            .reduced_motion(reduced)
            .on_close(|s: &mut State, _| {
                s.painel.sheet.close();
                s.painel.said = "Painel fechado.".into();
            })
            .section(head)
            .section(
                Segmented::new("pn-status", &PN_STATUS, st)
                    .label("Status")
                    .tint(tints[st], inks(st))
                    .on_pick(move |s: &mut State, i, _| s.painel.status[ci] = i)
                    .build(theme),
            );
        if id == "ALF-15" {
            sheet = sheet.section(
                row()
                    .gap(sp.m)
                    .pad_xy(sp.l, sp.m)
                    .radius(tok::RADIUS.tile)
                    .fill(t.tile)
                    .align(sync_labs_ui_rune::Align::Center)
                    .child(Avatar::new("alfa", "Agente Alfa", AvatarKind::Agent, 36.).build(theme))
                    .child(
                        col()
                            .grow(1.)
                            .shrink()
                            .child(
                                row()
                                    .gap(sp.s)
                                    .align(sync_labs_ui_rune::Align::Center)
                                    .child(live_dot("pn-live", t.live, true))
                                    .child(
                                        text("Agente Alfa está trabalhando")
                                            .style(tok::TYPE.ui_strong)
                                            .color(t.text),
                                    ),
                            )
                            .child(
                                text("PC · reserva até 14:30")
                                    .style(tok::TYPE.caption)
                                    .color(t.text2),
                            ),
                    )
                    .child(
                        RollClock::new(
                            "pn-relogio",
                            "04:12",
                            ClockSize::Large,
                            "trabalhando há 4 minutos",
                        )
                        .build(theme),
                    ),
            );
        }
        let comment =
            "Revisei **a capa** e deixei duas perguntas no `briefing.pdf` para a Ana responder.";
        sheet = sheet
            .section(
                col()
                    .gap(sp.s)
                    .child(
                        row()
                            .gap(sp.s)
                            .align(sync_labs_ui_rune::Align::Center)
                            .child(
                                text("Checklist")
                                    .style(tok::TYPE.headline)
                                    .color(t.text)
                                    .grow(1.),
                            )
                            .child(bar.count(theme)),
                    )
                    .child(bar.build(theme))
                    .child(col().gap(sp.xxs).children(items)),
            )
            .section(
                col()
                    .gap(sp.m)
                    .child(
                        text("Linha do tempo")
                            .style(tok::TYPE.headline)
                            .color(t.text),
                    )
                    .child(event("ana", "Ana", false, "criou a tarefa · 09:12"))
                    .child(event("alfa", "Agente Alfa", true, "pegou a tarefa · 13:40"))
                    .child(event(
                        "alfa",
                        "Agente Alfa",
                        true,
                        "moveu para Fazendo · 13:58",
                    ))
                    .child(
                        row()
                            .gap(sp.m)
                            .align(sync_labs_ui_rune::Align::Start)
                            .child(
                                Avatar::new("alfa", "Agente Alfa", AvatarKind::Agent, 24.)
                                    .build(theme),
                            )
                            .child(
                                col()
                                    .gap(sp.xs)
                                    .grow(1.)
                                    .shrink()
                                    .child(
                                        text("Agente Alfa · 14:05")
                                            .style(tok::TYPE.callout)
                                            .color(t.text2),
                                    )
                                    .child(
                                        col()
                                            .pad_xy(sp.m, sp.s)
                                            // 1b:451: 4 at the top left, the others radius.tile.
                                            .radii(
                                                4.,
                                                tok::RADIUS.tile,
                                                tok::RADIUS.tile,
                                                tok::RADIUS.tile,
                                            )
                                            .fill(t.fill)
                                            .child(
                                                Markdown::new("pn-comentario-md", comment)
                                                    .build(theme),
                                            ),
                                    ),
                            ),
                    ),
            )
            .footer(
                TextField::new("pn-comentario", &p.comment, false)
                    .icon(&icons::MAIS)
                    .placeholder("Escreva um comentário, Enter para enviar")
                    .label("Comentário")
                    .on_edit(|s: &mut State| &mut s.painel.comment)
                    .build(theme),
            );
        if p.sheet.origin() == Some(Origin::Card) {
            sheet = sheet.from_card(format!("pn-card-{id}"));
        }
        sheet.build(theme, layer);
    }

    // Ctrl K (command-palette 3).
    if p.palette {
        let query = p.query.text().trim().to_owned();
        let acts: Vec<_> = PN_ACTIONS
            .iter()
            .filter(|a| fold_matches(a.1, &query))
            .collect();
        let pool: Vec<_> = PN_TASKS
            .iter()
            .filter(|x| !query.is_empty() || x.2 < 4)
            .collect();
        let hits = search::filter(&pool, &query, 8, |x, q| fold_matches(x.1, q));
        let rows_a: Vec<_> = acts
            .iter()
            .map(|&&(k, lab, ic, keys)| {
                let row = PaletteRow::new(k, lab)
                    .icon(ic)
                    .on_pick(move |s: &mut State, _| {
                        s.painel.palette = false;
                        s.painel.said = format!("Escolheu “{lab}”.");
                    });
                if keys.is_empty() { row } else { row.keys(keys) }
            })
            .collect();
        let rows_t: Vec<_> = hits
            .shown
            .iter()
            .map(|&i| {
                let (id, title, st, org) = *pool[i];
                let name = [
                    "Backlog",
                    "A fazer",
                    "Fazendo",
                    "Revisão",
                    "Feita",
                    "Cancelada",
                ][st];
                PaletteRow::new(id, title)
                    .badge(if org == 0 { "A" } else { "B" }, t.avatar[org])
                    .id(id)
                    .status(name, tints[st], inks(st))
                    .on_pick(move |s: &mut State, _| {
                        let p = &mut s.painel;
                        p.palette = false;
                        if PN_CARDS.iter().any(|c| c.0 == id) {
                            p.sheet.open(id, Origin::Elsewhere);
                            p.opener = p.palette_opener.clone();
                        }
                        p.said = format!("Abriria {id} no painel: {title}.");
                    })
            })
            .collect();
        let mut pal = CommandPalette::new(
            "pn-paleta-cp",
            "Buscar ou agir",
            &p.query,
            "Buscar tarefas ou digitar um comando",
        );
        if !rows_a.is_empty() {
            pal = pal.group("Ações", rows_a);
        }
        if !rows_t.is_empty() {
            pal = pal.group(
                if query.is_empty() {
                    "Tarefas abertas"
                } else {
                    "Tarefas"
                },
                rows_t,
            );
        }
        if hits.more > 0 {
            let n = hits.more;
            pal = pal.more(format!(
                "e mais {n} {} · continue digitando para refinar",
                if n == 1 { "tarefa" } else { "tarefas" }
            ));
        }
        pal.empty(format!("Nada encontrado para “{query}”."))
            .selected(p.sel)
            .esc_key("Esc")
            .hint(&["↑", "↓"], "escolher")
            .hint(&["Enter"], "abrir")
            .hint(&["Esc"], "fechar")
            .opener(if p.palette_opener.is_empty() {
                "pn-buscar".to_owned()
            } else {
                p.palette_opener.clone()
            })
            .reduced_motion(reduced)
            .on_edit(|s: &mut State| &mut s.painel.query)
            .on_select(|s: &mut State, i, _| s.painel.sel = i)
            .on_close(|s: &mut State, _| s.painel.palette = false)
            .build(theme, layer);
    }

    // The notification (banner 3), hidden while the palette is open; one key, swapped in place.
    if !p.palette
        && let Some(n) = p.feed.front()
    {
        let (error, title, words, task) = *n.item();
        let mut b = Banner::new(
            "pn-aviso",
            if error {
                BannerKind::Error
            } else {
                BannerKind::Activity
            },
            title,
            words,
        )
        .close(
            if error {
                "Fechar aviso de erro"
            } else {
                "Fechar notificação"
            },
            |s: &mut State, _| {
                s.painel.feed.dismiss();
            },
        )
        .on_hold(|s: &mut State, held, tx| {
            let now = tx.clock();
            s.painel.feed.hold(held, now)
        })
        .reduced_motion(reduced)
        .reduced_transparency(glass_off && !s.glass_pure);
        if error {
            let act = if task == "rotina" {
                "Corrigir a rotina"
            } else {
                "Tentar de novo"
            };
            b = b.action(act, |s: &mut State, _| {
                s.painel.feed.dismiss();
            });
            if p.feed.errors_behind() > 0 {
                let k = p.feed.errors_behind();
                b = b.more(format!("+{k} {}", if k == 1 { "erro" } else { "erros" }));
            }
        } else {
            let who = if title.starts_with("Org") {
                ("beta-org", AvatarKind::Person)
            } else {
                ("alfa", AvatarKind::Agent)
            };
            b = b
                .avatar(Avatar::new(who.0, title, who.1, 36.).build(theme))
                .on_press(
                    format!("Abrir {task}: {title} {words}"),
                    move |s: &mut State, _| {
                        s.painel.feed.dismiss();
                        s.painel.said =
                            format!("Abriria o painel de {task} (pressionar a notificação, 7.7).");
                    },
                );
            if p.feed.more() > 0 {
                b = b.more(format!("+{}", p.feed.more()));
            }
        }
        b.build(theme, layer);
    }

    r::col()
        .key("painel")
        .w_full()
        .h_full()
        .gap(sp.l)
        .fill(color(t.page))
        .on_key(|s: &mut State, ev: &r::KeyEvent, _| {
            // The app shell's Ctrl K (1b:446).
            if ev.key == r::Key::Command('k') && !s.painel.palette {
                s.painel.palette = true;
                s.painel.palette_opener = "pn-buscar".into();
                return true;
            }
            false
        })
        .child(bridge::el(bar))
        .child(board)
        .child(demo)
}

fn col_title(title: &str, t: &Tone) -> Node {
    col()
        .gap(tok::SPACE.xxs)
        .child(
            text(title)
                .style(tok::TYPE.sheet_title)
                .color(t.text)
                .wrap(),
        )
        .child(
            text("Conferir a capa, os textos e as fotos antes de mandar para a gráfica.")
                .color(t.text)
                .wrap(),
        )
}

fn view(s: &State, cx: &mut r::Cx<State>) -> r::El {
    if s.reduced_motion {
        cx.reduced_motion(true);
    }
    let dark = cx.system_dark();
    if let Scene::NavigationV2 = s.scene {
        return vitrine_v2::navigation::view(s, cx);
    }
    if let Scene::DataV2 = s.scene {
        return vitrine_v2::data::view(s, cx);
    }
    if let Scene::FeedbackV2 = s.scene {
        return vitrine_v2::feedback::view(s, cx);
    }
    if let Scene::ChartsMediaV2 = s.scene {
        return vitrine_v2::charts_media::view(s, cx);
    }
    if let Scene::MarketV2 = s.scene {
        return vitrine_v2::market::view(s, cx);
    }
    if let Scene::ExistingV2 = s.scene {
        return bridge::el(vitrine_v2::d::view::<State>(
            &s.v2_existing,
            &bridge::ctx(cx),
        ));
    }
    if let Scene::NewP2V2 = s.scene {
        return bridge::el(vitrine_v2::p2_new::view(s, &bridge::ctx(cx)));
    }
    if let Scene::FormsV2 = s.scene {
        return bridge::el(vitrine_v2::forms::view(s, &bridge::ctx(cx)));
    }
    if let Scene::ControlsV2 = s.scene {
        return bridge::el(vitrine_v2::b::view::<State>(
            &s.v2_controls,
            &bridge::ctx(cx),
        ));
    }
    if let Scene::CompositionV2 = s.scene {
        return bridge::el(vitrine_v2::c::view::<State>(
            &s.v2_composition,
            &bridge::ctx(cx),
        ));
    }
    if let Scene::ThemeV2 = s.scene {
        return bridge::el(vitrine_v2::view(s, &bridge::ctx(cx)));
    }
    if let Scene::Today = s.scene {
        let theme = Theme::new(dark, Accent::Blue);
        let mut layer = Vec::new();
        let page = hoje(
            s,
            &theme,
            s.reduced_motion || cx.is_reduced_motion(),
            &mut layer,
        );
        return rune_kit::root(page, layer.into_iter().map(bridge::el));
    }
    if let Scene::Board = s.scene {
        let theme = Theme::new(dark, Accent::Blue);
        let mut layer = Vec::new();
        let page = quadro(
            s,
            &theme,
            s.reduced_motion || cx.is_reduced_motion(),
            cx.system_reduced_transparency(),
            &mut layer,
        );
        return rune_kit::root(page, layer.into_iter().map(bridge::el));
    }
    if let Scene::Panel = s.scene {
        let theme = Theme::new(dark, Accent::Blue);
        let mut layer = Vec::new();
        let page = painel(
            s,
            &theme,
            s.reduced_motion || cx.is_reduced_motion(),
            cx.system_reduced_transparency(),
            &mut layer,
        );
        return rune_kit::root(page, layer.into_iter().map(bridge::el));
    }
    if let Scene::Frame = s.scene {
        // The whole window, without the showcase title.
        return bridge::el(moldura(
            s,
            &Theme::new(dark, Accent::Blue),
            cx.system_reduced_transparency(),
        ));
    }
    let t = Theme::new(dark, Accent::Blue).tone();
    let mut layer = Vec::new();
    let (heading, description, body) = match s.scene {
        Scene::Overview => (
            "Base visual · Sync Labs UI",
            "Dois temas, cinco destaques e os tokens aprovados.",
            r::col()
                .gap(tok::SPACE.m)
                .child(palettes(dark, false, false))
                .child(
                    r::row()
                        .gap(tok::SPACE.l)
                        .child(typography(t, false))
                        .child(springs(s, t, false))
                        .child(shape(t, dark, false)),
                )
                .child(icon_samples(t, false)),
        ),
        Scene::Palette => (
            "Paleta padrão",
            "Grafite frio · os cinco destaques nos dois temas.",
            palettes(dark, false, true),
        ),
        Scene::Brand => (
            "Tema Sync Labs",
            "Essência Brandbook · tema independente, compare com o padrão.",
            palettes(dark, true, true),
        ),
        Scene::Typography => (
            "Tipografia",
            "Inter 4.001 com as quatro faces aprovadas.",
            typography(t, true),
        ),
        Scene::Springs => (
            "Molas",
            "Calma, sem quique · toque para visualizar o movimento.",
            springs(s, t, true),
        ),
        Scene::Shape => (
            "Forma",
            "Raios, espaçamentos e sombra conforme os valores aprovados.",
            shape(t, dark, true),
        ),
        Scene::Kit => (
            "Kit Rune - medicao",
            "Controles originais, antes da adaptacao.",
            r::col()
                .gap(tok::SPACE.l)
                .child(
                    rune_kit::Checkbox::new(true)
                        .build(&rune_kit::Kit::neutral(dark))
                        .key("kit-checkbox"),
                )
                .child(
                    rune_kit::SegmentedControl::new(&["A", "B"], Some(0))
                        .width(Some(220.))
                        .build(&rune_kit::Kit::neutral(dark))
                        .key("kit-segmented"),
                ),
        ),
        Scene::Controls => (
            "Controles",
            "Botão, segmentado, chave e marcas aceitos na R1.",
            controls(s, &Theme::new(dark, Accent::Blue)),
        ),
        Scene::Identity => (
            "Identidade",
            "Avatar, superfície e ao vivo aceitos na R2.",
            identity(s, &Theme::new(dark, Accent::Blue)),
        ),
        Scene::Fields => (
            "Campos",
            "Menu de chip, campo que envia e texto que salva sozinho aceitos na R3.",
            fields(s, &Theme::new(dark, Accent::Blue), &mut layer),
        ),
        Scene::Frame
        | Scene::Today
        | Scene::Board
        | Scene::Panel
        | Scene::ThemeV2
        | Scene::ControlsV2
        | Scene::CompositionV2
        | Scene::ExistingV2
        | Scene::NewP2V2
        | Scene::FormsV2
        | Scene::NavigationV2
        | Scene::DataV2
        | Scene::FeedbackV2
        | Scene::ChartsMediaV2
        | Scene::MarketV2 => {
            unreachable!("moldura, hoje and quadro return early")
        }
        Scene::Icons => (
            "Ícones",
            "Grosso e amigável · os dez desenhos aprovados.",
            icon_samples(t, true),
        ),
    };
    let page = r::col()
        .w_full()
        .h_full()
        .padding(tok::SPACE.xl)
        .gap(tok::SPACE.m)
        .fill(color(t.page))
        .child(label(heading, tok::TYPE.large_title, t.text))
        .child(label(description, tok::TYPE.body, t.text2))
        .child(body);
    if layer.is_empty() {
        page
    } else {
        rune_kit::root(page, layer.into_iter().map(bridge::el))
    }
}

fn app_spec() -> r::AppSpec<State> {
    r::AppSpec::<State> {
        scenes: &[
            ("v2-theme", |s| {
                vitrine_v2::theme_scene(s, ColorTheme::Standard, Accent::Blue, V2Section::Overview)
            }),
            ("v2-theme-palette", |s| {
                vitrine_v2::theme_scene(s, ColorTheme::Standard, Accent::Blue, V2Section::Palette)
            }),
            ("v2-theme-brand", |s| {
                vitrine_v2::theme_scene(
                    s,
                    ColorTheme::SyncLabs,
                    Accent::SyncLabs,
                    V2Section::Palette,
                )
            }),
            ("v2-theme-type", |s| {
                vitrine_v2::theme_scene(
                    s,
                    ColorTheme::Standard,
                    Accent::Blue,
                    V2Section::Typography,
                )
            }),
            ("v2-theme-motion", |s| {
                vitrine_v2::theme_scene(s, ColorTheme::Standard, Accent::Blue, V2Section::Motion)
            }),
            ("v2-theme-shape", |s| {
                vitrine_v2::theme_scene(s, ColorTheme::Standard, Accent::Blue, V2Section::Shape)
            }),
            ("v2-theme-icons", |s| {
                vitrine_v2::theme_scene(s, ColorTheme::Standard, Accent::Blue, V2Section::Icons)
            }),
            ("v2-theme-standard-blue", |s| {
                vitrine_v2::theme_scene(s, ColorTheme::Standard, Accent::Blue, V2Section::Overview)
            }),
            ("v2-theme-standard-indigo", |s| {
                vitrine_v2::theme_scene(
                    s,
                    ColorTheme::Standard,
                    Accent::Indigo,
                    V2Section::Overview,
                )
            }),
            ("v2-theme-standard-ember", |s| {
                vitrine_v2::theme_scene(s, ColorTheme::Standard, Accent::Ember, V2Section::Overview)
            }),
            ("v2-theme-standard-forest", |s| {
                vitrine_v2::theme_scene(
                    s,
                    ColorTheme::Standard,
                    Accent::Forest,
                    V2Section::Overview,
                )
            }),
            ("v2-theme-standard-sync-labs", |s| {
                vitrine_v2::theme_scene(
                    s,
                    ColorTheme::Standard,
                    Accent::SyncLabs,
                    V2Section::Overview,
                )
            }),
            ("v2-theme-sync-labs-blue", |s| {
                vitrine_v2::theme_scene(s, ColorTheme::SyncLabs, Accent::Blue, V2Section::Overview)
            }),
            ("v2-theme-sync-labs-indigo", |s| {
                vitrine_v2::theme_scene(
                    s,
                    ColorTheme::SyncLabs,
                    Accent::Indigo,
                    V2Section::Overview,
                )
            }),
            ("v2-theme-sync-labs-ember", |s| {
                vitrine_v2::theme_scene(s, ColorTheme::SyncLabs, Accent::Ember, V2Section::Overview)
            }),
            ("v2-theme-sync-labs-forest", |s| {
                vitrine_v2::theme_scene(
                    s,
                    ColorTheme::SyncLabs,
                    Accent::Forest,
                    V2Section::Overview,
                )
            }),
            ("v2-theme-sync-labs-sync-labs", |s| {
                vitrine_v2::theme_scene(
                    s,
                    ColorTheme::SyncLabs,
                    Accent::SyncLabs,
                    V2Section::Overview,
                )
            }),
            ("v2-theme-standard-high-contrast", |s| {
                vitrine_v2::theme_scene(
                    s,
                    ColorTheme::StandardHighContrast,
                    Accent::Blue,
                    V2Section::Overview,
                )
            }),
            ("v2-theme-sync-labs-high-contrast", |s| {
                vitrine_v2::theme_scene(
                    s,
                    ColorTheme::SyncLabsHighContrast,
                    Accent::SyncLabs,
                    V2Section::Overview,
                )
            }),
            ("v2-theme-preset-default", |s| {
                vitrine_v2::theme_scene(
                    s,
                    ColorTheme::Preset(Preset::Default),
                    Accent::Blue,
                    V2Section::Overview,
                )
            }),
            ("v2-theme-preset-high-contrast", |s| {
                vitrine_v2::theme_scene(
                    s,
                    ColorTheme::Preset(Preset::HighContrast),
                    Accent::Blue,
                    V2Section::Overview,
                )
            }),
            ("v2-theme-preset-protan-deutan", |s| {
                vitrine_v2::theme_scene(
                    s,
                    ColorTheme::Preset(Preset::ProtanDeutan),
                    Accent::Blue,
                    V2Section::Overview,
                )
            }),
            ("v2-theme-preset-protan-deutan-high-contrast", |s| {
                vitrine_v2::theme_scene(
                    s,
                    ColorTheme::Preset(Preset::ProtanDeutanHighContrast),
                    Accent::Blue,
                    V2Section::Overview,
                )
            }),
            ("v2-theme-preset-tritan", |s| {
                vitrine_v2::theme_scene(
                    s,
                    ColorTheme::Preset(Preset::Tritan),
                    Accent::Blue,
                    V2Section::Overview,
                )
            }),
            ("v2-theme-preset-tritan-high-contrast", |s| {
                vitrine_v2::theme_scene(
                    s,
                    ColorTheme::Preset(Preset::TritanHighContrast),
                    Accent::Blue,
                    V2Section::Overview,
                )
            }),
            ("v2-theme-preset-dimmed", |s| {
                vitrine_v2::theme_scene(
                    s,
                    ColorTheme::Preset(Preset::Dimmed),
                    Accent::Blue,
                    V2Section::Overview,
                )
            }),
            ("v2-theme-preset-dimmed-high-contrast", |s| {
                vitrine_v2::theme_scene(
                    s,
                    ColorTheme::Preset(Preset::DimmedHighContrast),
                    Accent::Blue,
                    V2Section::Overview,
                )
            }),
            ("v2-01-button", |s| {
                vitrine_v2::controls_scene(s, "v2-01-button")
            }),
            ("v2-01-button-speed-dial", |s| {
                vitrine_v2::controls_scene(s, "v2-01-button-speed-dial")
            }),
            ("v2-01-button-speed-dial-open", |s| {
                vitrine_v2::controls_scene(s, "v2-01-button-speed-dial-open")
            }),
            ("v2-02-segmented", |s| {
                vitrine_v2::controls_scene(s, "v2-02-segmented")
            }),
            ("v2-03-switch", |s| {
                vitrine_v2::controls_scene(s, "v2-03-switch")
            }),
            ("v2-04-check-circle", |s| {
                vitrine_v2::controls_scene(s, "v2-04-check-circle")
            }),
            ("v2-05-check-box", |s| {
                vitrine_v2::controls_scene(s, "v2-05-check-box")
            }),
            ("v2-81-toggle-group", |s| {
                vitrine_v2::controls_scene(s, "v2-81-toggle-group")
            }),
            ("v2-81-toggle-group-disabled", |s| {
                vitrine_v2::controls_scene(s, "v2-81-toggle-group-disabled")
            }),
            ("v2-82-input-otp", |s| {
                vitrine_v2::controls_scene(s, "v2-82-input-otp")
            }),
            ("v2-82-input-otp-error", |s| {
                vitrine_v2::controls_scene(s, "v2-82-input-otp-error")
            }),
            ("v2-83-message-bubble", |s| {
                vitrine_v2::controls_scene(s, "v2-83-message-bubble")
            }),
            ("v2-83-message-bubble-failed", |s| {
                vitrine_v2::controls_scene(s, "v2-83-message-bubble-failed")
            }),
            ("v2-83-message-bubble-disabled", |s| {
                vitrine_v2::controls_scene(s, "v2-83-message-bubble-disabled")
            }),
            ("v2-86-button-group", |s| {
                vitrine_v2::controls_scene(s, "v2-86-button-group")
            }),
            ("v2-86-button-group-split", |s| {
                vitrine_v2::controls_scene(s, "v2-86-button-group-split")
            }),
            ("v2-86-button-group-vertical", |s| {
                vitrine_v2::controls_scene(s, "v2-86-button-group-vertical")
            }),
            ("v2-86-button-group-disabled", |s| {
                vitrine_v2::controls_scene(s, "v2-86-button-group-disabled")
            }),
            ("v2-89-transfer-list", |s| {
                vitrine_v2::controls_scene(s, "v2-89-transfer-list")
            }),
            ("v2-89-transfer-list-disabled", |s| {
                vitrine_v2::controls_scene(s, "v2-89-transfer-list-disabled")
            }),
            ("v2-87-input-group", |s| {
                vitrine_v2::controls_scene(s, "v2-87-input-group")
            }),
            ("v2-87-input-group-pending", |s| {
                vitrine_v2::controls_scene(s, "v2-87-input-group-pending")
            }),
            ("v2-87-input-group-error", |s| {
                vitrine_v2::controls_scene(s, "v2-87-input-group-error")
            }),
            ("v2-87-input-group-multiline", |s| {
                vitrine_v2::controls_scene(s, "v2-87-input-group-multiline")
            }),
            ("v2-87-input-group-disabled", |s| {
                vitrine_v2::controls_scene(s, "v2-87-input-group-disabled")
            }),
            ("v2-87-input-group-error-disabled", |s| {
                vitrine_v2::controls_scene(s, "v2-87-input-group-error-disabled")
            }),
            ("v2-87-input-group-error-pending", |s| {
                vitrine_v2::controls_scene(s, "v2-87-input-group-error-pending")
            }),
            ("v2-87-input-group-composer", |s| {
                vitrine_v2::controls_scene(s, "v2-87-input-group-composer")
            }),
            ("v2-87-input-group-composer-pending", |s| {
                vitrine_v2::controls_scene(s, "v2-87-input-group-composer-pending")
            }),
            ("v2-87-input-group-composer-rejected", |s| {
                vitrine_v2::controls_scene(s, "v2-87-input-group-composer-rejected")
            }),
            ("v2-84-virtual-list-composer", |s| {
                vitrine_v2::controls_scene(s, "v2-84-virtual-list-composer")
            }),
            ("v2-35-avatar", |s| {
                vitrine_v2::composition_scene(s, "v2-35-avatar")
            }),
            ("v2-36-surface", |s| {
                vitrine_v2::composition_scene(s, "v2-36-surface")
            }),
            ("v2-53-live", |s| {
                vitrine_v2::composition_scene(s, "v2-53-live")
            }),
            ("v2-08-chip-menu", |s| {
                vitrine_v2::composition_scene(s, "v2-08-chip-menu")
            }),
            ("v2-63-popover-menu", |s| {
                vitrine_v2::composition_scene(s, "v2-63-popover-menu")
            }),
            ("v2-06-text-field", |s| {
                vitrine_v2::composition_scene(s, "v2-06-text-field")
            }),
            ("v2-06-text-field-error", |s| {
                vitrine_v2::composition_scene(s, "v2-06-text-field-error")
            }),
            ("v2-06-text-field-pending", |s| {
                vitrine_v2::composition_scene(s, "v2-06-text-field-pending")
            }),
            ("v2-07-editable-text", |s| {
                vitrine_v2::composition_scene(s, "v2-07-editable-text")
            }),
            ("v2-07-editable-text-error", |s| {
                vitrine_v2::composition_scene(s, "v2-07-editable-text-error")
            }),
            ("v2-23-sidebar", |s| {
                vitrine_v2::composition_scene(s, "v2-23-sidebar")
            }),
            ("v2-23-sidebar-grouped", |s| {
                vitrine_v2::composition_scene(s, "v2-23-sidebar-grouped")
            }),
            ("v2-24-top-bar", |s| {
                vitrine_v2::composition_scene(s, "v2-24-top-bar")
            }),
            ("v2-37-fit-grid", |s| {
                vitrine_v2::composition_scene(s, "v2-37-fit-grid")
            }),
            ("v2-37-fit-grid-foundation", |s| {
                vitrine_v2::composition_scene(s, "v2-37-fit-grid-foundation")
            }),
            ("v2-37-fit-grid-narrow", |s| {
                vitrine_v2::composition_scene(s, "v2-37-fit-grid-narrow")
            }),
            ("v2-90-image-list", |s| {
                vitrine_v2::composition_scene(s, "v2-90-image-list")
            }),
            ("v2-91-carousel", |s| {
                vitrine_v2::composition_scene(s, "v2-91-carousel")
            }),
            ("v2-92-masonry", |s| {
                vitrine_v2::composition_scene(s, "v2-92-masonry")
            }),
            ("v2-93-split-pane", |s| {
                vitrine_v2::composition_scene(s, "v2-93-split-pane")
            }),
            ("v2-93-split-pane-vertical", |s| {
                vitrine_v2::composition_scene(s, "v2-93-split-pane-vertical")
            }),
            ("v2-96-agenda-schedule", |s| {
                vitrine_v2::composition_scene(s, "v2-96-agenda-schedule")
            }),
            ("v2-96-agenda-schedule-week", |s| {
                vitrine_v2::composition_scene(s, "v2-96-agenda-schedule-week")
            }),
            ("v2-96-agenda-schedule-timeline", |s| {
                vitrine_v2::composition_scene(s, "v2-96-agenda-schedule-timeline")
            }),
            ("v2-25-context-menu", |s| {
                vitrine_v2::existing_scene(s, "v2-25-context-menu")
            }),
            ("v2-26-command-palette", |s| {
                vitrine_v2::existing_scene(s, "v2-26-command-palette")
            }),
            ("v2-54-count-up", |s| {
                vitrine_v2::existing_scene(s, "v2-54-count-up")
            }),
            ("v2-55-roll-clock", |s| {
                vitrine_v2::existing_scene(s, "v2-55-roll-clock")
            }),
            ("v2-56-ring", |s| {
                vitrine_v2::existing_scene(s, "v2-56-ring")
            }),
            ("v2-57-toast", |s| {
                vitrine_v2::existing_scene(s, "v2-57-toast")
            }),
            ("v2-58-banner", |s| {
                vitrine_v2::existing_scene(s, "v2-58-banner")
            }),
            ("v2-59-progress-bar", |s| {
                vitrine_v2::existing_scene(s, "v2-59-progress-bar")
            }),
            ("v2-64-sheet", |s| {
                vitrine_v2::existing_scene(s, "v2-64-sheet")
            }),
            ("v2-66-drop-zone", |s| {
                vitrine_v2::existing_scene(s, "v2-66-drop-zone")
            }),
            ("v2-09-swatches", |s| {
                vitrine_v2::new_p2_scene(s, vitrine_v2::p2_new::Section::Swatches)
            }),
            ("v2-27-tree-branch", |s| {
                vitrine_v2::new_p2_scene(s, vitrine_v2::p2_new::Section::TreeBranch)
            }),
            ("v2-38-markdown", |s| {
                vitrine_v2::new_p2_scene(s, vitrine_v2::p2_new::Section::Markdown)
            }),
            ("v2-85-code-block", |s| {
                vitrine_v2::new_p2_scene(
                    s,
                    vitrine_v2::p2_new::Section::Code(vitrine_v2::p2_new::Code::Rust),
                )
            }),
            ("v2-85-code-block-plain", |s| {
                vitrine_v2::new_p2_scene(
                    s,
                    vitrine_v2::p2_new::Section::Code(vitrine_v2::p2_new::Code::Plain),
                )
            }),
            ("v2-85-code-block-diff", |s| {
                vitrine_v2::new_p2_scene(
                    s,
                    vitrine_v2::p2_new::Section::Code(vitrine_v2::p2_new::Code::Diff),
                )
            }),
            ("v2-85-code-block-long", |s| {
                vitrine_v2::new_p2_scene(
                    s,
                    vitrine_v2::p2_new::Section::Code(vitrine_v2::p2_new::Code::Long),
                )
            }),
            ("v2-85-code-block-wrap", |s| {
                vitrine_v2::new_p2_scene(
                    s,
                    vitrine_v2::p2_new::Section::Code(vitrine_v2::p2_new::Code::Wrap),
                )
            }),
            ("v2-85-code-block-virtual", |s| {
                vitrine_v2::new_p2_scene(
                    s,
                    vitrine_v2::p2_new::Section::Code(vitrine_v2::p2_new::Code::Virtual),
                )
            }),
            ("v2-85-code-block-empty", |s| {
                vitrine_v2::new_p2_scene(
                    s,
                    vitrine_v2::p2_new::Section::Code(vitrine_v2::p2_new::Code::Empty),
                )
            }),
            ("v2-85-code-block-copied", |s| {
                vitrine_v2::new_p2_scene(
                    s,
                    vitrine_v2::p2_new::Section::Code(vitrine_v2::p2_new::Code::Copied),
                )
            }),
            ("v2-65-dialog", |s| {
                vitrine_v2::new_p2_scene(s, vitrine_v2::p2_new::Section::Dialog)
            }),
            ("v2-88-org-connector", |s| {
                vitrine_v2::new_p2_scene(s, vitrine_v2::p2_new::Section::Org(false))
            }),
            ("v2-88-org-connector-working", |s| {
                vitrine_v2::new_p2_scene(s, vitrine_v2::p2_new::Section::Org(true))
            }),
            ("v2-10-select-combobox", |s| {
                vitrine_v2::forms_scene(s, vitrine_v2::forms::Section::Select)
            }),
            ("v2-10-select-combobox-grouped-single", |s| {
                vitrine_v2::grouped_combobox_scene(s, vitrine_v2::forms::GroupedScene::Single)
            }),
            ("v2-10-select-combobox-grouped-multi", |s| {
                vitrine_v2::grouped_combobox_scene(s, vitrine_v2::forms::GroupedScene::Multi)
            }),
            ("v2-10-select-combobox-grouped-loading", |s| {
                vitrine_v2::grouped_combobox_scene(s, vitrine_v2::forms::GroupedScene::Loading)
            }),
            ("v2-10-select-combobox-grouped-stale", |s| {
                vitrine_v2::grouped_combobox_scene(s, vitrine_v2::forms::GroupedScene::Stale)
            }),
            ("v2-10-select-combobox-grouped-disabled", |s| {
                vitrine_v2::grouped_combobox_scene(s, vitrine_v2::forms::GroupedScene::Disabled)
            }),
            ("v2-11-field-form-questionnaire", |s| {
                vitrine_v2::forms_scene(s, vitrine_v2::forms::Section::Questionnaire)
            }),
            ("v2-11-field-form", |s| {
                vitrine_v2::forms_scene(s, vitrine_v2::forms::Section::Form)
            }),
            ("v2-12-masked-field", |s| {
                vitrine_v2::forms_scene(s, vitrine_v2::forms::Section::Mask)
            }),
            ("v2-13-number-field", |s| {
                vitrine_v2::forms_scene(s, vitrine_v2::forms::Section::Number)
            }),
            ("v2-14-date-picker", |s| {
                vitrine_v2::forms_scene(s, vitrine_v2::forms::Section::Date)
            }),
            ("v2-14-date-picker-date-time", |s| {
                vitrine_v2::composition_scene(s, "v2-14-date-picker-date-time")
            }),
            ("v2-14-date-picker-date-time-invalid", |s| {
                vitrine_v2::composition_scene(s, "v2-14-date-picker-date-time-invalid")
            }),
            ("v2-14-date-picker-date-time-empty", |s| {
                vitrine_v2::composition_scene(s, "v2-14-date-picker-date-time-empty")
            }),
            ("v2-14-date-picker-range", |s| {
                vitrine_v2::composition_scene(s, "v2-14-date-picker-range")
            }),
            ("v2-14-date-picker-range-invalid", |s| {
                vitrine_v2::composition_scene(s, "v2-14-date-picker-range-invalid")
            }),
            ("v2-15-time-picker-range", |s| {
                vitrine_v2::composition_scene(s, "v2-15-time-picker-range")
            }),
            ("v2-15-time-picker-range-invalid", |s| {
                vitrine_v2::composition_scene(s, "v2-15-time-picker-range-invalid")
            }),
            ("v2-15-time-picker", |s| {
                vitrine_v2::forms_scene(s, vitrine_v2::forms::Section::Time)
            }),
            ("v2-17-suggestion-search", |s| {
                vitrine_v2::forms_scene(s, vitrine_v2::forms::Section::Suggestion)
            }),
            ("v2-19-radio-group", |s| {
                vitrine_v2::forms_scene(s, vitrine_v2::forms::Section::Radio)
            }),
            ("v2-20-slider", |s| {
                vitrine_v2::forms_scene(s, vitrine_v2::forms::Section::Slider)
            }),
            ("v2-21-tags", |s| {
                vitrine_v2::forms_scene(s, vitrine_v2::forms::Section::Tags)
            }),
            ("v2-22-rating", |s| {
                vitrine_v2::forms_scene(s, vitrine_v2::forms::Section::Rating)
            }),
            ("v2-28-tabs", |s| {
                s.scene = Scene::NavigationV2;
                s.navigation = vitrine_v2::navigation::State::new(28);
            }),
            ("v2-29-bottom-nav", |s| {
                s.scene = Scene::NavigationV2;
                s.navigation = vitrine_v2::navigation::State::new(29);
            }),
            ("v2-30-stepper", |s| {
                s.scene = Scene::NavigationV2;
                s.navigation = vitrine_v2::navigation::State::new(30);
            }),
            ("v2-31-pagination", |s| {
                s.scene = Scene::NavigationV2;
                s.navigation = vitrine_v2::navigation::State::new(31);
            }),
            ("v2-32-breadcrumbs", |s| {
                s.scene = Scene::NavigationV2;
                s.navigation = vitrine_v2::navigation::State::new(32);
            }),
            ("v2-33-link", |s| {
                s.scene = Scene::NavigationV2;
                s.navigation = vitrine_v2::navigation::State::new(33);
            }),
            ("v2-34-tree", |s| {
                s.scene = Scene::NavigationV2;
                s.navigation = vitrine_v2::navigation::State::new(34);
            }),
            ("v2-34-tree-virtual", |s| {
                s.scene = Scene::NavigationV2;
                s.navigation = vitrine_v2::navigation::State::tree_virtual();
            }),
            ("v2-34-tree-edit-reorder", |s| {
                s.scene = Scene::NavigationV2;
                s.navigation = vitrine_v2::navigation::State::tree_edit();
            }),
            ("v2-34-tree-lazy-loading", |s| {
                s.scene = Scene::NavigationV2;
                s.navigation = vitrine_v2::navigation::State::tree_lazy(
                    sync_labs_ui_rune::TreeLoadState::Loading,
                );
            }),
            ("v2-34-tree-lazy-error", |s| {
                s.scene = Scene::NavigationV2;
                s.navigation = vitrine_v2::navigation::State::tree_lazy(
                    sync_labs_ui_rune::TreeLoadState::Failed("Amostra".into()),
                );
            }),
            ("v2-98-menubar", |s| {
                s.scene = Scene::NavigationV2;
                s.navigation = vitrine_v2::navigation::State::new(98);
            }),
            ("v2-98-menubar-open", |s| {
                s.scene = Scene::NavigationV2;
                s.navigation = vitrine_v2::navigation::State::menubar_open(false);
            }),
            ("v2-98-menubar-nested", |s| {
                s.scene = Scene::NavigationV2;
                s.navigation = vitrine_v2::navigation::State::menubar_open(true);
            }),
            ("v2-63-popover-menu-arbitrary", |s| {
                s.scene = Scene::NavigationV2;
                s.navigation = vitrine_v2::navigation::State::new(163);
            }),
            ("v2-63-popover-menu-arbitrary-open", |s| {
                s.scene = Scene::NavigationV2;
                s.navigation = vitrine_v2::navigation::State::popover_open();
            }),
            ("v2-39-data-table", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::new(39);
            }),
            ("v2-39-data-table-windowed", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::windowed_table();
            }),
            ("v2-39-data-table-virtual", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::virtual_table();
            }),
            ("v2-39-data-table-filter-edit", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::filter_edit_table(false);
            }),
            ("v2-39-data-table-filter-edit-active", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::filter_edit_table(true);
            }),
            ("v2-40-board", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::new(40);
            }),
            ("v2-41-grouped-card-list", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::new(41);
            }),
            ("v2-84-virtual-list", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::virtual_list(false, false);
            }),
            ("v2-84-virtual-list-passive", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::virtual_list(true, false);
            }),
            ("v2-84-virtual-list-disabled", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::virtual_list(true, true);
            }),
            ("v2-84-virtual-list-empty", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::virtual_list_empty();
            }),
            ("v2-84-virtual-list-loading", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::virtual_list_loading();
            }),
            ("v2-84-virtual-list-loading-rows", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::virtual_list_loading_rows();
            }),
            ("v2-84-virtual-list-messages", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::virtual_list_messages();
            }),
            ("v2-42-stat-kpi", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::new(42);
            }),
            ("v2-43-badge-status-pill", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::new(43);
            }),
            ("v2-44-chip", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::new(44);
            }),
            ("v2-45-timeline", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::new(45);
            }),
            ("v2-45-timeline-trace", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::trace(false);
            }),
            ("v2-45-timeline-trace-empty", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::trace(true);
            }),
            ("v2-46-graph-view", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::new(46);
            }),
            ("v2-47-avatar-group", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::new(47);
            }),
            ("v2-52-divider", |s| {
                s.scene = Scene::DataV2;
                s.data = vitrine_v2::data::State::new(52);
            }),
            ("v2-48-accordion-collapsible", |s| {
                s.scene = Scene::FeedbackV2;
                s.feedback = vitrine_v2::feedback::State::new(48);
            }),
            ("v2-49-empty-state", |s| {
                s.scene = Scene::FeedbackV2;
                s.feedback = vitrine_v2::feedback::State::new(49);
            }),
            ("v2-50-skeleton", |s| {
                s.scene = Scene::FeedbackV2;
                s.feedback = vitrine_v2::feedback::State::new(50);
            }),
            ("v2-51-agenda-calendar", |s| {
                s.scene = Scene::FeedbackV2;
                s.feedback = vitrine_v2::feedback::State::new(51);
            }),
            ("v2-60-inline-alert", |s| {
                s.scene = Scene::FeedbackV2;
                s.feedback = vitrine_v2::feedback::State::new(60);
            }),
            ("v2-61-spinner", |s| {
                s.scene = Scene::FeedbackV2;
                s.feedback = vitrine_v2::feedback::State::new(61);
            }),
            ("v2-62-tooltip", |s| {
                s.scene = Scene::FeedbackV2;
                s.feedback = vitrine_v2::feedback::State::new(62);
            }),
            ("v2-67-bottom-sheet", |s| {
                s.scene = Scene::FeedbackV2;
                s.feedback = vitrine_v2::feedback::State::new(67);
            }),
            ("v2-68-hover-card", |s| {
                s.scene = Scene::FeedbackV2;
                s.feedback = vitrine_v2::feedback::State::new(68);
            }),
            ("v2-69-confirm-destructive", |s| {
                s.scene = Scene::FeedbackV2;
                s.feedback = vitrine_v2::feedback::State::new(69);
            }),
            ("v2-70-bar-chart", |s| {
                s.scene = Scene::ChartsMediaV2;
                s.charts_media = vitrine_v2::charts_media::State::new(70);
            }),
            ("v2-71-line-area-chart", |s| {
                s.scene = Scene::ChartsMediaV2;
                s.charts_media = vitrine_v2::charts_media::State::new(71);
            }),
            ("v2-72-funnel-chart", |s| {
                s.scene = Scene::ChartsMediaV2;
                s.charts_media = vitrine_v2::charts_media::State::new(72);
            }),
            ("v2-73-sparkline", |s| {
                s.scene = Scene::ChartsMediaV2;
                s.charts_media = vitrine_v2::charts_media::State::new(73);
            }),
            ("v2-74-donut-chart", |s| {
                s.scene = Scene::ChartsMediaV2;
                s.charts_media = vitrine_v2::charts_media::State::new(74);
            }),
            ("v2-74-donut-chart-solid-pie", |s| {
                s.scene = Scene::ChartsMediaV2;
                s.charts_media = vitrine_v2::charts_media::State::new(174);
            }),
            ("v2-75-heatmap", |s| {
                s.scene = Scene::ChartsMediaV2;
                s.charts_media = vitrine_v2::charts_media::State::new(75);
            }),
            ("v2-94-gauge", |s| {
                s.scene = Scene::ChartsMediaV2;
                s.charts_media = vitrine_v2::charts_media::State::new(94);
            }),
            ("v2-100-radial-chart", |s| {
                s.scene = Scene::ChartsMediaV2;
                s.charts_media = vitrine_v2::charts_media::State::new(100);
            }),
            ("v2-99-sankey-chart", |s| {
                s.scene = Scene::ChartsMediaV2;
                s.charts_media = vitrine_v2::charts_media::State::new(99);
            }),
            ("v2-97-radar-chart", |s| {
                s.scene = Scene::ChartsMediaV2;
                s.charts_media = vitrine_v2::charts_media::State::new(97);
            }),
            ("v2-95-scatter-chart", |s| {
                s.scene = Scene::ChartsMediaV2;
                s.charts_media = vitrine_v2::charts_media::State::new(95);
            }),
            ("v2-75-heatmap-signed", |s| {
                s.scene = Scene::ChartsMediaV2;
                s.charts_media = vitrine_v2::charts_media::State::new(175);
            }),
            ("v2-16-upload", |s| {
                s.scene = Scene::ChartsMediaV2;
                s.charts_media = vitrine_v2::charts_media::State::new(16);
            }),
            ("v2-16-upload-attachments", |s| {
                s.scene = Scene::ChartsMediaV2;
                s.charts_media = vitrine_v2::charts_media::State::new(116);
            }),
            ("v2-18-audio-recorder", |s| {
                s.scene = Scene::ChartsMediaV2;
                s.charts_media = vitrine_v2::charts_media::State::new(18);
            }),
            ("v2-76-dockable-workspace", |s| {
                s.scene = Scene::MarketV2;
                s.market = vitrine_v2::market::State::new(76);
            }),
            ("v2-76-dockable-workspace-labels", |s| {
                s.scene = Scene::MarketV2;
                s.market = vitrine_v2::market::State::new(82);
            }),
            ("v2-76-dockable-workspace-bounded-scroll", |s| {
                s.scene = Scene::MarketV2;
                s.market = vitrine_v2::market::State::new(83);
            }),
            ("v2-77-interactive-series-chart", |s| {
                s.scene = Scene::MarketV2;
                s.market = vitrine_v2::market::State::new(77);
            }),
            ("v2-78-depth-ladder", |s| {
                s.scene = Scene::MarketV2;
                s.market = vitrine_v2::market::State::new(78);
            }),
            ("v2-79-event-tape", |s| {
                s.scene = Scene::MarketV2;
                s.market = vitrine_v2::market::State::new(79);
            }),
            ("v2-80-quote-strip", |s| {
                s.scene = Scene::MarketV2;
                s.market = vitrine_v2::market::State::new(80);
            }),
            ("v2-o4-synthetic-station", |s| {
                s.scene = Scene::MarketV2;
                s.market = vitrine_v2::market::State::new(81);
            }),
            ("tema", |s| s.scene = Scene::Overview),
            ("paleta", |s| s.scene = Scene::Palette),
            ("tema-sync-labs", |s| s.scene = Scene::Brand),
            ("tipografia", |s| s.scene = Scene::Typography),
            ("molas", |s| s.scene = Scene::Springs),
            ("forma", |s| s.scene = Scene::Shape),
            ("icones", |s| s.scene = Scene::Icons),
            ("kit", |s| s.scene = Scene::Kit),
            ("controles", |s| s.scene = Scene::Controls),
            ("identidade", |s| s.scene = Scene::Identity),
            ("campos", campos),
            ("moldura", |s| s.scene = Scene::Frame),
            ("hoje", |s| s.scene = Scene::Today),
            ("hoje-aviso", |s| {
                s.scene = Scene::Today;
                s.hoje.held_toast = true;
            }),
            ("quadro", |s| s.scene = Scene::Board),
            ("quadro-menu", |s| {
                s.scene = Scene::Board;
                s.quadro.start = Some(QuadroStart::Menu);
            }),
            ("quadro-arraste", |s| {
                s.scene = Scene::Board;
                s.quadro.start = Some(QuadroStart::Drag);
            }),
            ("painel", |s| {
                s.scene = Scene::Panel;
                s.painel.start = Some(PainelStart::Sheet);
            }),
            ("painel-paleta", |s| {
                s.scene = Scene::Panel;
                s.painel.start = Some(PainelStart::Palette);
            }),
            ("painel-paleta-revisao", |s| {
                s.scene = Scene::Panel;
                s.painel.start = Some(PainelStart::Revisao);
            }),
            ("painel-notificacao", |s| {
                s.scene = Scene::Panel;
                s.painel.start = Some(PainelStart::Banner);
            }),
            ("painel-erro", |s| {
                s.scene = Scene::Panel;
                s.painel.start = Some(PainelStart::Erro);
            }),
            ("moldura-grupos", |s| {
                s.scene = Scene::Frame;
                s.grouped = true;
            }),
        ],
        fonts: &FONTS,
        families: ("Inter", "JetBrains Mono"),
        poll: Some(poll),
        ..r::AppSpec::new(
            "sync_labs_ui",
            VITRINE_WINDOW_SIZE,
            || State {
                qualification_surface: qualification_surface(),
                reduced_motion: r::tooling::extra_args()
                    .iter()
                    .any(|arg| arg == "--reduced-motion"),
                glass_pure: r::tooling::extra_args()
                    .iter()
                    .any(|arg| arg == "--glass-pure"),
                on: true,
                done: true,
                checked: true,
                live_active: true,
                side_open: true,
                ..State::default()
            },
            view,
        )
    }
}

fn qualification_policy() -> Option<sync_labs_ui_rune::RenderPolicy> {
    use sync_labs_ui_rune::RenderPolicy;
    match std::env::var("SYNC_UI_QUALIFICATION_MODE").as_deref() {
        Ok("cpu") => Some(RenderPolicy::Cpu),
        Ok("gpu") => Some(RenderPolicy::Gpu),
        Ok("auto") => Some(RenderPolicy::Auto),
        Ok("hybrid") => Some(RenderPolicy::Hybrid),
        Ok(_) => panic!("invalid qualification mode"),
        Err(_) if std::env::var("SYNC_UI_QUALIFICATION_HYBRID_HEADLESS").as_deref() == Ok("1") => {
            Some(RenderPolicy::Hybrid)
        }
        Err(_) => None,
    }
}

fn qualification_plan() -> sync_labs_ui_rune::RenderPlan {
    use sync_labs_ui_rune::RenderTarget;
    let target = if r::tooling::is_headless() {
        RenderTarget::Headless
    } else if cfg!(target_os = "windows") {
        RenderTarget::WindowsOpaque
    } else if cfg!(target_os = "linux") {
        RenderTarget::LinuxOpaque
    } else {
        RenderTarget::Other
    };
    let plan = qualification_policy()
        .expect("qualification policy")
        .plan(target);
    match std::env::var("SYNC_UI_QUALIFICATION_GPU").as_deref() {
        Ok("high") => plan.with_gpu_power(sync_labs_ui_rune::GpuPower::HighPerformance),
        Ok(_) => panic!("invalid qualification gpu"),
        Err(_) => plan,
    }
}

fn qualification_surface() -> Option<sync_labs_ui_rune::CpuPixelSurface> {
    use sync_labs_ui_rune::{CpuPixelSurface, OpaqueRect, RenderPolicy};
    if qualification_policy() != Some(RenderPolicy::Hybrid) {
        return None;
    }
    let mut surface = CpuPixelSurface::new(64, 24).expect("bounded CPU surface");
    surface
        .draw(
            [21, 25, 31],
            &[OpaqueRect::new(8, 4, 32, 16, [68, 181, 170])],
        )
        .expect("neutral CPU fixture");
    record_qualification_surface(&surface, "SYNC_UI_QUALIFICATION_SURFACE_OUT", false);
    Some(surface)
}

fn record_qualification_surface(
    surface: &sync_labs_ui_rune::CpuPixelSurface,
    output_env: &str,
    updated: bool,
) {
    surface
        .with_rgba(|w, h, rgba| {
            use std::io::Write;
            assert_eq!((w, h, rgba.len()), (64, 24, 64 * 24 * 4));
            if let Some(path) = std::env::var_os(output_env) {
                let mut file = std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(path)
                    .expect("new task-owned CPU surface artifact");
                file.write_all(rgba).expect("CPU surface artifact");
            }
            eprintln!(
                "qualification.surface {w}x{h} bytes={} updated={updated}",
                rgba.len()
            );
        })
        .expect("published CPU bytes");
}

fn update_qualification_surface(s: &mut State, tx: &mut r::Tx) {
    use sync_labs_ui_rune::OpaqueRect;
    if let Some(surface) = &mut s.qualification_surface {
        surface
            .draw(
                [21, 25, 31],
                &[OpaqueRect::new(24, 4, 32, 16, [68, 181, 170])],
            )
            .expect("updated neutral CPU fixture");
        record_qualification_surface(surface, "SYNC_UI_QUALIFICATION_SURFACE_UPDATED_OUT", true);
        s.qualification_surface_updated = true;
        tx.request_urgent_frame();
    }
}

fn qualification_view(s: &State, cx: &mut r::Cx<State>) -> r::El {
    use std::sync::atomic::{AtomicU8, Ordering};
    use sync_labs_ui_rune::RendererObservation;
    static LAST: AtomicU8 = AtomicU8::new(0);
    let plan = qualification_plan();
    let observation = bridge::renderer_observation(cx, plan);
    let (value, name) = match observation {
        RendererObservation::CpuPainter => (1, "Cpu"),
        RendererObservation::Wgpu => (2, "Gpu"),
        RendererObservation::Unknown => (3, "Unknown"),
    };
    if LAST.swap(value, Ordering::Relaxed) != value {
        eprintln!("qualification.view {name}");
        eprintln!("qualification.preference {:?}", plan.status(observation));
    }
    let base = view(s, cx);
    if let Some(surface) = &s.qualification_surface {
        // Deliberately different composition context: a real CPU-produced image plus the ordinary scene.
        // Reserve a separate band rather than overlaying or claiming the component itself rasterizes on CPU.
        r::col()
            .key("qualification-hybrid-root")
            .w_full()
            .h_full()
            .child(bridge::el(surface.node(
                "qualification-cpu-surface",
                if s.qualification_surface_updated {
                    "CPU two-color tile, updated"
                } else {
                    "CPU two-color tile"
                },
            )))
            .child(base.h_frac(0.94))
    } else {
        base
    }
}

const VITRINE_WINDOW_SIZE: (f32, f32) = (900., 700.);
static INITIAL_VITRINE_WIDTH: std::sync::OnceLock<f32> = std::sync::OnceLock::new();

fn initial_vitrine_width() -> Option<f32> {
    INITIAL_VITRINE_WIDTH.get().copied()
}

fn main() {
    // Tooling's requested logical window size is known before the fixture is built.
    // Native window constraints may still change it; measured layout owns subsequent sizes.
    let width = r::tooling::Args::parse()
        .size
        .map(|size| size.0)
        .filter(|width| width.is_finite() && *width > 0.)
        .unwrap_or(VITRINE_WINDOW_SIZE.0);
    let _ = INITIAL_VITRINE_WIDTH.set(width);
    if qualification_policy().is_some() {
        let plan = qualification_plan();
        let mut spec = app_spec();
        spec.view = qualification_view;
        if r::tooling::is_headless() {
            assert!(
                std::env::var("SYNC_UI_QUALIFICATION_MODE").is_err(),
                "native mode requires a real window"
            );
            r::run(spec);
            return;
        }
        let dwell = std::env::var("SYNC_UI_QUALIFICATION_SECONDS")
            .ok()
            .map(|v| v.parse::<u64>().expect("qualification dwell seconds"))
            .unwrap_or(5);
        assert!(
            (1..=15).contains(&dwell),
            "qualification dwell outside 1..15 seconds"
        );
        eprintln!("qualification.pid {}", std::process::id());
        eprintln!("qualification.plan {plan:?}");
        let hybrid = plan.policy() == sync_labs_ui_rune::RenderPolicy::Hybrid;
        let app = bridge::render_policy(r::App::new(spec), plan);
        let handle = app.handle();
        let mut started = false;
        app.on_ready(move |_| {
            if started {
                return;
            }
            started = true;
            eprintln!("qualification.ready");
            let handle = handle.clone();
            std::thread::spawn(move || {
                let duration = std::time::Duration::from_secs(dwell);
                if hybrid {
                    let offset = std::time::Duration::from_millis(500);
                    std::thread::sleep(offset);
                    handle.update(update_qualification_surface);
                    std::thread::sleep(duration.saturating_sub(offset));
                } else {
                    std::thread::sleep(duration);
                }
                let marks: Vec<_> = r::marks::marks()
                    .into_iter()
                    .map(|(name, _)| name)
                    .collect();
                let record = serde_json::json!({"marks": marks, "notes": r::marks::notes()});
                eprintln!("qualification.end {record}");
                handle.quit();
            });
        })
        .run();
    } else {
        r::run(app_spec());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sync_labs_ui_rune::SupportedView;

    fn scene(name: &str, dark: bool) -> r::Runtime<State> {
        let spec = app_spec();
        let (_, setup) = spec
            .scenes
            .iter()
            .find(|(scene, _)| *scene == name)
            .unwrap();
        let mut state = State::default();
        setup(&mut state);
        let mut rt = r::Runtime::with_text(
            state,
            spec.view,
            (1920., 1080.),
            r::Env::new(dark, 1.),
            r::text::TextSystem::new(spec.fonts, spec.families),
        );
        rt.poll = spec.poll;
        for _ in 0..3 {
            rt.frame(0.);
        }
        rt
    }

    fn colour(tok::Rgba(r, g, b, a): tok::Rgba) -> r::Color {
        let decode = |v: u8| r::color::srgb_decode(f32::from(v) / 255.);
        r::Color {
            r: decode(r),
            g: decode(g),
            b: decode(b),
            a: f32::from(a) / 255.,
        }
    }

    fn element(rt: &r::Runtime<State>, key: &str) -> r::ElementInfo {
        rt.elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("missing {key}"))
    }

    #[test]
    fn stepper_scene_advance_distinguishes_blocked_action() {
        fn node<'a>(tree: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
            if tree["key"] == key {
                return Some(tree);
            }
            tree["children"]
                .as_array()?
                .iter()
                .find_map(|child| node(child, key))
        }
        for dark in [false, true] {
            let mut rt = scene("v2-30-stepper", dark);
            let q = Theme::new(dark, Accent::Blue).tone();
            assert!(element(&rt, "g-steps").rect[2] <= 620.5);
            let blocked = element(&rt, "g-next");
            assert_eq!(blocked.role, "button");
            assert_eq!(blocked.label.as_deref(), Some("Avançar"));
            assert_eq!(blocked.layer_opacity, 0.55);
            let tree = rt.accessibility_json();
            let next = node(&tree, "g-next").unwrap();
            assert!(
                next["states"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|state| state == "disabled")
            );
            assert!(!next["actions"].as_array().is_some_and(|actions| {
                actions
                    .iter()
                    .any(|action| action == "click" || action == "focus")
            }));
            press(&mut rt, "g-next");
            assert_eq!(
                node(&rt.accessibility_json(), "g-steps-0").unwrap()["current"],
                "step"
            );
            assert_eq!(element(&rt, "g-next").layer_opacity, 0.55);
            press(&mut rt, "g-validate");
            let ready = element(&rt, "g-next");
            assert_eq!(ready.layer_opacity, 1.);
            assert_eq!(ready.fill, colour(q.accent));
            press(&mut rt, "g-next");
            assert_eq!(
                node(&rt.accessibility_json(), "g-steps-1").unwrap()["current"],
                "step"
            );
            assert_eq!(element(&rt, "g-next").layer_opacity, 0.55);
        }
    }

    #[test]
    fn grouped_combobox_named_scenes_drive_real_host_selection_and_results() {
        let team = "grouped-option-10-team-atlas";
        let personal = "grouped-option-14-personal-atlas";
        let archived = "grouped-option-13-team-archived";
        let visible = |rt: &r::Runtime<State>, key: &str| {
            rt.elements()
                .iter()
                .any(|e| !e.exiting && e.key.as_deref() == Some(key))
        };
        let words = |rt: &r::Runtime<State>, label: &str| {
            rt.elements()
                .iter()
                .any(|e| !e.exiting && e.text.as_deref().is_some_and(|t| t.contains(label)))
        };
        let mut rt = scene("v2-10-select-combobox-grouped-single", false);
        assert!(element(&rt, team).item_selected);
        press(&mut rt, personal);
        assert!(!element(&rt, team).item_selected);
        assert!(element(&rt, personal).item_selected);
        assert!(words(&rt, "Selected IDs: personal-atlas"));
        assert!(words(&rt, "Picks: 1"));

        let mut rt = scene("v2-10-select-combobox-grouped-multi", true);
        press(&mut rt, personal);
        assert!(element(&rt, team).item_selected);
        assert!(element(&rt, personal).item_selected);
        press(&mut rt, archived);
        assert!(element(&rt, "grouped-input").focused);
        assert!(words(&rt, "Picks: 1 · Closes: 0"));
        rt.key(r::KeyEvent::from(r::Key::Escape));
        rt.frame(0.);
        assert!(element(&rt, "grouped-input").focused);
        assert!(!visible(&rt, "grouped-options"));
        assert!(words(&rt, "Picks: 1 · Closes: 1"));

        for name in [
            "v2-10-select-combobox-grouped-loading",
            "v2-10-select-combobox-grouped-stale",
        ] {
            let mut rt = scene(name, false);
            assert!(words(&rt, "Loading"));
            assert!(!visible(&rt, team));
            press(&mut rt, "grouped-resolve");
            assert!(visible(&rt, team));
            assert!(words(&rt, "Request 2 · Result 2"));
            assert!(words(&rt, "Picks: 0"));
        }
        let mut rt = scene("v2-10-select-combobox-grouped-disabled", false);
        assert!(!element(&rt, team).focusable);
        press(&mut rt, "grouped-input");
        rt.key(r::KeyEvent::from(r::Key::Down));
        rt.key(r::KeyEvent::from(r::Key::Enter));
        rt.frame(0.);
        assert!(words(&rt, "Picks: 0 · Closes: 0"));
    }

    #[test]
    fn segmented_scene_status_has_underline_and_green_label() {
        for dark in [false, true] {
            let rt = scene("v2-02-segmented", dark);
            let q = Theme::new(dark, Accent::Blue).tone();
            assert_eq!(element(&rt, "b-status").fill, r::Color::TRANSPARENT);
            let indicator = element(&rt, "b-status-indicator");
            assert_eq!(indicator.fill, colour(q.accent_text));
            assert!((indicator.rect[3] - 3.).abs() <= 0.5);
            assert_eq!(
                element(&rt, "b-status-label-0").text_color,
                Some(colour(q.green_text))
            );
        }
    }

    #[test]
    fn segmented_scene_pending_uses_accent_ink() {
        for dark in [false, true] {
            let mut rt = scene("v2-02-segmented", dark);
            press(&mut rt, "b-status-option-2");
            rt.frame(1.);
            let q = Theme::new(dark, Accent::Blue).tone();
            assert_eq!(
                element(&rt, "b-status-label-2").text_color,
                Some(colour(q.accent_text))
            );
        }
    }

    #[test]
    fn segmented_scene_view_and_filter_keep_underline() {
        for dark in [false, true] {
            let rt = scene("v2-02-segmented", dark);
            let q = Theme::new(dark, Accent::Blue).tone();
            for key in ["b-view", "b-filter"] {
                assert_eq!(element(&rt, key).fill, r::Color::TRANSPARENT);
                assert_eq!(
                    element(&rt, &format!("{key}-indicator")).fill,
                    colour(q.accent_text)
                );
            }
        }
    }

    #[test]
    fn funnel_scene_stages_start_at_same_edge() {
        let rt = scene("v2-72-funnel-chart", false);
        let first = element(&rt, "chart-stage-0").rect;
        for (i, ratio) in [1., 0.6, 0.2].into_iter().enumerate() {
            let rect = element(&rt, &format!("chart-stage-{i}")).rect;
            assert!((rect[2] - first[2] * ratio).abs() <= 0.5);
            assert!((rect[0] - first[0]).abs() <= 0.5);
        }
    }

    fn assert_series_mode(rt: &r::Runtime<State>, chart: usize, mode: SupportedView, volume: bool) {
        assert_eq!(rt.state.market.mode_for_test(chart), mode);
        let prefix = format!("chart-{chart}-point-");
        let observations: Vec<_> = rt
            .elements()
            .into_iter()
            .filter(|e| !e.exiting && e.key.as_deref().is_some_and(|key| key.starts_with(&prefix)))
            .collect();
        assert!(!observations.is_empty(), "missing {prefix} observations");
        for observation in observations {
            let label = observation.label.unwrap();
            assert_eq!(label.contains("; Volume"), volume, "{label}");
            if mode != SupportedView::Candles {
                assert!(!label.contains(" H ") && !label.contains(" C "), "{label}");
            }
        }
        let volume_key = format!("chart-{chart}-volume");
        assert_eq!(
            rt.elements()
                .iter()
                .any(|e| !e.exiting && e.key.as_deref() == Some(&volume_key)),
            volume
        );
        if volume {
            assert!(element(rt, &volume_key).rect[3] > 0.);
        }
    }

    #[test]
    fn interactive_series_scene_opens_in_line_mode() {
        let mut rt = scene("v2-77-interactive-series-chart", false);
        assert_series_mode(&rt, 0, SupportedView::Line, true);
        assert!(
            element(&rt, "chart-0-point-0-0")
                .label
                .unwrap()
                .contains("Volume 0")
        );
        assert!(
            element(&rt, "chart-0-point-0-2")
                .label
                .unwrap()
                .contains("Volume Sem dado")
        );
        assert!(
            element(&rt, "chart-0-point-0-4")
                .label
                .unwrap()
                .contains("Volume Sem dado")
        );
        press(&mut rt, "chart-mode-0");
        assert_series_mode(&rt, 0, SupportedView::Area, true);
        press(&mut rt, "chart-mode-0");
        assert_series_mode(&rt, 0, SupportedView::Candles, true);
        press(&mut rt, "chart-mode-0");
        assert_series_mode(&rt, 0, SupportedView::Line, true);
        press(&mut rt, "empty-0");
        assert!(element(&rt, "chart-0-empty").rect[3] > 0.);
        assert!(element(&rt, "chart-0-volume").rect[3] > 0.);
        assert!(
            rt.elements()
                .iter()
                .any(|e| e.role == "status"
                    && e.text.as_deref() == Some("Volume: Sem dados validos"))
        );
        assert!(!rt.elements().iter().any(|e| {
            !e.exiting
                && e.key
                    .as_deref()
                    .is_some_and(|key| key.starts_with("chart-0-point-"))
        }));
    }

    #[test]
    fn synthetic_station_keeps_candles_and_line() {
        let rt = scene("v2-o4-synthetic-station", false);
        assert_series_mode(&rt, 0, SupportedView::Candles, true);
        assert_series_mode(&rt, 1, SupportedView::Line, false);
    }
    #[test]
    fn context_menu_status_keeps_filled_thumb() {
        for dark in [false, true] {
            let rt = scene("v2-25-context-menu", dark);
            let q = Theme::new(dark, Accent::Blue).tone();
            assert_eq!(element(&rt, "d-menu-status").fill, colour(q.fill2));
            assert_eq!(
                element(&rt, "d-menu-status-indicator").fill,
                colour(q.accent)
            );
        }
    }

    #[test]
    fn v2_o4_wide_station_shows_both_chart_plots_inside_panels() {
        let spec = app_spec();
        let (_, setup) = spec
            .scenes
            .iter()
            .find(|(name, _)| *name == "v2-o4-synthetic-station")
            .unwrap();
        let mut state = State::default();
        setup(&mut state);
        let mut rt = r::Runtime::with_text(
            state,
            spec.view,
            (1920., 1080.),
            r::Env::new(false, 1.),
            r::text::TextSystem::new(spec.fonts, spec.families),
        );
        rt.poll = spec.poll;
        for _ in 0..3 {
            rt.frame(0.);
        }
        for (plot, panel) in [
            ("chart-0-plot", "ws-panel-a"),
            ("chart-1-plot", "ws-panel-b"),
        ] {
            let rect = |key: &str| {
                rt.elements()
                    .into_iter()
                    .find(|e| !e.exiting && e.key.as_deref() == Some(key))
                    .unwrap()
                    .rect
            };
            let r = rect(plot);
            let p = rect(panel);
            assert!(
                r[0] >= p[0]
                    && r[1] >= p[1]
                    && r[0] + r[2] <= p[0] + p[2] + 1.
                    && r[1] + r[3] <= (p[1] + p[3]).min(1080.) + 1.,
                "{plot} must be visible within {panel}: plot={r:?}, panel={p:?}"
            );
        }
    }

    #[test]
    fn v2_o4_narrow_station_has_reachable_panel_selection() {
        let spec = app_spec();
        let (_, setup) = spec
            .scenes
            .iter()
            .find(|(name, _)| *name == "v2-o4-synthetic-station")
            .unwrap();
        let mut state = State::default();
        setup(&mut state);
        let mut rt = r::Runtime::with_text(
            state,
            spec.view,
            (360., 800.),
            r::Env::new(false, 1.),
            r::text::TextSystem::new(spec.fonts, spec.families),
        );
        rt.poll = spec.poll;
        for _ in 0..3 {
            rt.frame(0.);
        }
        let rect = |rt: &r::Runtime<State>, key: &str| {
            rt.elements()
                .into_iter()
                .find(|e| !e.exiting && e.key.as_deref() == Some(key))
                .map(|e| e.rect)
        };
        let p = rect(&rt, "ws-panel-a").unwrap();
        assert!(p[0] >= 0. && p[0] + p[2] <= 360.5);
        assert!(rect(&rt, "ws-panel-b").is_none());
        // The workspace follows the quote cards in the outer scroll; reach its selector by scrolling.
        let mut reached = false;
        for _ in 0..20 {
            let r = rect(&rt, "ws-choose-b").unwrap();
            if r[1] >= 0. && r[1] + r[3] <= 800. {
                reached = true;
                break;
            }
            rt.wheel(180., 500., if r[1] > 400. { -120. } else { 120. });
            rt.frame(0.2);
        }
        assert!(
            reached,
            "workspace selector must be reachable through outer scroll"
        );
        press(&mut rt, "ws-choose-b");
        assert!(rect(&rt, "ws-panel-a").is_none());
        let p = rect(&rt, "ws-panel-b").unwrap();
        assert!(p[0] >= 0. && p[0] + p[2] <= 360.5);
        assert!(rect(&rt, "chart-1-plot").is_some());
    }

    #[test]
    fn v2_final_families_route_real_central_handlers_and_reset() {
        let spec = app_spec();
        let scene = |name: &str| {
            let mut state = State::default();
            let (_, setup) = spec
                .scenes
                .iter()
                .find(|(scene, _)| *scene == name)
                .unwrap_or_else(|| panic!("missing central scene {name}"));
            setup(&mut state);
            let mut rt = r::Runtime::with_text(
                state,
                spec.view,
                (1280., 800.),
                r::Env::new(false, 1.),
                r::text::TextSystem::new(spec.fonts, spec.families),
            );
            rt.poll = spec.poll;
            rt.frame(0.);
            rt
        };
        let visible = |rt: &r::Runtime<State>, key: &str| {
            rt.elements()
                .iter()
                .any(|e| !e.exiting && e.key.as_deref() == Some(key))
        };
        let words = |rt: &r::Runtime<State>, text: &str| {
            rt.elements()
                .iter()
                .any(|e| !e.exiting && e.text.as_deref().is_some_and(|t| t.contains(text)))
        };
        let mut rt = scene("v2-33-link");
        press(&mut rt, "g-link");
        assert!(words(&rt, "Conteúdo local selecionado"));
        assert!(!words(&scene("v2-33-link"), "Conteúdo local selecionado"));

        let mut rt = scene("v2-44-chip");
        press(&mut rt, "h-chip-remove-remove");
        assert!(!visible(&rt, "h-chip-remove"));
        press(&mut rt, "h-chip-reset");
        assert!(visible(&rt, "h-chip-remove"));

        let mut rt = scene("v2-49-empty-state");
        press(&mut rt, "i-empty-state");
        assert!(visible(&rt, "i-empty-clear"));
        press(&mut rt, "i-empty-clear");
        assert!(!visible(&rt, "i-empty-clear"));

        let mut rt = scene("v2-70-bar-chart");
        press(&mut rt, "mode-empty");
        assert!(visible(&rt, "chart-empty"));
        press(&mut rt, "mode-normal");
        assert!(!visible(&rt, "chart-empty"));

        let mut rt = scene("v2-80-quote-strip");
        press(&mut rt, "origin-4");
        assert!(words(&rt, "Alternate quotes"));
        assert!(words(&scene("v2-80-quote-strip"), "Fixture quotes"));
    }

    #[test]
    fn v2_p1_registry_dispatches_the_control_and_composition_views() {
        let scenes: [(fn(&mut State), &str); 2] = [
            (
                |s: &mut State| vitrine_v2::controls_scene(s, "v2-05-check-box"),
                "b-checkbox",
            ),
            (
                |s: &mut State| vitrine_v2::composition_scene(s, "v2-06-text-field"),
                "c-subject-input",
            ),
        ];
        for (setup, key) in scenes {
            let mut state = State::default();
            setup(&mut state);
            let mut rt = r::Runtime::with_text(
                state,
                view,
                (900., 700.),
                r::Env::new(false, 1.),
                r::text::TextSystem::new(&FONTS, ("Inter", "JetBrains Mono")),
            );
            rt.poll = Some(poll);
            rt.frame(0.);
            assert!(
                rt.elements().iter().any(|e| e.key.as_deref() == Some(key)),
                "{key}"
            );
        }
    }

    #[test]
    fn drop_zone_scene_drag_shows_insertion_line_and_moves_card() {
        let mut rt = scene("v2-66-drop-zone", false);
        let card = element(&rt, "d-card").rect;
        let dest = element(&rt, "d-column-1").rect;
        let start = (card[0] + card[2] / 2., card[1] + card[3] / 2.);
        let end = (dest[0] + dest[2] / 2., dest[1] + dest[3] / 2.);
        rt.pointer_move(start.0, start.1);
        rt.pointer_down(start.0, start.1);
        rt.frame(0.);
        rt.pointer_move(end.0, end.1);
        rt.frame(0.);
        rt.frame(1.);
        let slot = element(&rt, "d-zone-1-slot");
        assert!(
            (slot.rect[3] - 5.).abs() < 0.1,
            "insertion line: {:?}",
            slot.rect
        );
        assert!(slot.rect[0] >= dest[0] && slot.rect[0] + slot.rect[2] <= dest[0] + dest[2]);
        assert!(slot.rect[1] >= dest[1] && slot.rect[1] + slot.rect[3] <= dest[1] + dest[3]);

        rt.pointer_up(end.0, end.1);
        rt.frame(0.);
        rt.frame(1.);
        let card = element(&rt, "d-card");
        assert!(card.rect[0] >= dest[0] && card.rect[0] + card.rect[2] <= dest[0] + dest[2]);
        assert!(
            rt.elements()
                .iter()
                .any(|e| !e.exiting && e.text.as_deref() == Some("Movido"))
        );
        assert!(
            !rt.elements()
                .iter()
                .any(|e| !e.exiting && e.key.as_deref() == Some("d-zone-1-slot"))
        );
    }

    #[test]
    fn windowed_data_table_scene_routes_jump_sort_filter_and_selection() {
        let visible = |rt: &r::Runtime<State>, key: &str| {
            rt.elements()
                .iter()
                .any(|e| !e.exiting && e.key.as_deref() == Some(key))
        };
        let words = |rt: &r::Runtime<State>, text: &str| {
            rt.elements()
                .iter()
                .any(|e| !e.exiting && e.text.as_deref() == Some(text))
        };
        let mut rt = scene("v2-39-data-table-windowed", false);
        assert!(visible(&rt, "h-windowed-table-cell-r0000-c0000"));
        assert!(!visible(&rt, "h-windowed-table-cell-r0600-c0800"));
        press(&mut rt, "h-windowed-jump");
        rt.frame(0.);
        assert!(visible(&rt, "h-windowed-table-head-c0800"));
        assert!(visible(&rt, "h-windowed-table-cell-r0600-c0800"));
        press(&mut rt, "h-windowed-table-cell-r0600-c0800");
        rt.frame(0.);
        assert!(words(&rt, "Selecionado r0600"));
        press(&mut rt, "h-windowed-home");
        press(&mut rt, "h-windowed-filter-field-input");
        rt.paste("r0600");
        rt.key(r::KeyEvent::from(r::Key::Enter));
        rt.frame(0.);
        assert_eq!(
            element(&rt, "h-windowed-filter-count").text.as_deref(),
            Some("1 / 1000 registros")
        );
        assert!(visible(&rt, "h-windowed-table-row-r0600"));
        assert!(!visible(&rt, "h-windowed-table-row-r0000"));
        press(&mut rt, "h-windowed-filter-clear");
        rt.frame(0.);
        assert_eq!(
            element(&rt, "h-windowed-filter-count").text.as_deref(),
            Some("1000 / 1000 registros")
        );
        press(&mut rt, "h-windowed-home");
        press(&mut rt, "h-windowed-table-head-c0000");
        press(&mut rt, "h-windowed-table-head-c0000");
        rt.frame(0.);
        assert!(visible(&rt, "h-windowed-table-row-r0999"));
    }
    #[test]
    fn v2_def_central_registry_routes_real_interactions() {
        use vitrine_v2::{forms::Section as F, p2_new::Section as E};
        let scene = |setup: fn(&mut State)| {
            let mut s = State::default();
            setup(&mut s);
            let mut rt = r::Runtime::with_text(
                s,
                view,
                (1280., 800.),
                r::Env::new(false, 1.),
                r::text::TextSystem::new(&FONTS, ("Inter", "JetBrains Mono")),
            );
            rt.poll = Some(poll);
            rt.frame(0.);
            rt
        };
        let visible = |rt: &r::Runtime<State>, key: &str| {
            rt.elements()
                .iter()
                .any(|e| !e.exiting && e.key.as_deref() == Some(key))
        };
        let words = |rt: &r::Runtime<State>, text: &str| {
            rt.elements()
                .iter()
                .any(|e| !e.exiting && e.text.as_deref().is_some_and(|t| t.contains(text)))
        };
        let esc = |rt: &mut r::Runtime<State>| {
            rt.key(r::KeyEvent::from(r::Key::Escape));
            rt.frame(0.);
        };
        let mut rt = scene(|s| vitrine_v2::existing_scene(s, "v2-25-context-menu"));
        esc(&mut rt);
        assert!(!visible(&rt, "d-menu"));
        press(&mut rt, "d-menu-open");
        assert!(visible(&rt, "d-menu"));
        let mut rt = scene(|s| vitrine_v2::existing_scene(s, "v2-26-command-palette"));
        esc(&mut rt);
        assert!(!visible(&rt, "d-palette"));
        press(&mut rt, "d-palette-open");
        assert!(visible(&rt, "d-palette-input"));
        let mut rt = scene(|s| vitrine_v2::existing_scene(s, "v2-54-count-up"));
        press(&mut rt, "d-count-change");
        rt.frame(1.);
        assert!(rt.accessibility_json().to_string().contains("-42"));
        let mut rt = scene(|s| vitrine_v2::existing_scene(s, "v2-55-roll-clock"));
        press(&mut rt, "d-clock-next");
        assert!(
            rt.accessibility_json()
                .to_string()
                .contains("1 minutos e 0 segundos")
        );
        let mut rt = scene(|s| vitrine_v2::existing_scene(s, "v2-56-ring"));
        press(&mut rt, "d-ring-next");
        rt.frame(1.);
        assert!(words(&rt, "60%"));
        let mut rt = scene(|s| vitrine_v2::existing_scene(s, "v2-57-toast"));
        press(&mut rt, "d-toast-1-undo");
        assert!(words(&rt, "Tarefa restaurada"));
        let mut rt = scene(|s| vitrine_v2::existing_scene(s, "v2-58-banner"));
        press(&mut rt, "d-banner-action");
        assert!(words(&rt, "Tentativa registrada"));
        let mut rt = scene(|s| vitrine_v2::existing_scene(s, "v2-59-progress-bar"));
        press(&mut rt, "d-bar-next");
        assert!(rt.accessibility_json().to_string().contains("6"));
        let mut rt = scene(|s| vitrine_v2::existing_scene(s, "v2-64-sheet"));
        esc(&mut rt);
        let handovers = rt.matched_handovers();
        assert!(
            handovers
                .iter()
                .any(|h| h.from.ends_with("/d-sheet") && h.to.ends_with("/d-sheet-open")),
            "Sheet must hand off to its remounted opener: {handovers:?}"
        );
        rt.frame(1.);
        assert!(!visible(&rt, "d-sheet"));
        assert!(
            rt.elements()
                .iter()
                .any(|e| e.key.as_deref() == Some("d-sheet-open") && e.focused)
        );
        press(&mut rt, "d-sheet-open");
        let handovers = rt.matched_handovers();
        assert!(
            handovers
                .iter()
                .any(|h| h.from.ends_with("/d-sheet-open") && h.to.ends_with("/d-sheet")),
            "Opener must hand off to the Sheet: {handovers:?}"
        );
        assert!(!visible(&rt, "d-sheet-open"));
        let mut rt = scene(|s| vitrine_v2::existing_scene(s, "v2-66-drop-zone"));
        press(&mut rt, "d-move");
        assert!(words(&rt, "Movido"));
        let mut rt = scene(|s| vitrine_v2::new_p2_scene(s, E::Swatches));
        press(&mut rt, "accent-forest");
        assert!(rt.accessibility_json().to_string().contains("forest"));
        let mut rt = scene(|s| vitrine_v2::new_p2_scene(s, E::TreeBranch));
        press(&mut rt, "design-toggle");
        assert!(!visible(&rt, "boards"));
        let rt = scene(|s| vitrine_v2::new_p2_scene(s, E::Markdown));
        assert!(words(&rt, "Planejar uma tarefa"));
        assert!(words(&rt, "Pendente"));
        let mut rt = scene(|s| vitrine_v2::new_p2_scene(s, E::Dialog));
        press(&mut rt, "done-dialog");
        assert!(!visible(&rt, "detail-dialog"));

        let mut rt = scene(|s| vitrine_v2::forms_scene(s, F::Select));
        press(&mut rt, "area-select");
        press(&mut rt, "area-select-option-1");
        assert!(!visible(&rt, "area-select-options"));
        let mut rt = scene(|s| vitrine_v2::forms_scene(s, F::Form));
        press(&mut rt, "name-input-input");
        rt.paste("Demo");
        rt.frame(0.);
        press(&mut rt, "form-kind");
        press(&mut rt, "form-kind-option-0");
        press(&mut rt, "form-submit");
        assert!(words(&rt, "Sample submitted"));
        let mut rt = scene(|s| vitrine_v2::forms_scene(s, F::Mask));
        press(&mut rt, "cpf-input");
        rt.paste("1234");
        rt.frame(0.);
        assert!(words(&rt, "digits: 1234"));
        let mut rt = scene(|s| vitrine_v2::forms_scene(s, F::Number));
        press(&mut rt, "number-up");
        assert!(rt.accessibility_json().to_string().contains("4,25"));
        let mut rt = scene(|s| vitrine_v2::forms_scene(s, F::Date));
        press(&mut rt, "date-day-29");
        assert!(!visible(&rt, "date-calendar"));
        let mut rt = scene(|s| vitrine_v2::forms_scene(s, F::Time));
        press(&mut rt, "time-apply");
        assert!(!visible(&rt, "time-options"));
        let mut rt = scene(|s| vitrine_v2::forms_scene(s, F::Suggestion));
        press(&mut rt, "search-input");
        rt.paste("Design");
        rt.frame(0.);
        press(&mut rt, "search-option-0");
        assert!(!visible(&rt, "search-options"));
        let mut rt = scene(|s| vitrine_v2::forms_scene(s, F::Radio));
        press(&mut rt, "radio-option-1");
        assert!(rt.accessibility_json().to_string().contains("Team"));
        let mut rt = scene(|s| vitrine_v2::forms_scene(s, F::Slider));
        fn slider_node(tree: &serde_json::Value) -> Option<&serde_json::Value> {
            if tree["key"] == "slider" {
                return Some(tree);
            }
            tree["children"].as_array()?.iter().find_map(slider_node)
        }
        let tree = rt.accessibility_json();
        let slider = slider_node(&tree).unwrap();
        assert_eq!(slider["value"], "40");
        assert_eq!(slider["range"], serde_json::json!([40., 0., 100., 5.]));
        press(&mut rt, "slider");
        rt.key(r::KeyEvent::from(r::Key::End));
        rt.frame(0.);
        let tree = rt.accessibility_json();
        let slider = slider_node(&tree).unwrap();
        assert_eq!(slider["value"], "100");
        assert_eq!(slider["range"], serde_json::json!([100., 0., 100., 5.]));
        let mut rt = scene(|s| vitrine_v2::forms_scene(s, F::Tags));
        press(&mut rt, "tags-remove-draft");
        assert!(!visible(&rt, "tags-tag-draft"));
        let mut rt = scene(|s| vitrine_v2::forms_scene(s, F::Rating));
        press(&mut rt, "rating-option-4");
        assert!(rt.accessibility_json().to_string().contains("5"));
    }

    #[test]
    fn v2_p1_central_handlers_use_the_app_state_in_every_scene_family() {
        let scene = |name: &str| {
            let mut state = State::default();
            if name.starts_with("v2-01")
                || name.starts_with("v2-02")
                || name.starts_with("v2-03")
                || name.starts_with("v2-04")
                || name.starts_with("v2-05")
            {
                vitrine_v2::controls_scene(&mut state, name);
            } else {
                vitrine_v2::composition_scene(&mut state, name);
            }
            let mut rt = r::Runtime::with_text(
                state,
                view,
                (900., 700.),
                r::Env::new(false, 1.),
                r::text::TextSystem::new(&FONTS, ("Inter", "JetBrains Mono")),
            );
            rt.poll = Some(poll);
            rt.frame(0.);
            rt
        };
        let has_key = |rt: &r::Runtime<State>, key: &str| {
            rt.elements()
                .iter()
                .any(|e| !e.exiting && e.key.as_deref() == Some(key))
        };
        let has_text = |rt: &r::Runtime<State>, text: &str| {
            rt.elements()
                .iter()
                .any(|e| !e.exiting && e.text.as_deref().is_some_and(|t| t.contains(text)))
        };
        fn a11y_node(tree: &serde_json::Value, key: &str) -> Option<serde_json::Value> {
            if tree["key"] == key {
                return Some(tree.clone());
            }
            tree["children"]
                .as_array()?
                .iter()
                .find_map(|child| a11y_node(child, key))
        }
        let mut rt = scene("v2-01-button");
        press(&mut rt, "b-create");
        assert!(has_key(&rt, "b-details"));
        let mut rt = scene("v2-01-button-speed-dial");
        press(&mut rt, "dial-trigger");
        assert!(has_key(&rt, "dial-actions"));
        press(&mut rt, "dial-search");
        assert!(!has_key(&rt, "dial-actions"));
        assert!(has_text(&rt, "Criar: 0 · Buscar: 1 · Revisar: 0"));
        let mut rt = scene("v2-02-segmented");
        press(&mut rt, "b-view-option-1");
        assert_eq!(
            a11y_node(&rt.accessibility_json(), "b-view").unwrap()["value"],
            "Lista"
        );
        let mut rt = scene("v2-03-switch");
        press(&mut rt, "b-notifications");
        assert!(has_text(&rt, "Ligado"));
        let mut rt = scene("v2-04-check-circle");
        press(&mut rt, "b-circle-0");
        rt.frame(2.1);
        assert!(has_text(&rt, "Concluída"));
        let mut rt = scene("v2-05-check-box");
        press(&mut rt, "b-checkbox");
        assert!(
            rt.elements()
                .iter()
                .any(|e| e.text.as_deref() == Some("Marcada"))
        );

        let mut rt = scene("v2-35-avatar");
        press(&mut rt, "c-theme");
        assert!(has_text(&rt, "Tema base: sync-labs"));
        let mut rt = scene("v2-36-surface");
        press(&mut rt, "c-action-card");
        assert!(has_text(&rt, "Aberturas: 1"));
        let mut rt = scene("v2-53-live");
        press(&mut rt, "c-live-toggle");
        assert!(has_text(&rt, "Inativo"));
        let mut rt = scene("v2-08-chip-menu");
        press(&mut rt, "c-project");
        rt.frame(0.1);
        press(&mut rt, "c-project-item-1");
        assert!(has_text(&rt, "Projeto: Some(1)"));
        let mut rt = scene("v2-63-popover-menu");
        rt.frame(0.1);
        press(&mut rt, "c-priority-item-1");
        assert!(has_text(&rt, "Prioridade: Some(1)"));
        let mut rt = scene("v2-06-text-field");
        press(&mut rt, "c-subject-input");
        rt.paste(" novo");
        rt.frame(0.);
        assert!(
            a11y_node(&rt.accessibility_json(), "c-subject-input").unwrap()["value"]
                .as_str()
                .unwrap()
                .contains(" novo")
        );
        let mut rt = scene("v2-06-text-field-error");
        press(&mut rt, "c-message-retry");
        assert!(has_key(&rt, "c-message-sending"));
        let mut rt = scene("v2-06-text-field-pending");
        press(&mut rt, "c-theme");
        assert!(has_text(&rt, "Tema base: sync-labs"));
        let mut rt = scene("v2-07-editable-text");
        press(&mut rt, "c-title");
        rt.paste(" novo");
        rt.key(r::KeyEvent::from(r::Key::Enter));
        rt.frame(0.);
        assert!(has_key(&rt, "c-title-pending"));
        let mut rt = scene("v2-07-editable-text-error");
        press(&mut rt, "c-title-retry");
        rt.frame(0.01);
        assert!(has_key(&rt, "c-title-pending"));
        for name in ["v2-23-sidebar", "v2-23-sidebar-grouped"] {
            let mut rt = scene(name);
            press(&mut rt, "c-route-alpha");
            assert!(has_text(&rt, "Rota: Alfa"));
        }
        let mut rt = scene("v2-24-top-bar");
        press(&mut rt, "c-bar-search");
        assert!(has_text(&rt, "Buscar"));
        for name in ["v2-37-fit-grid", "v2-37-fit-grid-narrow"] {
            let mut rt = scene(name);
            press(&mut rt, "c-theme");
            assert!(has_text(&rt, "Tema base: sync-labs"));
        }
    }

    fn press(rt: &mut r::Runtime<State>, key: &str) {
        let rect = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("missing {key}"))
            .rect;
        let (x, y) = (rect[0] + rect[2] / 2., rect[1] + rect[3] / 2.);
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.frame(0.);
        rt.pointer_up(x, y);
        rt.frame(0.);
    }

    /// The `campos` poll: the demo server unlocks a sent field after 0.75 s and clears it; an
    /// autosaved draft shows "Salvo" for 1.5 s.
    #[test]
    fn campos_demo_server_answers() {
        let mut s = State::default();
        campos(&mut s);
        let mut rt = r::Runtime::with_text(
            s,
            view,
            (900., 700.),
            r::Env::new(false, 1.),
            r::text::TextSystem::new(&FONTS, ("Inter", "JetBrains Mono")),
        );
        rt.poll = Some(poll);
        rt.frame(0.);
        press(&mut rt, "tf-task");
        rt.paste("Revisar relatório");
        rt.frame(0.);
        rt.key(r::KeyEvent::from(r::Key::Enter));
        rt.frame(0.);
        assert!(rt.state.task_submit.locked());
        rt.frame(0.7);
        assert!(rt.state.task_submit.locked(), "still sending at 0.7 s");
        rt.frame(0.1);
        assert!(!rt.state.task_submit.locked(), "answered at 0.8 s");
        assert_eq!(rt.state.task.text(), "");

        let saved = |rt: &r::Runtime<State>| {
            rt.elements()
                .iter()
                .any(|e| !e.exiting && e.key.as_deref() == Some("et-titulo-saved"))
        };
        press(&mut rt, "et-titulo");
        rt.paste(" semanal");
        rt.frame(0.);
        rt.frame(0.85);
        assert!(saved(&rt), "autosaved after the pause");
        rt.frame(1.6);
        assert!(!saved(&rt), "Salvo gone after 1.5 s");
    }

    #[test]
    fn completed_today_fixture_title_keeps_readable_semantic_ink() {
        for dark in [false, true] {
            let rt = scene("hoje-aviso", dark);
            let q = Theme::new(dark, Accent::Blue).tone();
            assert!(rt.state.hoje.done[0]);
            let elements = rt.elements();
            let label = elements
                .iter()
                .find(|e| e.path.ends_with("pv-row-0/#1"))
                .unwrap();
            assert!(
                label
                    .text
                    .as_deref()
                    .is_some_and(|s| s.starts_with("ALF-15 "))
            );
            assert_eq!(label.opacity, 1.0, "completed label should not be faded");
            assert_eq!(label.layer_opacity, 1.0);
            assert_eq!(label.text_color, Some(colour(q.text2)));
            let next = elements
                .iter()
                .find(|e| e.path.ends_with("pv-row-1/#1"))
                .unwrap();
            assert_eq!(next.text_color, Some(colour(q.text)));
            assert_eq!(next.opacity, 1.0);
        }
    }
    /// The `hoje` scene: counts and rings land on open, the clock ticks, the check sends after
    /// 0.9 s and shows the notice, and Desfazer brings the task back as "Desfeito".
    #[test]
    fn hoje_counts_ticks_and_undoes() {
        let mut rt = r::Runtime::with_text(
            State {
                scene: Scene::Today,
                ..State::default()
            },
            view,
            (1280., 800.),
            r::Env::new(false, 1.),
            r::text::TextSystem::new(&FONTS, ("Inter", "JetBrains Mono")),
        );
        rt.poll = Some(poll);
        rt.frame(0.);
        let text = |rt: &r::Runtime<State>, key: &str| {
            rt.elements()
                .into_iter()
                .find(|e| !e.exiting && e.key.as_deref() == Some(key))
                .and_then(|e| e.text)
        };
        rt.frame(1.3);
        assert_eq!(text(&rt, "cu-n2").as_deref(), Some("128"));
        assert_eq!(text(&rt, "rg-week-label").as_deref(), Some("64%"));
        assert_eq!(rt.state.hoje.clock_base, 723);
        press(&mut rt, "cu-plus");
        rt.frame(1.1);
        assert_eq!(text(&rt, "cu-n0").as_deref(), Some("12"));
        press(&mut rt, "pv-0");
        rt.frame(0.5);
        assert!(text(&rt, "toast-1-text").is_none(), "nothing before 0.9 s");
        rt.frame(0.5);
        assert_eq!(
            text(&rt, "toast-1-text").as_deref(),
            Some("ALF-15 concluída")
        );
        assert!(rt.state.hoje.done[0]);
        rt.frame(0.4);
        press(&mut rt, "toast-1-undo");
        assert!(!rt.state.hoje.done[0]);
        assert_eq!(
            text(&rt, "toast-1-text").as_deref(),
            Some("Desfeito: ALF-15 voltou")
        );
    }

    /// The `quadro` scene: the checklist moves both bars, the held drag drops ALF-15 in "Em
    /// revisão" with the notice, and Desfazer puts it back.
    #[test]
    fn quadro_checks_drops_and_undoes() {
        let mut rt = r::Runtime::with_text(
            State {
                scene: Scene::Board,
                quadro: Quadro {
                    start: Some(QuadroStart::Drag),
                    ..Quadro::default()
                },
                ..State::default()
            },
            view,
            (1280., 800.),
            r::Env::new(false, 1.),
            r::text::TextSystem::new(&FONTS, ("Inter", "JetBrains Mono")),
        );
        rt.poll = Some(poll);
        for _ in 0..4 {
            rt.frame(0.05);
        }
        let shown = |rt: &r::Runtime<State>, key: &str| {
            rt.elements()
                .into_iter()
                .any(|e| !e.exiting && e.key.as_deref() == Some(key))
        };
        assert!(shown(&rt, "qd-list-3-slot"), "held over Em revisão");
        press(&mut rt, "qd-marcar");
        assert_eq!(rt.state.quadro.checks, [true; 3]);
        press(&mut rt, "qd-soltar");
        rt.frame(0.5);
        assert_eq!(rt.state.quadro.cols[3], ["ALF-16", "ALF-15"]);
        assert!(shown(&rt, "qd-toast-1-undo"));
        press(&mut rt, "qd-toast-1-undo");
        rt.frame(0.5);
        assert_eq!(rt.state.quadro.cols[2], ["ALF-15"]);
    }

    /// The `painel` scene: the panel opens from the card and closes, Ctrl K finds "Revisão", a
    /// notification goes in 3.8 s and an error stays with "+1 erro".
    #[test]
    fn painel_opens_finds_and_notifies() {
        let mut rt = r::Runtime::with_text(
            State {
                scene: Scene::Panel,
                ..State::default()
            },
            view,
            (1280., 800.),
            r::Env::new(false, 1.),
            r::text::TextSystem::new(&FONTS, ("Inter", "JetBrains Mono")),
        );
        rt.poll = Some(poll);
        rt.frame(0.);
        rt.frame(0.05);
        let shown = |rt: &r::Runtime<State>, key: &str| {
            rt.elements()
                .into_iter()
                .any(|e| !e.exiting && e.key.as_deref() == Some(key))
        };
        press(&mut rt, "pn-card-ALF-15");
        rt.frame(1.);
        assert!(shown(&rt, "pn-sheet") && shown(&rt, "pn-slot-ALF-15"));
        rt.key(r::KeyEvent::from(r::Key::Escape));
        rt.frame(1.);
        assert!(!shown(&rt, "pn-sheet") && shown(&rt, "pn-card-ALF-15"));
        press(&mut rt, "pn-revisao");
        rt.frame(1.);
        assert!(
            shown(&rt, "pn-paleta-cp-row-ALF-18"),
            "revisao finds Revisão"
        );
        assert!(!shown(&rt, "pn-paleta-cp-row-ALF-16"));
        rt.key(r::KeyEvent::from(r::Key::Escape));
        rt.frame(1.);
        press(&mut rt, "pn-chegar");
        rt.frame(0.5);
        assert!(shown(&rt, "pn-aviso"));
        rt.frame(3.5);
        assert!(!shown(&rt, "pn-aviso"), "gone after 3.8 s");
        press(&mut rt, "pn-erro1");
        press(&mut rt, "pn-erro2");
        rt.frame(10.);
        assert!(shown(&rt, "pn-aviso-more"), "+1 erro, and it stays");
    }

    #[test]
    fn showcase_buttons_have_demo_actions() {
        let mut rt = r::Runtime::with_text(
            State {
                scene: Scene::Controls,
                ..State::default()
            },
            view,
            (900., 700.),
            r::Env::new(false, 1.),
            r::text::TextSystem::new(&FONTS, ("Inter", "JetBrains Mono")),
        );
        rt.frame(0.);
        for key in ["ctl-icon", "ctl-row"] {
            let rect = rt
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some(key))
                .unwrap()
                .rect;
            let (x, y) = (rect[0] + rect[2] / 2., rect[1] + rect[3] / 2.);
            let before = rt
                .elements()
                .into_iter()
                .filter_map(|e| e.text)
                .collect::<Vec<_>>();
            rt.pointer_move(x, y);
            rt.pointer_down(x, y);
            rt.frame(0.);
            rt.pointer_up(x, y);
            rt.frame(0.);
            let after = rt
                .elements()
                .into_iter()
                .filter_map(|e| e.text)
                .collect::<Vec<_>>();
            assert_ne!(before, after, "{key} must change visible text");
        }
    }
}
