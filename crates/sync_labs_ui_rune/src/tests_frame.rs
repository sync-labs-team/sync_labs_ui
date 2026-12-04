//! L9: Sidebar (R4 option 3 "Trilho de ícones" + option 2 "Grupos destacados"),
//! TopBar (R4 option 1 "Barra de vidro") and FitGrid (R4 option 2 "Última linha preenchida").
use super::*;
use crate::testing::{Harness, Key};
use rune as r;
use sync_labs_ui_core::fit::{auto_fit, last_row};
use sync_labs_ui_tokens as tok;

fn eq(a: f32, b: f32) {
    assert!((a - b).abs() <= 0.5, "{a} != {b}")
}
fn theme(cx: &Ctx) -> Theme {
    Theme::new(cx.system_dark, Accent::Blue)
}
fn ceq(got: r::Color, want: tok::Rgba, what: &str) {
    let w = crate::theme::colour(want);
    let close = [(got.r, w.r), (got.g, w.g), (got.b, w.b), (got.a, w.a)]
        .iter()
        .all(|(a, b)| (a - b).abs() <= 0.002);
    assert!(close, "{what}: {got:?} != {w:?}");
}
fn tone(dark: bool) -> &'static Tone {
    Theme::new(dark, Accent::Blue).tone()
}
fn rect<S>(h: &Harness<S>, key: &str) -> Rect {
    h.find(key).unwrap_or_else(|| panic!("missing {key}")).rect
}
fn style(h: &Harness<impl Sized>, key: &str) -> r::ResolvedTextStyle {
    h.inspect(key).unwrap().text_style.unwrap()
}
fn font(st: &r::ResolvedTextStyle, size: f32, weight: f32, line: f32) {
    eq(st.size, size);
    eq(st.weight, weight);
    eq(st.line_height, line);
}
/// Keys land on the next frame, as in the other shell tests.
fn hit<S>(h: &mut Harness<S>, k: Key) {
    h.key(k);
    h.frame(0.01);
}
fn tab<S>(h: &mut Harness<S>) {
    hit(h, Key::Tab)
}

// ---------------------------------------------------------------- Sidebar

struct Nav {
    page: usize,
    open: bool,
    grouped: bool,
    picks: u32,
}
impl Default for Nav {
    fn default() -> Self {
        Nav {
            page: 0,
            open: true,
            grouped: false,
            picks: 0,
        }
    }
}
fn pick(i: usize) -> impl Fn(&mut Nav, &mut Tx<'_>) + 'static {
    move |s, _| {
        s.page = i;
        s.picks += 1;
    }
}
fn nav_view(s: &Nav, cx: &Ctx) -> Node {
    let t = theme(cx);
    let q = t.tone();
    let line = |key: &str, label: &str, i: &'static Icon, n: usize| {
        SidebarRow::new(key, label)
            .icon(i)
            .selected(s.page == n)
            .on_select(pick(n))
    };
    let mut sb = Sidebar::new(s.open);
    if s.grouped {
        sb = sb.grouped();
    }
    let sb = sb
        .label("Navegação de exemplo")
        .header(col().key("hd").child(text("Org Alfa").color(q.text)))
        .footer(col().key("ft").child(text("Você").color(q.text)))
        .row(line("sb-hoje", "Hoje", &icons::HOJE, 0).count(4))
        .row(line("sb-tarefas", "Tarefas", &icons::TAREFAS, 1).count(12))
        .row(line("sb-rotinas", "Rotinas", &icons::ROTINAS, 2))
        .section(
            SidebarSection::new("sb-orgs", "Organizações")
                .count(2)
                .row(line("sb-alfa", "Org Alfa", &icons::PROJETOS, 3).count(8)),
        );
    row().w_full().h_full().child(sb.build(&t)).child(
        col().key("main").grow(1.).h_full().child(
            Button::icon("toggle", &icons::BARRA_LATERAL, "Barra lateral")
                .expanded(s.open)
                .controls("sidebar")
                .build(&t),
        ),
    )
}

