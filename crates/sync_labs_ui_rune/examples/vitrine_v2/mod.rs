//! Theme candidate scenes. The existing showcase is the Rune shell; the screen uses its neutral
//! public API (the same exports as the facade) and receives all choices from application state.

pub(super) mod b;
pub(super) mod c;
pub(super) mod charts_media;
pub(super) mod d;
pub(super) mod data;
pub(super) mod feedback;
pub(super) mod forms;
pub(super) mod market;
pub(super) mod navigation;
pub(super) mod p2_new;

pub(super) fn controls_scene(s: &mut State, name: &str) {
    s.scene = Scene::ControlsV2;
    let setup = b::SCENES
        .iter()
        .find(|(scene, _)| *scene == name)
        .expect("declared controls scene")
        .1;
    setup(&mut s.v2_controls);
}

pub(super) fn composition_scene(s: &mut State, name: &str) {
    s.scene = Scene::CompositionV2;
    let setup = c::SCENES
        .iter()
        .find(|(scene, _)| *scene == name)
        .expect("declared composition scene")
        .1;
    setup(&mut s.v2_composition);
}

pub(super) fn existing_scene(s: &mut State, name: &str) {
    s.scene = Scene::ExistingV2;
    let setup = d::SCENES
        .iter()
        .find(|(scene, _)| *scene == name)
        .expect("declared P2 scene")
        .1;
    setup(&mut s.v2_existing);
}

pub(super) fn new_p2_scene(s: &mut State, section: p2_new::Section) {
    s.scene = Scene::NewP2V2;
    s.p2_new = p2_new::SampleState::default();
    s.p2_new.section = section;
}

pub(super) fn forms_scene(s: &mut State, section: forms::Section) {
    s.scene = Scene::FormsV2;
    s.forms = forms::SampleState::default();
    s.forms.section = section;
}

pub(super) fn grouped_combobox_scene(s: &mut State, mode: forms::GroupedScene) {
    s.scene = Scene::FormsV2;
    s.forms = forms::SampleState::grouped(mode);
}

use super::{Scene, State};
use sync_labs_ui_rune as ui;
use sync_labs_ui_tokens as tok;
use ui::icons::{Ic, IconCategory, IconRole, IconSize, IconState, role_for};
use ui::{Accent, Button, ColorTheme, Ctx, Node, Theme, col, icon, icons, row, text};

#[derive(Clone, Copy)]
pub(super) enum Section {
    Overview,
    Palette,
    Typography,
    Motion,
    Shape,
    Icons,
}

#[derive(Clone, Copy)]
pub(super) struct ThemeState {
    base: ColorTheme,
    accent: Accent,
    section: Section,
    expanded_sample: bool,
}

impl Default for ThemeState {
    fn default() -> Self {
        Self {
            base: ColorTheme::Standard,
            accent: Accent::Blue,
            section: Section::Overview,
            expanded_sample: false,
        }
    }
}

pub(super) fn theme_scene(s: &mut State, base: ColorTheme, accent: Accent, section: Section) {
    s.scene = Scene::ThemeV2;
    s.v2_theme = ThemeState {
        base,
        accent,
        section,
        expanded_sample: false,
    };
}

fn accent_name(a: Accent) -> &'static str {
    match a {
        Accent::Blue => "Azul",
        Accent::Indigo => "Índigo",
        Accent::Ember => "Brasa",
        Accent::Forest => "Floresta",
        Accent::SyncLabs => "Sync Labs",
    }
}

fn base_name(base: ColorTheme) -> &'static str {
    match base {
        ColorTheme::Standard => "Padrão",
        ColorTheme::SyncLabs => "Sync Labs",
        ColorTheme::StandardHighContrast => "Padrão, alto contraste",
        ColorTheme::SyncLabsHighContrast => "Sync Labs, alto contraste",
        ColorTheme::Preset(p) => match p {
            ui::Preset::Default => "Predefinido",
            ui::Preset::HighContrast => "Alto contraste",
            ui::Preset::ProtanDeutan => "Protanopia e deuteranopia",
            ui::Preset::ProtanDeutanHighContrast => "Protanopia e deuteranopia, alto contraste",
            ui::Preset::Tritan => "Tritanopia",
            ui::Preset::TritanHighContrast => "Tritanopia, alto contraste",
            ui::Preset::Dimmed => "Esmaecido",
            ui::Preset::DimmedHighContrast => "Esmaecido, alto contraste",
        },
    }
}

fn label(value: impl Into<String>, style: tok::Text, t: &Theme) -> Node {
    text(value).style(style).color(t.tone().text).wrap()
}