#[test]
fn v2_sidebar_instances_have_distinct_keys_and_accessible_route_count() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = theme(cx);
            row()
                .child(
                    Sidebar::new(true)
                        .key("nav-one")
                        .label("Primeira navegação")
                        .row(
                            SidebarRow::new("route-one", "Hoje")
                                .count(4)
                                .selected(true)
                                .on_select(|_: &mut (), _| {}),
                        )
                        .build(&t),
                )
                .child(
                    Sidebar::new(true)
                        .key("nav-two")
                        .label("Segunda navegação")
                        .row(
                            SidebarRow::new("route-two", "Projetos")
                                .count(9)
                                .on_select(|_: &mut (), _| {}),
                        )
                        .build(&t),
                )
        },
        (600., 500.),
        false,
    );
    assert!(h.find("nav-one-inner").is_some() && h.find("nav-two-inner").is_some());
    assert_eq!(h.a11y("route-one").unwrap()["value"], "4");
    assert_eq!(h.a11y("route-two").unwrap()["value"], "9");
    assert_eq!(h.a11y("route-one").unwrap()["current"], "page");
    assert!(h.a11y("route-two").unwrap().get("current").is_none());
}

#[test]
fn v2_top_bar_c6_uses_opaque_paint_when_transparency_is_reduced() {
    for dark in [false, true] {
        let mut h = Harness::new(
            (),
            |_, cx| {
                col().w_full().h_full().child(
                    TopBar::new("v2-bar", "Projetos")
                        .reduced_transparency(cx.reduced_transparency)
                        .build(&theme(cx)),
                )
            },
            (360., 200.),
            dark,
        );
        let q = Theme::new(dark, Accent::Blue).tone();
        ceq(h.inspect("v2-bar").unwrap().fill, q.side, "regular bar");
        eq(h.inspect("v2-bar").unwrap().rect[3], tok::SIZE.top_bar);
        h.reduced_transparency(true);
        h.frame(0.);
        let el = h.inspect("v2-bar").unwrap();
        ceq(el.fill, q.side, "C6 bar");
        eq(el.backdrop_blur, 0.);
        eq(el.rect[3], tok::SIZE.top_bar);
    }
}

#[test]
fn v2_fit_grid_explicit_narrow_width_is_not_overflowing() {
    let h = Harness::new(
        (),
        |_, _| {
            FitGrid::new("narrow-grid", 240., 12.)
                .available_width(120.)
                .cells((0..3).map(|i| col().key(format!("item-{i}")).h(40.)))
                .build()
        },
        (120., 300.),
        false,
    );
    for i in 0..3 {
        let r = rect(&h, &format!("item-{i}"));
        eq(r.w, 120.);
        assert!(r.x + r.w <= 120.5);
    }
}
fn nav(state: Nav, size: (f32, f32), dark: bool) -> Harness<Nav> {
    Harness::new(state, nav_view, size, dark)
}

#[test]
fn sidebar_rows_select_and_count() {
    let mut h = nav(Nav::default(), (1280., 800.), false);
    let q = tone(false);

    let sb = h.inspect("sidebar").unwrap();
    assert_eq!(sb.role, "navigation");
    assert_eq!(sb.label.as_deref(), Some("Navegação de exemplo"));
    let r = rect(&h, "sidebar");
    eq(r.x, 0.);
    eq(r.y, 0.);
    eq(r.w, 236.);
    eq(r.h, 800.);
    ceq(sb.fill, q.side, "sidebar fill");

    // Current row: selected fill, 3 pt accent stripe on the leading edge that takes room.
    let hoje = h.inspect("sb-hoje").unwrap();
    assert_eq!(hoje.role, "button");
    assert_eq!(hoje.label.as_deref(), Some("Hoje"));
    let rh = rect(&h, "sb-hoje");
    eq(rh.x, 10.);
    eq(rh.w, 216.);
    eq(rh.h, 37.);
    eq(hoje.radius, tok::RADIUS.row);
    ceq(hoje.fill, q.selected, "current fill");
    ceq(hoje.border_color.expect("stripe"), q.accent, "stripe");
    eq(rect(&h, "sb-hoje-icon").x, 10. + 3. + 8.);
    ceq(
        h.inspect("sb-hoje-icon")
            .unwrap()
            .text_color
            .expect("icon ink"),
        q.accent_text,
        "current icon",
    );
    let label = h.find("sb-hoje-label").unwrap();
    assert_eq!(label.text, "Hoje");
    let st = style(&h, "sb-hoje-label");
    font(&st, 14., 600., 21.);
    ceq(
        h.inspect("sb-hoje-label").unwrap().text_color.unwrap(),
        q.text,
        "label",
    );
    let count = h.find("sb-hoje-count").unwrap();
    assert_eq!(count.text, "4");
    let st = style(&h, "sb-hoje-count");
    font(&st, 12., 600., 21.);
    ceq(
        h.inspect("sb-hoje-count").unwrap().text_color.unwrap(),
        q.text2,
        "count",
    );
    eq(count.rect.x + count.rect.w, 10. + 216. - 8.);

    // Other rows: no fill, no stripe, touching (no gap).
    let tarefas = h.inspect("sb-tarefas").unwrap();
    assert_eq!(tarefas.fill.a, 0.);
    assert!(tarefas.border_color.is_none());
    let rt = rect(&h, "sb-tarefas");
    eq(rt.h, 37.);
    eq(rt.y, rh.y + 37.);
    eq(rect(&h, "sb-tarefas-icon").x, 10. + 8.);
    eq(style(&h, "sb-tarefas-label").weight, 400.);
    assert_eq!(h.find("sb-tarefas-count").unwrap().text, "12");
    eq(style(&h, "sb-tarefas-count").weight, 400.);
    assert!(h.find("sb-rotinas-count").is_none());

    // Section title: 14 above, 8 in, callout 600 on the body line, text2.
    let title = h.inspect("sb-orgs-title").unwrap();
    assert_eq!(title.role, "heading");
    assert_eq!(title.label.as_deref(), Some("Organizações"));
    eq(
        rect(&h, "sb-orgs-title").y,
        rect(&h, "sb-rotinas").y + 37. + 14.,
    );
    let st = style(&h, "sb-orgs-title-text");
    font(&st, 12., 600., 21.);
    ceq(
        h.inspect("sb-orgs-title-text").unwrap().text_color.unwrap(),
        q.text2,
        "section title",
    );
    eq(rect(&h, "sb-orgs-title-text").x, 10. + 8.);
    assert_eq!(h.find("sb-orgs-count").unwrap().text, "2");

    // Header 10 + 4 in; footer at the foot, 10 from the bottom.
    let hd = rect(&h, "hd");
    eq(hd.x, 14.);
    eq(hd.y, 14.);
    let ft = rect(&h, "sidebar-footer");
    eq(ft.y + ft.h, 800. - 10.);

    // Pointer.
    h.press("sb-tarefas");
    assert_eq!((h.state().page, h.state().picks), (1, 1));
    h.frame(0.);
    ceq(
        h.inspect("sb-tarefas").unwrap().fill,
        q.selected,
        "picked fill",
    );

    // Keyboard (a click focuses the row, so start fresh): every row is a Tab stop; Return and
    // Space pick.
    let mut h = nav(Nav::default(), (1280., 800.), false);
    tab(&mut h);
    assert!(h.find("sb-hoje").unwrap().focus_visible, "Tab 1");
    tab(&mut h);
    assert!(h.find("sb-tarefas").unwrap().focus_visible, "Tab 2");
    tab(&mut h);
    assert!(h.find("sb-rotinas").unwrap().focus_visible, "Tab 3");
    hit(&mut h, Key::Enter);
    assert_eq!((h.state().page, h.state().picks), (2, 1));
    hit(&mut h, Key::Space);
    assert_eq!(h.state().picks, 2);
    assert!(h.inspect("sb-rotinas").unwrap().item_selected);

    // Dark.
    let h = nav(Nav::default(), (1280., 800.), true);
    let q = tone(true);
    ceq(h.inspect("sidebar").unwrap().fill, q.side, "dark side");
    ceq(
        h.inspect("sb-hoje").unwrap().fill,
        q.selected,
        "dark current",
    );
}