fn section(title: &str, t: &Theme) -> Node {
    label(title, tok::TYPE.section, t).role(ui::Role::Heading)
}

fn hex(tok::Rgba(r, g, b, a): tok::Rgba) -> String {
    format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
}

fn swatches(t: &Theme, roles: &[&str]) -> Node {
    row()
        .w_full()
        .wrap_children()
        .gap(tok::SPACE.s)
        .children(roles.iter().map(|name| {
            let c = t.tone().role(name).expect("theme colour role");
            col()
                .w(138.)
                .gap(tok::SPACE.xs)
                .child(
                    col()
                        .key(format!("theme-color-{name}"))
                        .w_full()
                        .h(tok::SIZE.round_button)
                        .radius(tok::RADIUS.control)
                        .fill(c)
                        .border(1., t.tone().sep)
                        .decorative(),
                )
                .child(label(format!("{name} · {}", hex(c)), tok::TYPE.caption, t))
        }))
}

fn accents(t: &Theme) -> Node {
    row()
        .w_full()
        .wrap_children()
        .gap(tok::SPACE.s)
        .children(Accent::ALL.into_iter().map(|a| {
            let tone = t.with_accent(a).tone();
            let selected = a == t.accent();
            col()
                .w(138.)
                .gap(tok::SPACE.xs)
                .key(format!("theme-accent-sample-{}", a.key()))
                .child(
                    col()
                        .w_full()
                        .h(tok::SIZE.round_button)
                        .center()
                        .radius(tok::RADIUS.control)
                        .fill(tone.accent)
                        .child(
                            text("Aa")
                                .style(tok::TYPE.ui_strong)
                                .color(tone.on_accent)
                                .decorative(),
                        ),
                )
                .child(label(
                    format!(
                        "{}{}",
                        accent_name(a),
                        if selected { " · atual" } else { "" }
                    ),
                    tok::TYPE.ui_strong,
                    t,
                ))
                .child(
                    text("Texto em destaque")
                        .style(tok::TYPE.caption)
                        .color(tone.accent_text)
                        .wrap(),
                )
        }))
}

fn typography(t: &Theme) -> Node {
    let ty = tok::TYPE;
    col()
        .gap(tok::SPACE.s)
        .child(section("Inter · tipografia e números", t))
        .children(
            [
                ("Large title", ty.large_title),
                ("Número 0123456789", ty.number),
                ("Sheet title", ty.sheet_title),
                ("Dialog title", ty.dialog_title),
                ("Clock 12:34", ty.clock_l),
                ("Section", ty.section),
                ("Palette input", ty.palette_input),
                ("Project", ty.project),
                ("Headline", ty.headline),
                (
                    "Body · texto longo para leitura em largura pequena",
                    ty.body,
                ),
                ("Body emphasis", ty.body_emph),
                ("Body strong", ty.body_strong),
                ("UI", ty.ui),
                ("UI strong", ty.ui_strong),
                ("Callout", ty.callout),
                ("Callout strong", ty.callout_strong),
                ("Clock 09:08", ty.clock),
                ("Caption", ty.caption),
                ("Caption strong", ty.caption_strong),
                ("Badge", ty.badge),
            ]
            .into_iter()
            .map(|(name, style)| {
                label(
                    format!("{name} · {} / {}", style.size, style.weight),
                    style,
                    t,
                )
            }),
        )
}