#[test]
fn sidebar_collapses_on_glide() {
    let mut h = nav(Nav::default(), (1280., 800.), false);
    h.update(|s, _| s.open = false);
    h.frame(0.);
    h.frame(0.05);
    let w = rect(&h, "sidebar").w;
    assert!(w > 48. + 1. && w < 236. - 1., "mid glide: {w}");
    // As `display:none` in the HTML: no label or header fading over the rail while it glides.
    for gone in ["sb-hoje-label", "sb-tarefas-count", "sidebar-header"] {
        assert!(
            !h.all().iter().any(|e| e.key == gone),
            "{gone} still drawn mid glide"
        );
    }
    h.frame(1.);
    eq(rect(&h, "sidebar").w, 48.);

    // Rail: icons only, 32 rows centred in 48, still buttons on the Tab order.
    let t = rect(&h, "sb-tarefas");
    eq(t.w, 32.);
    eq(t.h, 32.);
    eq(t.x, 8.);
    let i = rect(&h, "sb-tarefas-icon");
    eq(i.x + i.w / 2., 24.);
    for gone in [
        "sb-hoje-label",
        "sb-hoje-count",
        "sidebar-header",
        "sidebar-footer",
        "sb-orgs-title",
    ] {
        assert!(h.find(gone).is_none(), "{gone} hidden on the rail");
    }
    let hoje = h.find("sb-hoje").unwrap();
    assert_eq!(
        (hoje.role.as_str(), hoje.label.as_str()),
        ("button", "Hoje")
    );
    tab(&mut h);
    assert!(h.find("sb-hoje").unwrap().focus_visible);
    hit(&mut h, Key::Enter);
    assert_eq!(h.state().picks, 1);

    // Reopen.
    h.update(|s, _| s.open = true);
    h.frame(0.);
    h.frame(0.05);
    let w = rect(&h, "sidebar").w;
    assert!(w > 48. && w < 236., "mid reopen: {w}");
    let o = h.find("sb-hoje-label").expect("label back at once").opacity;
    assert!(
        (o - 1.).abs() <= 0.01,
        "label whole while the column widens: {o}"
    );
    h.frame(1.);
    eq(rect(&h, "sidebar").w, 236.);
    assert!(h.find("sb-hoje-label").is_some());

    // Reduced motion: the end on the first frame.
    let mut h = nav(Nav::default(), (1280., 800.), false);
    h.reduced_motion(true);
    h.update(|s, _| s.open = false);
    h.frame(0.);
    eq(rect(&h, "sidebar").w, 48.);
}

#[test]
fn sidebar_takes_full_height() {
    for (w, hh) in [(1280., 800.), (1920., 1080.)] {
        let h = nav(Nav::default(), (w, hh), false);
        let r = rect(&h, "sidebar");
        eq(r.x, 0.);
        eq(r.y, 0.);
        eq(r.w, 236.);
        eq(r.h, hh);
        let ft = rect(&h, "sidebar-footer");
        eq(ft.y + ft.h, hh - 10.);
        let m = rect(&h, "main");
        eq(m.x, 236.);
        eq(m.w, w - 236.);
    }
    let mut h = nav(Nav::default(), (1920., 1080.), false);
    h.update(|s, _| s.open = false);
    h.frame(0.);
    h.frame(1.);
    let r = rect(&h, "sidebar");
    eq(r.h, 1080.);
    eq(r.w, 48.);
}

#[test]
fn sidebar_groups_variant_rings_current_and_separates_sections() {
    let grouped = || Nav {
        grouped: true,
        ..Nav::default()
    };
    let mut h = nav(grouped(), (1280., 800.), false);
    let q = tone(false);
    let hoje = h.inspect("sb-hoje").unwrap();
    ceq(hoje.fill, q.card, "grouped current fill");
    ceq(hoje.border_color.expect("ring"), q.accent, "grouped ring");
    let rh = rect(&h, "sb-hoje");
    eq(rh.h, 41.);
    eq(rect(&h, "sb-hoje-icon").x, 10. + 2. + 8.);
    let rt = rect(&h, "sb-tarefas");
    eq(rt.h, 37.);
    eq(rt.y, rh.y + 41.);
    assert_eq!(h.inspect("sb-tarefas").unwrap().fill.a, 0.);

    let title = h.inspect("sb-orgs-title").unwrap();
    ceq(title.border_color.expect("rule"), q.sep, "section rule");
    eq(
        rect(&h, "sb-orgs-title-text").y,
        rect(&h, "sb-orgs-title").y + 1. + 8.,
    );

    // Closes to zero and leaves the Tab order.
    h.update(|s, _| s.open = false);
    h.frame(0.);
    h.frame(0.05);
    let w = rect(&h, "sidebar").w;
    assert!(w > 0. && w < 236., "mid glide: {w}");
    h.frame(1.);
    eq(rect(&h, "sidebar").w, 0.);
    assert!(h.inspect("sb-hoje").unwrap().inert);
    for _ in 0..3 {
        tab(&mut h);
        assert!(
            !h.all()
                .iter()
                .any(|e| e.key.starts_with("sb-") && e.focused),
            "closed sidebar takes focus"
        );
    }

    let mut h = nav(grouped(), (1280., 800.), false);
    h.reduced_motion(true);
    h.update(|s, _| s.open = false);
    h.frame(0.);
    eq(rect(&h, "sidebar").w, 0.);
}

/// Both states, as `aria-expanded` on the accepted HTML's `#sidebar-toggle`.
#[test]
fn sidebar_toggle_exposes_expanded_state() {
    let mut h = nav(Nav::default(), (1280., 800.), false);
    let n = h.a11y("toggle").unwrap();
    assert!(a11y_has(&n, "expanded"), "open: {n}");
    assert_eq!(n["controls"][0], "sidebar", "{n}");
    h.update(|s, _| s.open = false);
    h.frame(1.);
    let n = h.a11y("toggle").unwrap();
    assert!(a11y_has(&n, "collapsed"), "closed: {n}");
    assert!(!a11y_has(&n, "expanded"), "closed: {n}");
}
fn a11y_has(n: &serde_json::Value, st: &str) -> bool {
    n["states"]
        .as_array()
        .is_some_and(|a| a.iter().any(|x| x == st))
}
fn in_tree(h: &Harness<Nav>, key: &str) -> bool {
    h.a11y(key).is_some()
}

/// The HTML `inert` takes the closed grouped sidebar out of the accessibility tree.
#[test]
fn closed_grouped_sidebar_leaves_the_accessibility_tree() {
    let mut h = nav(
        Nav {
            grouped: true,
            ..Nav::default()
        },
        (1280., 800.),
        false,
    );
    for k in ["sidebar", "sb-hoje", "sb-alfa"] {
        assert!(in_tree(&h, k), "{k} present while open");
    }
    h.update(|s, _| s.open = false);
    h.frame(1.);
    for k in ["sidebar", "sb-hoje", "sb-alfa"] {
        assert!(!in_tree(&h, k), "{k} still in the tree when closed");
    }
    h.update(|s, _| s.open = true);
    h.frame(1.);
    assert!(in_tree(&h, "sb-hoje"), "back when reopened");
}

fn extras_view(_: &(), cx: &Ctx) -> Node {
    let t = theme(cx);
    Sidebar::new(true)
        .section(
            SidebarSection::new("sx", "Um título de seção muito, muito comprido para caber").row(
                SidebarRow::new("sx-av", "Org com avatar").avatar(
                    Avatar::new("p1", "Ana", AvatarKind::Person, 20.)
                        .label("Foto da Ana")
                        .build(&t),
                ),
            ),
        )
        .build(&t)
}

#[test]
fn sidebar_row_avatar_replaces_the_icon() {
    let h = Harness::new((), extras_view, (1280., 800.), false);
    let a = h
        .all()
        .into_iter()
        .find(|e| e.role == "img" && e.label == "Foto da Ana")
        .expect("avatar drawn inside the row");
    let row = rect(&h, "sx-av");
    assert!(a.rect.x >= row.x && a.rect.x + a.rect.w <= row.x + row.w);
}

#[test]
fn sidebar_section_title_truncates_inside_its_row() {
    let h = Harness::new((), extras_view, (1280., 800.), false);
    let (t, bar) = (rect(&h, "sx-title-text"), rect(&h, "sx-title"));
    eq(t.h, tok::TYPE.body.line);
    assert!(
        t.x + t.w <= bar.x + bar.w + 0.5,
        "title overflows its row: {t:?}"
    );
}