fn motion(s: &ThemeState, ctx: &Ctx, t: &Theme) -> Node {
    let reduced = ctx.reduced_motion;
    let mut sample = col()
        .key("theme-motion-sample")
        .w(if s.expanded_sample { 220. } else { 104. })
        .h(tok::SIZE.round_button)
        .fill(t.tone().accent)
        .radius(tok::RADIUS.control)
        .decorative();
    if !reduced {
        sample = sample.animate(tok::SPRING.slide);
    }
    let loops = tok::LOOP;
    col()
        .gap(tok::SPACE.s)
        .child(section("Molas e movimento", t))
        .child(
            label(
                if reduced {
                    "Movimento reduzido · imediato"
                } else {
                    "Movimento contido · sem quique"
                },
                tok::TYPE.body,
                t,
            )
            .key("theme-motion-policy")
            .role(ui::Role::Status),
        )
        .child(
            Button::row("theme-motion-toggle", "Alterar largura da amostra")
                .on_press(|s: &mut State, tx| {
                    s.v2_theme.expanded_sample = !s.v2_theme.expanded_sample;
                    tx.animated();
                })
                .build(t)
                .value(if s.expanded_sample { "220" } else { "104" }),
        )
        .child(sample)
        .child(
            row()
                .align(ui::Align::Center)
                .gap(tok::SPACE.s)
                .child(ui::live_dot("theme-motion-dot", t.tone().live, !reduced))
                .child(label("Indicador de atividade", tok::TYPE.body, t)),
        )
        .child(ui::live_strip_with_motion(
            t,
            "theme-motion-strip",
            t.tone().accent,
            reduced,
        ))
        .children(
            [
                ("Press", tok::SPRING.press),
                ("Pop", tok::SPRING.pop),
                ("Toggle", tok::SPRING.toggle),
                ("Slide", tok::SPRING.slide),
                ("Glide", tok::SPRING.glide),
                ("Sheet", tok::SPRING.sheet),
                ("Banner", tok::SPRING.banner),
                ("Fill", tok::SPRING.fill),
            ]
            .into_iter()
            .map(|(name, spring)| {
                label(
                    format!("{name}: {:.2} s, bounce {}", spring.duration, spring.bounce),
                    tok::TYPE.caption,
                    t,
                )
            }),
        )
        .child(label(
            format!(
                "Tween count / ring: {} / {} s · Shimmer / pulse / flow: {} / {} / {} s",
                tok::TWEEN.count,
                tok::TWEEN.ring,
                loops.shimmer.period,
                loops.pulse.period,
                loops.flow.period
            ),
            tok::TYPE.caption,
            t,
        ))
}

fn shape(t: &Theme) -> Node {
    let r = tok::RADIUS;
    let cards = if t.dark() {
        tok::SHADOW.card.dark
    } else {
        tok::SHADOW.card.light
    };
    col()
        .gap(tok::SPACE.m)
        .child(section("Forma, dimensões e espaço", t))
        .child(
            row().w_full().wrap_children().gap(tok::SPACE.m).children(
                [
                    ("Check", r.check),
                    ("Control", r.control),
                    ("Row", r.row),
                    ("Field", r.field),
                    ("Card", r.card),
                    ("Menu", r.menu),
                    ("Tile", r.tile),
                    ("Group", r.group),
                    ("Sheet", r.sheet),
                    ("Column", r.column),
                    ("Dialog", r.dialog),
                    ("Chart", r.chart),
                    ("Pill", r.pill),
                ]
                .into_iter()
                .map(|(name, radius)| {
                    col()
                        .w(112.)
                        .h(56.)
                        .center()
                        .fill(t.tone().fill)
                        .radius(radius)
                        .child(label(format!("{name} {radius}"), tok::TYPE.caption, t))
                }),
            ),
        )
        .child(
            col()
                .w_full()
                .pad(tok::SPACE.l)
                .fill(t.tone().card)
                .radius(r.card)
                .shadow(t, &cards)
                .child(label("Cartão · sombra e raio oficiais", tok::TYPE.body, t)),
        )
        .child(label(
            format!(
                "Botão {} pt · CheckBox {} visual · Switch {} × {} · Espaçamento {} / {} / {}",
                tok::SIZE.round_button,
                tok::SIZE.check_box,
                tok::SIZE.switch[0],
                tok::SIZE.switch[1],
                tok::SPACE.s,
                tok::SPACE.m,
                tok::SPACE.l
            ),
            tok::TYPE.body,
            t,
        ))
}

fn glyphs(t: &Theme) -> Node {
    col()
        .gap(tok::SPACE.s)
        .child(section("Ícones · traço leve", t))
        .child(
            row().w_full().wrap_children().gap(tok::SPACE.m).children(
                [
                    &icons::HOJE,
                    &icons::TAREFAS,
                    &icons::PROJETOS,
                    &icons::AGENTES,
                    &icons::ROTINAS,
                    &icons::BUSCAR,
                    &icons::AJUSTES,
                    &icons::BARRA_LATERAL,
                    &icons::MAIS,
                    &icons::VISTO,
                ]
                .into_iter()
                .map(|glyph| {
                    col()
                        .w(138.)
                        .gap(tok::SPACE.s)
                        .child(row().gap(tok::SPACE.xs).align(ui::Align::Center).children(
                            [16., 24., 32.].into_iter().map(|size| {
                                icon(glyph, size).color(t.tone().accent_text).decorative()
                            }),
                        ))
                        .child(label(glyph.name(), tok::TYPE.caption, t))
                }),
            ),
        )
}

fn category_name(c: IconCategory) -> &'static str {
    match c {
        IconCategory::Chart => "Gráficos",
        IconCategory::General => "Geral",
        IconCategory::Docking => "Painéis",
        IconCategory::Drawing => "Desenho",
        IconCategory::Trading => "Trading",
        _ => c.key(),
    }
}