#[test]
fn top_bar_blur_and_stuck_shadow_are_applied() {
    for dark in [false, true] {
        let mut h = Harness::new(Page::default(), page_view, (1280., 800.), dark);
        let rest = h.shadows("bar").len();
        eq(h.inspect("bar").unwrap().backdrop_blur, 0.);
        h.wheel("page", -40.);
        h.frame(0.);
        eq(h.inspect("bar").unwrap().backdrop_blur, 0.);
        eq(h.inspect("bar-title").unwrap().opacity, 1.);
        assert!(h.shadows("bar").len() > rest);
    }
}

// ---------------------------------------------------------------- TopBar

#[derive(Default)]
struct Page {
    pressed: u32,
}
fn page_view(_: &Page, cx: &Ctx) -> Node {
    let t = theme(cx);
    let q = t.tone();
    let bar = TopBar::new("bar", "Projetos")
        .leading(Button::icon("bar-menu", &icons::BARRA_LATERAL, "Abrir barra lateral").build(&t))
        .trailing(
            Button::icon("bar-search", &icons::BUSCAR, "Buscar")
                .on_press(|s: &mut Page, _| s.pressed += 1)
                .build(&t),
        )
        .trailing(Button::accent_round("bar-new", &icons::MAIS, "Criar tarefa").build(&t))
        .build(&t);
    let content = col()
        .key("page-content")
        .pad(16.)
        .gap(12.)
        .children((0..20).map(|i| {
            col()
                .key(format!("card-{i}"))
                .h(90.)
                .fill(q.tile)
                .radius(16.)
        }));
    col()
        .key("page")
        .w_full()
        .h_full()
        .scroll_y()
        .child(col().key("page-body").w_full().child(bar).child(content))
}

#[test]
fn top_bar_sticks_and_reveals_title() {
    let mut h = Harness::new(Page::default(), page_view, (1280., 800.), false);
    let q = tone(false);
    let bar = h.inspect("bar").unwrap();
    assert_eq!(bar.role, "banner");
    assert_eq!(bar.label.as_deref(), Some("Projetos"));
    ceq(bar.fill, q.side, "bar fill");
    assert_eq!(q.side.3, 255, "opaque bar");
    eq(bar.stuck, 0.);
    eq(bar.backdrop_blur, 0.); // docs/rune.md falta 20
    let rest_shadows = h.shadows("bar").len();
    let r = rect(&h, "bar");
    eq(r.x, 0.);
    eq(r.y, 0.);
    eq(r.w, 1280.);
    eq(r.h, 54.);
    let title = h.inspect("bar-title").unwrap();
    assert_eq!(title.text.as_deref(), Some("Projetos"));
    let st = title.text_style.clone().unwrap();
    font(&st, 13., 600., 21.);
    ceq(title.text_color.unwrap(), q.text, "title");
    assert!(
        title.opacity.abs() <= 0.01,
        "hidden at rest: {}",
        title.opacity
    );
    let m = rect(&h, "bar-menu");
    eq(m.x, 10.);
    eq(m.y, 11.);
    eq(m.w, 32.);
    eq(m.h, 32.);
    let new = rect(&h, "bar-new");
    eq(new.x + new.w, 1270.);
    let search = rect(&h, "bar-search");
    eq(search.x + search.w, new.x - 4.);

    h.wheel("page", -20.);
    h.frame(0.);
    eq(rect(&h, "page-content").y, 54. - 20.);
    eq(rect(&h, "bar").y, 0.);
    eq(h.inspect("bar").unwrap().stuck, 20.);
    assert!(
        h.shadows("bar").len() > rest_shadows,
        "stuck bar casts its shadow"
    );
    let o = h.inspect("bar-title").unwrap().opacity;
    assert!((o - 0.5).abs() <= 0.05, "half revealed: {o}");

    h.wheel("page", -40.);
    h.frame(0.);
    eq(rect(&h, "bar").y, 0.);
    eq(h.inspect("bar").unwrap().stuck, 60.);
    let o = h.inspect("bar-title").unwrap().opacity;
    assert!((o - 1.).abs() <= 0.01, "revealed: {o}");
    h.press("bar-search");
    assert_eq!(h.state().pressed, 1, "the stuck bar takes the press");

    h.wheel("page", 60.);
    h.frame(0.);
    eq(h.inspect("bar").unwrap().stuck, 0.);
    assert!(h.inspect("bar-title").unwrap().opacity.abs() <= 0.01);

    // The reveal follows the scroll, not the clock.
    let mut h = Harness::new(Page::default(), page_view, (1280., 800.), false);
    h.reduced_motion(true);
    h.wheel("page", -60.);
    h.frame(0.);
    let o = h.inspect("bar-title").unwrap().opacity;
    assert!((o - 1.).abs() <= 0.01, "reduced: {o}");

    let h = Harness::new(Page::default(), page_view, (1280., 800.), true);
    ceq(h.inspect("bar").unwrap().fill, tone(true).side, "dark bar");
}