/// The catalogue sheet: token sizes, the four states and every icon by category.
fn catalogue(t: &Theme) -> Node {
    let tone = t.tone();
    let caption = |s: String| label(s, tok::TYPE.caption, t);
    let sizes =
        row()
            .gap(tok::SPACE.l)
            .align(ui::Align::Center)
            .children(IconSize::ALL.into_iter().map(|size| {
                row()
                    .gap(tok::SPACE.xs)
                    .align(ui::Align::Center)
                    .child(
                        Node::icon(Ic::Candles, size)
                            .color(IconRole::Text.color(tone))
                            .decorative(),
                    )
                    .child(caption(format!("{size:?} {}", size.px())))
            }));
    let states = row()
        .gap(tok::SPACE.l)
        .children(IconState::ALL.into_iter().map(|state| {
            row()
                .gap(tok::SPACE.xs)
                .align(ui::Align::Center)
                .children(
                    [Ic::Pointer, Ic::TrendLine, Ic::FibRetracement, Ic::Magnet].map(|ic| {
                        Node::icon(ic, IconSize::Lg)
                            .color(role_for(state, IconRole::Text2).color(tone))
                            .key(format!("ic-state-{state:?}-{}", ic.name()))
                            .decorative()
                    }),
                )
                .child(caption(format!("{state:?}")))
        }));
    let mut sheet = col()
        .gap(tok::SPACE.s)
        .child(section("Ícones · tamanhos e estados", t))
        .child(row().gap(tok::SPACE.x4).child(sizes).child(states));
    for category in IconCategory::ALL {
        sheet = sheet.child(section(category_name(category), t)).child(
            row().w_full().wrap_children().gap(tok::SPACE.xs).children(
                Ic::ALL
                    .into_iter()
                    .filter(|ic| ic.category() == category)
                    .map(|ic| {
                        row()
                            .w(112.)
                            .gap(tok::SPACE.xs)
                            .align(ui::Align::Center)
                            .child(
                                Node::icon(ic, IconSize::Md)
                                    .color(IconRole::Text2.color(tone))
                                    .decorative(),
                            )
                            .child(
                                Node::icon(ic, IconSize::Xl)
                                    .color(IconRole::Text.color(tone))
                                    .key(format!("ic-{}", ic.name()))
                                    .label(ic.label()),
                            )
                            .child(caption(ic.name().into()).truncate())
                    }),
            ),
        );
    }
    sheet.child(glyphs(t))
}

pub(super) fn view(s: &State, ctx: &Ctx) -> Node {
    let chosen = s.v2_theme;
    let t = Theme::new(ctx.system_dark, chosen.accent).with_color_theme(chosen.base);
    let controls = col()
        .gap(tok::SPACE.s)
        .child(
            Button::row(
                "theme-base",
                format!("Tema base: {}", base_name(chosen.base)),
            )
            .on_press(|s: &mut State, _| {
                // Cycle every base: the own bases and their high-contrast forms, then the presets.
                let all = ColorTheme::ALL;
                let i = all.iter().position(|b| *b == s.v2_theme.base).unwrap_or(0);
                s.v2_theme.base = all[(i + 1) % all.len()];
            })
            .build(&t)
            .value(chosen.base.key()),
        )
        .child(
            Button::row(
                "theme-accent",
                format!("Próximo destaque: {}", accent_name(chosen.accent)),
            )
            .on_press(|s: &mut State, _| {
                let i = s.v2_theme.accent as usize;
                s.v2_theme.accent = Accent::ALL[(i + 1) % Accent::ALL.len()];
            })
            .build(&t)
            .value(chosen.accent.key()),
        );
    let palette = || {
        col()
            .gap(tok::SPACE.m)
            .child(section("Papéis de cor", &t))
            .child(swatches(
                &t,
                &[
                    "page",
                    "side",
                    "tile",
                    "card",
                    "menu",
                    "glass",
                    "sep",
                    "fill",
                    "text",
                    "text2",
                    "green_text",
                    "red_text",
                    "toast_bg",
                    "toast_fg",
                    "toast_link",
                    "live",
                    "orange",
                    "red",
                    "purple",
                    "gray",
                    "switch_off",
                    "on_accent",
                    "on_status",
                    "sheet",
                    "bar",
                    "fill2",
                    "selected",
                    "thumb",
                    "scrim",
                    "scrim_dialog",
                ],
            ))
            .child(section("Cinco destaques independentes", &t))
            .child(accents(&t))
    };
    let content = match chosen.section {
        Section::Overview => col()
            .gap(tok::SPACE.m)
            .child(section("Paleta e destaques", &t))
            .child(swatches(
                &t,
                &["page", "side", "card", "text", "text2", "live"],
            ))
            .child(accents(&t))
            .child(typography(&t))
            .child(motion(&chosen, ctx, &t))
            .child(shape(&t))
            .child(glyphs(&t)),
        Section::Palette => palette(),
        Section::Typography => typography(&t),
        Section::Motion => motion(&chosen, ctx, &t),
        Section::Shape => shape(&t),
        Section::Icons => catalogue(&t),
    };
    col().w_full().h_full().fill(t.tone().page).child(
        col()
            .w_full()
            .h_full()
            .scroll_y()
            .pad(tok::SPACE.m)
            .gap(tok::SPACE.m)
            .child(
                label("Theme 2.0 · candidato", tok::TYPE.large_title, &t).role(ui::Role::Heading),
            )
            .child(
                label(
                    format!(
                        "{} · {} · {}",
                        base_name(chosen.base),
                        if t.dark() { "Escuro" } else { "Claro" },
                        accent_name(chosen.accent)
                    ),
                    tok::TYPE.body,
                    &t,
                )
                .key("theme-current")
                .role(ui::Role::Status),
            )
            .child(controls)
            .child(content),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use ui::testing::{Harness, Key};

    fn harness(base: ColorTheme, accent: Accent, section: Section, dark: bool) -> Harness<State> {
        let mut state = State::default();
        theme_scene(&mut state, base, accent, section);
        Harness::new(state, view, (360., 800.), dark)
    }

    #[test]
    fn v2_theme_scene_resolves_every_combination_and_keeps_controls_in_narrow_view() {
        for t in Theme::ALL {
            let h = harness(t.color_theme(), t.accent(), Section::Overview, t.dark());
            let current = h.find("theme-current").unwrap();
            assert!(current.text.contains(base_name(t.color_theme())));
            assert!(current.text.contains(accent_name(t.accent())));
            assert!(
                current
                    .text
                    .contains(if t.dark() { "Escuro" } else { "Claro" })
            );
            for key in ["theme-base", "theme-accent"] {
                let e = h.find(key).unwrap();
                assert_eq!(e.role, "button");
                assert!(e.rect.w >= 24. && e.rect.h >= 24.);
                assert!(e.rect.x >= 0. && e.rect.x + e.rect.w <= 360.5);
            }
            for accent in Accent::ALL {
                let key = format!("theme-accent-sample-{}", accent.key());
                let rect = h.find(&key).unwrap().rect;
                assert!(rect.x >= 0. && rect.x + rect.w <= 360.5, "{key}: {rect:?}");
            }
        }
    }

    #[test]
    fn v2_theme_scene_keyboard_updates_only_one_axis() {
        let mut h = harness(ColorTheme::Standard, Accent::Blue, Section::Overview, false);
        h.key(Key::Tab);
        h.frame(0.);
        assert!(h.find("theme-base").unwrap().focus_visible);
        h.key(Key::Enter);
        h.frame(0.);
        assert_eq!(h.state().v2_theme.base, ColorTheme::SyncLabs);
        assert_eq!(h.state().v2_theme.accent, Accent::Blue);
        h.key(Key::Tab);
        h.frame(0.);
        assert!(h.find("theme-accent").unwrap().focus_visible);
        h.key(Key::Space);
        h.frame(0.);
        assert_eq!(h.state().v2_theme.accent, Accent::Indigo);
        assert_eq!(h.state().v2_theme.base, ColorTheme::SyncLabs);
    }

    #[test]
    fn v2_theme_motion_sample_is_immediate_and_no_loops_when_reduced() {
        let mut h = harness(ColorTheme::SyncLabs, Accent::Forest, Section::Motion, true);
        h.reduced_motion(true);
        h.frame(0.);
        assert!(
            h.find("theme-motion-policy")
                .unwrap()
                .text
                .contains("imediato")
        );
        h.press("theme-motion-toggle");
        h.frame(0.);
        let sample = h.find("theme-motion-sample").unwrap();
        assert!((sample.rect.w - 220.).abs() <= 0.5);
        assert!(!sample.moving);
        assert!(h.find("theme-motion-dot-ring").is_none());
        assert!(h.find("theme-motion-strip-sweep").is_none());
        let strip = h
            .find("theme-motion-strip-static")
            .expect("active reduced strip");
        assert!(!strip.moving);
        assert!((strip.rect.w - h.find("theme-motion-strip").unwrap().rect.w).abs() <= 0.5);
    }
}