// ---------------------------------------------------------------- FitGrid

struct Grid {
    box_w: f32,
    n: usize,
    min: f32,
    gap: f32,
    tall: bool,
}
fn grid(box_w: f32, min: f32, gap: f32, n: usize) -> Grid {
    Grid {
        box_w,
        n,
        min,
        gap,
        tall: false,
    }
}
fn cells(s: &Grid) -> impl Iterator<Item = Node> + '_ {
    (0..s.n).map(|i| {
        col()
            .key(format!("c{i}"))
            .child(col().h(if s.tall && i == 1 { 100. } else { 60. }))
    })
}
fn grid_view(s: &Grid, _: &Ctx) -> Node {
    col().w_full().h_full().child(
        col()
            .w(s.box_w)
            .child(FitGrid::new("g", s.min, s.gap).cells(cells(s)).build()),
    )
}
/// The first frame: the layout picks the columns, nothing to measure (it used to show one
/// column until an `on_layout` report landed).
fn grid_at(s: Grid) -> Harness<Grid> {
    Harness::new(s, grid_view, (1280., 800.), false)
}
fn set(h: &mut Harness<Grid>, s: Grid) {
    h.update(|g, _| *g = s);
    h.frame(1.);
}

#[test]
fn fit_grid_follows_auto_fit() {
    let mut h = grid_at(grid(980., 170., 14., 3));
    let cell = auto_fit(980., 170., 14., 3).1;
    let c: Vec<Rect> = (0..3).map(|i| rect(&h, &format!("c{i}"))).collect();
    for r in &c {
        eq(r.y, c[0].y);
        eq(r.w, cell);
    }
    eq(c[1].x, c[0].x + c[0].w + 14.);

    set(&mut h, grid(300., 240., 12., 5));
    assert_eq!(auto_fit(300., 240., 12., 5).0, 1);
    let g = rect(&h, "g");
    for i in 0..5 {
        let r = rect(&h, &format!("c{i}"));
        eq(r.x, g.x);
        eq(r.w, 300.);
        if i > 0 {
            eq(r.y, rect(&h, &format!("c{}", i - 1)).y + 72.);
        }
    }
}

#[test]
fn fit_grid_reaches_the_right_edge() {
    for box_w in [980., 1012., 1652., 731.5, 300.] {
        let h = grid_at(grid(box_w, 240., 12., 5));
        let g = rect(&h, "g");
        let right = g.x + g.w;
        let c: Vec<Rect> = (0..5).map(|i| rect(&h, &format!("c{i}"))).collect();
        for (i, r) in c.iter().enumerate() {
            assert!(r.x + r.w <= right + 1., "{box_w}: c{i} past the edge");
            let last_in_row = c.get(i + 1).is_none_or(|n| (n.y - r.y).abs() > 0.5);
            if last_in_row {
                assert!(
                    (r.x + r.w - right).abs() <= 1.,
                    "{box_w}: c{i} ends at {} not {right}",
                    r.x + r.w
                );
            }
        }
    }
}

#[test]
fn fit_grid_last_row_fills_and_rows_share_height() {
    let h = grid_at(grid(980., 240., 12., 5));
    let full = auto_fit(980., 240., 12., 5).1;
    let last = last_row(980., 240., 12., 5).1;
    let c0 = rect(&h, "c0");
    for i in 0..3 {
        eq(rect(&h, &format!("c{i}")).w, full);
    }
    for i in 3..5 {
        let r = rect(&h, &format!("c{i}"));
        eq(r.w, last);
        eq(r.y, c0.y + 60. + 12.);
    }

    let h = grid_at(grid(1624., 240., 12., 9));
    let full = auto_fit(1624., 240., 12., 9).1;
    let last = last_row(1624., 240., 12., 9).1;
    for i in 0..6 {
        eq(rect(&h, &format!("c{i}")).w, full);
    }
    for i in 6..9 {
        eq(rect(&h, &format!("c{i}")).w, last);
    }

    let h = grid_at(Grid {
        tall: true,
        ..grid(980., 240., 12., 5)
    });
    for i in 0..3 {
        eq(rect(&h, &format!("c{i}")).h, 100.);
    }
    for i in 3..5 {
        eq(rect(&h, &format!("c{i}")).h, 60.);
    }

    let h = grid_at(grid(980., 240., 12., 0));
    eq(rect(&h, "g").w, 980.);
    assert!(h.find("c0").is_none());
}

// ---------------------------------------------------------------- Shell (moldura)

struct Shell {
    open: bool,
    grouped: bool,
}
/// The vitrine's `moldura`: sidebar, a main column on the glide, a FitGrid and rows below it,
/// the last ones under the fold.
fn shell_view(s: &Shell, cx: &Ctx) -> Node {
    let t = theme(cx);
    let q = t.tone();
    let mut sb = Sidebar::new(s.open);
    if s.grouped {
        sb = sb.grouped();
    }
    let sb = sb
        .header(col().child(text("Org Alfa").color(q.text)))
        .row(
            SidebarRow::new("sb-hoje", "Hoje")
                .icon(&icons::HOJE)
                .selected(true),
        )
        .build(&t);
    let grid = FitGrid::new("fg", 240., tok::SPACE.m)
        .cells((0..5).map(|i| col().key(format!("fg-{i}")).h(60.).fill(q.tile)))
        .build();
    let content = col()
        .key("content")
        .w_full()
        .pad(tok::SPACE.l)
        .gap(tok::SPACE.m)
        .child(grid)
        .children((1..=9).map(|i| col().key(format!("proj-{i}")).min_h(90.).fill(q.tile)));
    row().w_full().h_full().child(sb).child(
        col()
            .key("main")
            .grow(1.)
            .min_w(0.)
            .h_full()
            .scroll_y()
            .animate(tok::SPRING.glide)
            .child(
                col()
                    .key("body")
                    .w_full()
                    .child(
                        Button::icon("toggle", &icons::BARRA_LATERAL, "Barra lateral")
                            .on_press(|s: &mut Shell, _| s.open = !s.open)
                            .build(&t),
                    )
                    .child(content),
            ),
    )
}

/// R4c review: closing `grouped` widens the grid 1012 -> 1248 and four columns become five.
/// A width measured by `on_layout` changed them a commit late, which the runtime an app window
/// runs lands at once, mid-glide: the content passed the window's right edge. Both variants,
/// both ways, every frame.
#[test]
fn shell_glide_never_overflows_the_window() {
    for grouped in [false, true] {
        let state = Shell {
            open: true,
            grouped,
        };
        let mut h = Harness::app(state, shell_view, (1280., 800.), false);
        for _ in 0..3 {
            h.frame(1.);
        }
        let mut cols = Vec::new();
        for way in ["close", "open"] {
            h.press("toggle");
            for f in 0..30 {
                // Rune lands what stays under the fold at once: only what shows counts.
                for e in h.all().into_iter().filter(|e| e.rect.y < 800.) {
                    let right = e.rect.x + e.rect.w;
                    assert!(
                        right <= 1280.5,
                        "grouped {grouped}, {way} frame {f}: {} ends at {right}",
                        e.key
                    );
                }
                h.frame(1. / 60.);
            }
            for _ in 0..3 {
                h.frame(1.);
            }
            cols.push((rect(&h, "fg-4").y - rect(&h, "fg-0").y).abs() < 0.5);
        }
        // The grouped close is the case that changes the column count (one row of five).
        assert_eq!(cols, [grouped, false], "grouped {grouped}");
    }
}
