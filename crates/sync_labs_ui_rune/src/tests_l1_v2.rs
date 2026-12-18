//! Property contracts for the first group of v2 controls.
use super::*;
use crate::testing::Harness;
use crate::theme::colour;
use rune as r;
use sync_labs_ui_tokens as tok;

fn theme(cx: &Ctx) -> Theme {
    Theme::new(cx.system_dark, Accent::Blue)
}
fn tone(dark: bool) -> &'static Tone {
    Theme::new(dark, Accent::Blue).tone()
}
fn near(a: f32, b: f32) {
    assert!((a - b).abs() < 0.5, "{a} != {b}");
}
fn button(_: &(), cx: &Ctx) -> Node {
    let t = theme(cx);
    col()
        .w_full()
        .child(Button::accent_round("round", &icons::MAIS, "Create").build(&t))
        .child(Button::icon("icon", &icons::BUSCAR, "Search").build(&t))
        .child(
            Button::task_row("row", "Task")
                .leading_icon(&icons::MAIS)
                .build(&t),
        )
}
fn seg(selected: &usize, cx: &Ctx) -> Node {
    Segmented::new("seg", &["Board", "List", "Calendar"], *selected)
        .width(300.)
        .on_pick(|s: &mut usize, i, _| *s = i)
        .build(&theme(cx))
}
struct EditState {
    edit: TextEdit,
    drafts: sync_labs_ui_core::autosave::Autosave<u32>,
    outbox: Vec<(u32, String)>,
}
fn edit_state() -> EditState {
    EditState {
        edit: TextEdit::new("Example"),
        drafts: Default::default(),
        outbox: Vec::new(),
    }
}
fn edit(e: &EditState, cx: &Ctx) -> Node {
    EditableText::new("edit", 1u32, &e.edit)
        .bind(
            |s: &mut EditState| &mut s.edit,
            |s| &mut s.drafts,
            |s| &mut s.outbox,
        )
        .build(&theme(cx))
}
fn chip(_: &(), cx: &Ctx) -> Node {
    let mut layer = Vec::new();
    let c = ChipMenu::new("chip", "Priority", &["Normal", "High"])
        .current(Some(0))
        .open(true)
        .build(&theme(cx), &mut layer);
    root(col().pad(20.).child(c), layer)
}
fn date(_: &(), cx: &Ctx) -> Node {
    DatePicker::new("date", "Date", None, CivilDate::new(2024, 2, 1).unwrap())
        .open(true)
        .on_pick(|_: &mut (), _, _| {})
        .build(&theme(cx))
}
fn slider(width: &f32, cx: &Ctx) -> Node {
    Slider::new("range", "Intensity", 0., 100., 5., 50.)
        .track_width(*width)
        .on_change(|_: &mut f32, _, _| {})
        .build(&theme(cx))
        .key("shell")
        .on_layout(|width: &mut f32, rect| *width = (rect.w - 32.).max(0.))
}
fn bar(_: &(), cx: &Ctx) -> Node {
    col().key("scroll").w_full().h_full().scroll_y().child(
        col()
            .w_full()
            .child(TopBar::new("bar", "Projects").build(&theme(cx)))
            .child(col().h(1000.)),
    )
}
fn surface(_: &(), cx: &Ctx) -> Node {
    let t = theme(cx);
    col()
        .w_full()
        .gap(16.)
        .child(Surface::flat_card("card", text("Card")).build(&t))
        .child(Surface::glass("glass", text("Glass")).build(&t))
        .child(Surface::tile("tile", text("Block")).build(&t))
}
fn ready<S: 'static>(state: S, view: fn(&S, &Ctx) -> Node, dark: bool) -> Harness<S> {
    let mut h = Harness::new(state, view, (600., 600.), dark);
    h.frame(1.);
    h
}
fn selected(h: &Harness<usize>) {
    assert!(
        h.a11y("seg-option-0").unwrap()["states"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s == "checked")
    );
}
fn compact(h: &mut Harness<()>) {
    h.wheel("scroll", -40.);
    h.frame(0.);
    near(h.inspect("bar").unwrap().stuck, 40.);
}

#[test]
fn tinted_segment_preserves_filled_selection() {
    for dark in [false, true] {
        let h = ready(
            (),
            |_, cx| {
                let t = theme(cx);
                let q = t.tone();
                Segmented::new("status", &["A", "B"], 0)
                    .tint(q.accent, q.on_accent)
                    .build(&t)
            },
            dark,
        );
        assert_eq!(
            h.inspect("status-indicator").unwrap().fill,
            colour(tone(dark).accent)
        );
        assert_eq!(
            h.inspect("status-label-0").unwrap().text_color,
            Some(colour(tone(dark).on_accent))
        );
    }
}
#[test]
fn glass_preserves_opaque_fallback() {
    for dark in [false, true] {
        let h = ready(
            (),
            |_, cx| {
                Surface::glass("glass", text("Glass"))
                    .reduced_transparency(true)
                    .build(&theme(cx))
            },
            dark,
        );
        let tok::Rgba(r, g, b, _) = tone(dark).glass;
        assert_eq!(
            h.inspect("glass").unwrap().fill,
            colour(tok::Rgba(r, g, b, 255))
        );
        near(h.inspect("glass").unwrap().backdrop_blur, 0.);
    }
}

#[test]
fn round_no_shadow() {
    for dark in [false, true] {
        let h = ready((), button, dark);
        assert!(h.shadows("round").is_empty());
    }
}

#[test]
fn icon_fill() {
    for dark in [false, true] {
        let h = ready((), button, dark);
        assert_eq!(h.inspect("icon").unwrap().fill, colour(tone(dark).fill));
    }
}

#[test]
fn icon_border() {
    for dark in [false, true] {
        let h = ready((), button, dark);
        assert_eq!(
            h.inspect("icon").unwrap().border_color,
            Some(colour(tone(dark).sep))
        );
    }
}

#[test]
fn row_fill() {
    for dark in [false, true] {
        let h = ready((), button, dark);
        assert_eq!(h.inspect("row").unwrap().fill, colour(tone(dark).card));
    }
}

#[test]
fn row_start_border() {
    for dark in [false, true] {
        let h = ready((), button, dark);
        assert_eq!(
            h.inspect("row").unwrap().border_color,
            Some(colour(tone(dark).accent_text))
        );
        assert_eq!(
            h.inspect("row").unwrap().inset,
            [tok::SPACE.s + 3., tok::SPACE.s, tok::SPACE.s, tok::SPACE.s],
            "start width and remaining sides"
        );
    }
}

#[test]
fn row_radius() {
    for dark in [false, true] {
        let h = ready((), button, dark);
        near(h.inspect("row").unwrap().radius, tok::RADIUS.check);
    }
}

#[test]
fn seg_track_fill() {
    for dark in [false, true] {
        let h = ready(0usize, seg, dark);
        assert_eq!(h.inspect("seg").unwrap().fill, r::Color::TRANSPARENT);
    }
}

#[test]
fn seg_track_border() {
    for dark in [false, true] {
        let h = ready(0usize, seg, dark);
        assert_eq!(
            h.inspect("seg").unwrap().border_color,
            Some(colour(tone(dark).sep))
        );
        near(h.inspect("seg").unwrap().inset[3], tok::SPACE.xxs);
    }
}

#[test]
fn seg_track_radius() {
    for dark in [false, true] {
        let h = ready(0usize, seg, dark);
        near(h.inspect("seg").unwrap().radius, 0.);
    }
}

#[test]
fn seg_track_padding() {
    for dark in [false, true] {
        let h = ready(0usize, seg, dark);
        assert_eq!(h.inspect("seg").unwrap().inset[..3], [0., 0., 0.]);
    }
}

#[test]
fn seg_track_gap() {
    for dark in [false, true] {
        let h = ready(0usize, seg, dark);
        let a = h.find("seg-option-0").unwrap().rect;
        let b = h.find("seg-option-1").unwrap().rect;
        near(b.x - a.x - a.w, tok::SPACE.s);
    }
}

#[test]
fn seg_option_radius() {
    for dark in [false, true] {
        let h = ready(0usize, seg, dark);
        near(h.inspect("seg-option-1").unwrap().radius, tok::RADIUS.check);
    }
}

#[test]
fn seg_option_border() {
    for dark in [false, true] {
        let h = ready(0usize, seg, dark);
        assert_eq!(
            h.inspect("seg-option-1").unwrap().border_color,
            Some(r::Color::TRANSPARENT)
        );
        near(h.inspect("seg-option-1").unwrap().inset[3], 3.);
    }
}

#[test]
fn seg_selected_shadow() {
    for dark in [false, true] {
        let h = ready(0usize, seg, dark);
        selected(&h);
        assert!(h.shadows("seg-option-0").is_empty());
        assert!(h.shadows("seg-indicator").is_empty());
    }
}

#[test]
fn seg_selected_background() {
    for dark in [false, true] {
        let h = ready(0usize, seg, dark);
        selected(&h);
        assert_eq!(
            h.inspect("seg-option-0").unwrap().fill,
            r::Color::TRANSPARENT
        );
        assert!(
            h.find("seg-indicator").unwrap().rect.h <= 3.,
            "selection must leave the background visible"
        );
    }
}

#[test]
fn seg_selected_border() {
    for dark in [false, true] {
        let h = ready(0usize, seg, dark);
        selected(&h);
        assert_eq!(
            h.inspect("seg-option-0").unwrap().border_color,
            Some(r::Color::TRANSPARENT)
        );
    }
}

#[test]
fn seg_selected_underline() {
    for dark in [false, true] {
        let h = ready(0usize, seg, dark);
        selected(&h);
        assert_eq!(
            h.inspect("seg-indicator").unwrap().fill,
            colour(tone(dark).accent_text)
        );
    }
}

#[test]
fn seg_selected_text() {
    for dark in [false, true] {
        let h = ready(0usize, seg, dark);
        selected(&h);
        assert_eq!(
            h.inspect("seg-label-0").unwrap().text_color,
            Some(colour(tone(dark).accent_text))
        );
    }
}

#[test]
fn edit_border() {
    for dark in [false, true] {
        let h = ready(edit_state(), edit, dark);
        assert_eq!(
            h.inspect("edit-field").unwrap().border_color,
            Some(r::Color::TRANSPARENT)
        );
        assert_edit_inset(&h);
    }
}

#[test]
fn edit_radius() {
    for dark in [false, true] {
        let h = ready(edit_state(), edit, dark);
        near(h.inspect("edit-field").unwrap().radius, tok::RADIUS.check);
    }
}

#[test]
fn edit_fill() {
    for dark in [false, true] {
        let h = ready(edit_state(), edit, dark);
        assert_eq!(
            h.inspect("edit-field").unwrap().fill,
            colour(tone(dark).fill)
        );
    }
}

#[test]
fn edit_padding() {
    for dark in [false, true] {
        let h = ready(edit_state(), edit, dark);
        assert_edit_inset(&h);
    }
}

#[test]
fn edit_focus_border() {
    for dark in [false, true] {
        let mut h = ready(edit_state(), edit, dark);
        h.press("edit");
        h.frame(0.);
        assert!(h.find("edit").unwrap().focused);
        assert_eq!(
            h.inspect("edit-field").unwrap().border_color,
            Some(colour(tone(dark).accent_text))
        );
    }
}

#[test]
fn edit_focus_fill() {
    for dark in [false, true] {
        let mut h = ready(edit_state(), edit, dark);
        h.press("edit");
        h.frame(0.);
        assert!(h.find("edit").unwrap().focused);
        assert_eq!(
            h.inspect("edit-field").unwrap().fill,
            colour(tone(dark).card)
        );
    }
}

#[test]
fn chip_radius() {
    for dark in [false, true] {
        let h = ready((), chip, dark);
        near(h.inspect("chip").unwrap().radius, tok::RADIUS.control);
    }
}

#[test]
fn chip_grid() {
    for dark in [false, true] {
        let h = ready((), chip, dark);
        let l = h.find("chip-label").unwrap().rect;
        let v = h.find("chip-value").unwrap().rect;
        assert!(v.y >= l.y + l.h);
    }
}

#[test]
fn chip_columns() {
    for dark in [false, true] {
        let h = ready((), chip, dark);
        let v = h.find("chip-value").unwrap().rect;
        let ar = h.find("chip-arrow").unwrap().rect;
        near(v.y + v.h / 2., ar.y + ar.h / 2.);
        near(ar.x - v.x - v.w, tok::SPACE.s);
    }
}

#[test]
fn chip_gap() {
    for dark in [false, true] {
        let h = ready((), chip, dark);
        let l = h.find("chip-label").unwrap().rect;
        let v = h.find("chip-value").unwrap().rect;
        let ar = h.find("chip-arrow").unwrap().rect;
        near(v.y - l.y - l.h, 1.);
        near(ar.x - v.x - v.w, tok::SPACE.s);
    }
}

#[test]
fn chip_caption_span() {
    for dark in [false, true] {
        let h = ready((), chip, dark);
        let l = h.find("chip-label").unwrap().rect;
        let v = h.find("chip-value").unwrap().rect;
        let ar = h.find("chip-arrow").unwrap().rect;
        near(l.x, v.x);
        near(l.x + l.w, ar.x + ar.w);
    }
}

#[test]
fn chip_menu_radius() {
    for dark in [false, true] {
        let h = ready((), chip, dark);
        near(h.inspect("chip-menu").unwrap().radius, tok::RADIUS.group);
    }
}

#[test]
fn chip_menu_padding() {
    for dark in [false, true] {
        let h = ready((), chip, dark);
        assert_eq!(h.inspect("chip-menu").unwrap().inset, [tok::SPACE.s; 4]);
    }
}

#[test]
fn date_border() {
    for dark in [false, true] {
        let h = ready((), date, dark);
        assert_eq!(
            h.inspect("date").unwrap().border_color,
            Some(colour(tone(dark).text2))
        );
    }
}

#[test]
fn date_radius() {
    for dark in [false, true] {
        let h = ready((), date, dark);
        near(h.inspect("date").unwrap().radius, tok::RADIUS.check);
    }
}

#[test]
fn calendar_radius() {
    for dark in [false, true] {
        let h = ready((), date, dark);
        near(
            h.inspect("date-calendar").unwrap().radius,
            tok::RADIUS.control,
        );
    }
}

#[test]
fn day_border() {
    for dark in [false, true] {
        let h = ready((), date, dark);
        assert_eq!(
            h.inspect("date-day-1").unwrap().border_color,
            Some(colour(tone(dark).sep))
        );
    }
}

#[test]
fn slider_fill() {
    for dark in [false, true] {
        let mut h = Harness::app(180., slider, (600., 600.), dark);
        h.frame(1.);
        assert_eq!(h.inspect("shell").unwrap().fill, colour(tone(dark).tile));
    }
}

#[test]
fn slider_columns() {
    for dark in [false, true] {
        let mut h = Harness::app(180., slider, (600., 600.), dark);
        h.frame(1.);
        let l = h.inspect_text("Intensity").unwrap();
        let v = h.inspect_text("50").unwrap();
        near(l.rect[1], v.rect[1]);
        near(l.rect[0] + l.rect[2], v.rect[0]);
        near(v.rect[2], v.text_size.unwrap()[0]);
    }
}

#[test]
fn slider_span() {
    for dark in [false, true] {
        let mut h = Harness::app(180., slider, (600., 600.), dark);
        h.frame(1.);
        let shell = h.find("shell").unwrap().rect;
        let range = h.find("range").unwrap().rect;
        near(h.find("track").unwrap().rect.w, range.w);
        near(range.w, shell.w - 2. * 16.);
        let width = h
            .inspect_text("0")
            .zip(h.inspect_text("100"))
            .map_or(0., |(l, r)| r.rect[0] + r.rect[2] - l.rect[0]);
        near(width, range.w);
        let paint = h.inspect("shell").unwrap();
        near(paint.radius, tok::RADIUS.group);
        assert_eq!(paint.inset, [16.; 4]);
    }
}

#[test]
#[ignore = "pinned rune-kit slider has no relative track width"]
fn slider_default_span() {
    for dark in [false, true] {
        let h = ready(
            (),
            |_, cx| {
                Slider::new("range", "Intensity", 0., 100., 5., 50.)
                    .on_change(|_: &mut (), _, _| {})
                    .build(&theme(cx))
                    .key("shell")
            },
            dark,
        );
        let shell = h.find("shell").unwrap().rect;
        let range = h.find("range").unwrap().rect;
        near(h.find("track").unwrap().rect.w, range.w);
        near(range.w, shell.w - 2. * 16.);
    }
}

#[test]
fn bar_normal_fill() {
    for dark in [false, true] {
        let h = ready((), bar, dark);
        assert_eq!(h.inspect("bar").unwrap().fill, colour(tone(dark).side));
        near(h.inspect("bar").unwrap().fill.a, 1.);
    }
}

#[test]
fn bar_no_blur() {
    for dark in [false, true] {
        let mut h = ready((), bar, dark);
        near(h.inspect("bar").unwrap().backdrop_blur, 0.);
        compact(&mut h);
        near(h.inspect("bar").unwrap().backdrop_blur, 0.);
    }
}

#[test]
fn bar_compact_fill() {
    for dark in [false, true] {
        let mut h = ready((), bar, dark);
        let normal = h.inspect("bar").unwrap();
        assert_eq!(normal.fill, colour(tone(dark).side));
        assert_eq!(normal.fill.a, 1.);
        assert_eq!(normal.backdrop_blur, 0.);
        let layer = h.inspect("bar-compact-layer").unwrap();
        assert_eq!(layer.fill, colour(tone(dark).card));
        assert_eq!(layer.fill.a, 1.);
        assert_eq!(layer.backdrop_blur, 0.);
        assert_eq!(layer.opacity, 0.);
        compact(&mut h);
        let layer = h.inspect("bar-compact-layer").unwrap();
        assert_eq!(layer.fill, colour(tone(dark).card));
        assert_eq!(layer.fill.a, 1.);
        assert_eq!(layer.backdrop_blur, 0.);
        assert!((layer.opacity - 1.).abs() < 0.001);
        let normal = h.inspect("bar").unwrap();
        assert_eq!(normal.fill, colour(tone(dark).side));
        assert_eq!(normal.backdrop_blur, 0.);
        for (a, b) in layer.rect.into_iter().zip(normal.rect) {
            near(a, b);
        }
    }
}

#[test]
fn surface_no_shadow() {
    for dark in [false, true] {
        let h = ready((), surface, dark);
        assert!(h.shadows("card").is_empty());
        assert!(h.shadows("glass").is_empty());
    }
}

#[test]
fn surface_border() {
    for dark in [false, true] {
        let h = ready((), surface, dark);
        assert_eq!(
            h.inspect("card").unwrap().border_color,
            Some(colour(tone(dark).sep))
        );
        assert_eq!(
            h.inspect("glass").unwrap().border_color,
            Some(colour(tone(dark).sep))
        );
    }
}

#[test]
fn surface_radius() {
    for dark in [false, true] {
        let h = ready((), surface, dark);
        near(h.inspect("card").unwrap().radius, tok::RADIUS.field);
        near(h.inspect("glass").unwrap().radius, tok::RADIUS.field);
    }
}

#[test]
fn block_fill() {
    for dark in [false, true] {
        let h = ready((), surface, dark);
        assert_eq!(h.inspect("tile").unwrap().fill, r::Color::TRANSPARENT);
    }
}

#[test]
fn block_border() {
    for dark in [false, true] {
        let h = ready((), surface, dark);
        assert_eq!(
            h.inspect("tile").unwrap().border_color,
            Some(colour(tone(dark).sep))
        );
    }
}

#[test]
fn block_radius() {
    for dark in [false, true] {
        let h = ready((), surface, dark);
        near(h.inspect("tile").unwrap().radius, tok::RADIUS.field);
    }
}

#[test]
fn quote_strip_uses_option_one_card_paint_and_radius() {
    for dark in [false, true] {
        let h = ready(
            (),
            |_, cx| {
                QuoteStrip::new(
                    "quotes",
                    "Quotes",
                    &[QuoteItem::new("a", "Demo A", "Category")],
                )
                .build(&theme(cx))
            },
            dark,
        );
        let item = h.inspect("quotes-item-a").unwrap();
        assert_eq!(item.fill, colour(tone(dark).card));
        near(item.radius, tok::RADIUS.card);
        assert_eq!(item.border_color, Some(colour(tone(dark).sep)));
        assert!(h.shadows("quotes-item-a").is_empty());
    }
}

#[test]
fn workspace_preserves_tile_paint_and_radius() {
    let rect = WorkspaceRect {
        x: 0.,
        y: 0.,
        w: 300.,
        h: 240.,
    };
    for dark in [false, true] {
        let h = ready(
            WorkspaceLayout {
                panels: vec![PanelFrame::new(
                    "a",
                    "Panel",
                    rect,
                    vec![TabMeta::new("a1", "A1")],
                )],
                active_panel: Some("a".into()),
                locked: false,
            },
            |s, cx| {
                DockableWorkspace::new("ws", "Workspace", s)
                    .bounds(WorkspaceRect {
                        x: 0.,
                        y: 0.,
                        w: 600.,
                        h: 600.,
                    })
                    .content("a", "a1", text("Content"))
                    .build(&theme(cx))
            },
            dark,
        );
        let key = "ws-panel-a-content-0";
        let item = h.inspect(key).unwrap();
        assert_eq!(item.fill, colour(tone(dark).tile));
        near(item.radius, tok::RADIUS.tile);
        assert_eq!(item.border_color, None);
        assert!(h.shadows(key).is_empty());
    }
}

#[test]
fn overlay_close_button_preserves_neutral_paint() {
    for dark in [false, true] {
        let h = ready(
            (),
            |_, cx| {
                Node::from_el(crate::overlay::close_button(
                    "close".into(),
                    "Close".into(),
                    32.,
                    14.,
                    theme(cx).tone(),
                ))
            },
            dark,
        );
        let close = h.inspect("close").unwrap();
        assert_eq!(close.fill, colour(tone(dark).fill));
        near(close.radius, tok::RADIUS.pill);
        assert!(h.shadows("close").is_empty());
    }
}

#[test]
fn bar_title_and_shadow_follow_scroll_in_both_themes() {
    for dark in [false, true] {
        let mut h = ready((), bar, dark);
        let rest = h.shadows("bar").len();
        near(h.inspect("bar-title").unwrap().opacity, 0.);
        compact(&mut h);
        near(h.inspect("bar-title").unwrap().opacity, 1.);
        assert!(h.shadows("bar").len() > rest);
    }
}

fn assert_edit_inset(h: &Harness<EditState>) {
    let outer = h.inspect("edit-field").unwrap();
    let input = h.inspect("edit").unwrap();
    near(
        input.rect[0] - outer.rect[0] + input.inset[0],
        1. + tok::SPACE.xxs + tok::SPACE.s,
    );
    near(
        input.rect[1] - outer.rect[1] + input.inset[1],
        1. + tok::SPACE.xxs + tok::SPACE.xs,
    );
}

fn assert_neutral_rows<S: 'static>(h: &Harness<S>, keys: &[&str]) {
    for &key in keys {
        let row = h.inspect(key).unwrap_or_else(|| panic!("missing {key}"));
        assert_eq!(row.fill, r::Color::TRANSPARENT, "{key} fill");
        assert_eq!(row.border_color, None, "{key} border");
        near(row.radius, tok::RADIUS.row);
    }
}

#[test]
fn number_field_boxes_step_buttons() {
    for dark in [false, true] {
        let h = ready(
            5i64,
            |s, cx| {
                NumberField::new("num", "Amount", *s, 0, 10, 1)
                    .on_change(|s: &mut i64, v, _| *s = v)
                    .build(&theme(cx))
            },
            dark,
        );
        for key in ["num-down", "num-up"] {
            let button = h.inspect(key).unwrap();
            assert_eq!(button.fill, colour(tone(dark).card));
            assert_eq!(button.border_color, Some(colour(tone(dark).sep)));
            near(button.rect[2], 36.);
            near(button.rect[3], 36.);
        }
    }
}

#[test]
fn tags_entry_precedes_pills_and_add_is_primary() {
    for dark in [false, true] {
        let h = ready(
            TextEdit::new("New"),
            |s, cx| {
                Tags::new(
                    "tags",
                    "Tags",
                    &[Tag {
                        id: "a".into(),
                        label: "Existing".into(),
                    }],
                )
                .edit(s)
                .on_add(|s: &mut TextEdit| s, |_, _, _| {})
                .on_remove(|_: &mut TextEdit, _, _| {})
                .build(&theme(cx))
            },
            dark,
        );
        assert_neutral_rows(&h, &["tags-remove-a"]);
        let add = h.inspect("tags-add-button").unwrap();
        let list = h.inspect("tags-list").unwrap();
        assert!(list.rect[1] >= add.rect[1] + add.rect[3]);
        assert_eq!(add.fill, colour(tone(dark).accent));
    }
}

#[test]
fn time_picker_drafts_have_colon_and_primary_apply() {
    for dark in [false, true] {
        let h = ready(
            (TextEdit::new("12"), TextEdit::new("30")),
            |s, cx| {
                TimePicker::new("time", "Time", CivilTime::new(12, 30))
                    .open(true)
                    .drafts(
                        &s.0,
                        &s.1,
                        |s: &mut (TextEdit, TextEdit)| &mut s.0,
                        |s| &mut s.1,
                        |_, _, _| {},
                    )
                    .build(&theme(cx))
            },
            dark,
        );
        for key in ["time-minus", "time-plus"] {
            let button = h.inspect(key).unwrap();
            assert_eq!(button.fill, colour(tone(dark).card));
            assert_eq!(button.border_color, Some(colour(tone(dark).sep)));
        }
        let h_rect = h.inspect("time-hour-draft").unwrap().rect;
        let m_rect = h.inspect("time-minute-draft").unwrap().rect;
        let colon = h
            .inspect("time-separator")
            .expect("visible HH:MM separator");
        assert_eq!(colon.text.as_deref(), Some(":"));
        assert!(colon.rect[0] >= h_rect[0] + h_rect[2]);
        assert!(colon.rect[0] + colon.rect[2] <= m_rect[0]);
        assert_eq!(
            h.inspect("time-apply").unwrap().fill,
            colour(tone(dark).accent)
        );
    }
}

#[test]
fn field_form_preserves_neutral_submit() {
    for dark in [false, true] {
        let h = ready(
            (),
            |_, cx| {
                Form::new("form")
                    .field(text("Name"))
                    .on_submit(|_: &mut (), _| {})
                    .build(&theme(cx))
            },
            dark,
        );
        assert_neutral_rows(&h, &["form-submit"]);
    }
}

#[test]
fn field_form_primary_submit_is_opt_in() {
    for dark in [false, true] {
        let h = ready(
            (),
            |_, cx| {
                Form::new("form")
                    .field(text("Name"))
                    .primary_submit("Apply filters")
                    .on_submit(|_: &mut (), _| {})
                    .build(&theme(cx))
            },
            dark,
        );
        let submit = h.inspect("form-submit").unwrap();
        assert_eq!(submit.fill, colour(tone(dark).accent));
        assert_eq!(submit.label.as_deref(), Some("Apply filters"));
    }
}

#[test]
fn upload_preserves_neutral_secondary_rows() {
    for dark in [false, true] {
        let h = ready(
            (),
            |_, cx| {
                Upload::new(
                    "upload",
                    "Files",
                    &[
                        UploadFile::new("1", "one.txt", Some(10), UploadStatus::Uploading),
                        UploadFile::new(
                            "2",
                            "two.txt",
                            None,
                            UploadStatus::Error("Offline".into()),
                        ),
                    ],
                )
                .on_choose(|_: &mut (), _| {})
                .on_cancel(|_: &mut (), _, _| {})
                .on_retry(|_: &mut (), _, _| {})
                .build(&theme(cx))
            },
            dark,
        );
        assert_neutral_rows(&h, &["upload-file-1-cancel", "upload-file-2-retry"]);
    }
}

#[test]
fn date_picker_preserves_neutral_rows() {
    for dark in [false, true] {
        let h = ready(
            TextEdit::new("15/02/2024"),
            |s, cx| {
                DatePicker::new("date", "Date", None, CivilDate::new(2024, 2, 1).unwrap())
                    .open(true)
                    .on_month(|_: &mut TextEdit, _, _| {})
                    .draft(s, |s: &mut TextEdit| s, |_, _, _| {})
                    .build(&theme(cx))
            },
            dark,
        );
        assert_neutral_rows(&h, &["date-prev", "date-next", "date-apply"]);
    }
}

fn assert_legacy_card(h: &Harness<()>, key: &str, dark: bool) {
    let card = h.inspect(key).unwrap();
    near(card.radius, tok::RADIUS.card);
    assert_eq!(card.border_color, None);
    let layers = if dark {
        &tok::SHADOW.card.dark
    } else {
        &tok::SHADOW.card.light
    };
    let expected: Vec<_> = layers
        .iter()
        .map(|l| crate::theme::shadow(tone(dark), l))
        .map(|s| (s.x, s.y, s.blur, s.spread))
        .collect();
    let actual: Vec<_> = h
        .shadows(key)
        .iter()
        .map(|s| (s.x, s.y, s.blur, s.spread))
        .collect();
    assert_eq!(actual, expected);
}

#[test]
fn board_preserves_legacy_card() {
    for dark in [false, true] {
        let h = ready(
            (),
            |_, cx| {
                Board::<()>::new(
                    "board",
                    vec![BoardColumn::new(
                        "a",
                        "A",
                        vec![BoardCard::new("x", "X", text("Item"))],
                    )],
                )
                .build(&theme(cx))
            },
            dark,
        );
        assert_legacy_card(&h, "board-card-x", dark);
    }
}

#[test]
fn grouped_card_list_preserves_legacy_card() {
    for dark in [false, true] {
        let h = ready(
            (),
            |_, cx| {
                GroupedCardList::new(
                    "list",
                    vec![Group::new(
                        "a",
                        "A",
                        vec![CardListItem::new("x", "X", text("Item"))],
                    )],
                )
                .build(&theme(cx))
            },
            dark,
        );
        assert_legacy_card(&h, "list-item-x", dark);
    }
}

#[test]
fn empty_state_preserves_legacy_card() {
    for dark in [false, true] {
        let h = ready(
            (),
            |_, cx| EmptyState::new("empty", "No results").build(&theme(cx)),
            dark,
        );
        assert_legacy_card(&h, "empty", dark);
    }
}
#[test]
fn interactive_series_chart_preserves_neutral_rows() {
    for dark in [false, true] {
        let h = ready(
            (),
            |_, cx| {
                InteractiveSeriesChart::new(
                    "chart",
                    "Series",
                    &ChartData {
                        bars: vec![],
                        series: vec![],
                    },
                )
                .build(&theme(cx))
            },
            dark,
        );
        assert_neutral_rows(
            &h,
            &[
                "chart-pan-left",
                "chart-pan-right",
                "chart-zoom-in",
                "chart-zoom-out",
                "chart-home",
                "chart-end",
            ],
        );
    }
}

fn seg_with_selected_ink(_: &(), cx: &Ctx) -> Node {
    let t = theme(cx);
    Segmented::new("seg", &["Active", "Review", "Pending"], 0)
        .selected_ink(t.tone().green_text)
        .build(&t)
}

#[test]
fn selected_ink_colours_only_the_selected_label() {
    for dark in [false, true] {
        let h = ready((), seg_with_selected_ink, dark);
        let q = tone(dark);
        for (i, ink) in [q.green_text, q.text, q.text].into_iter().enumerate() {
            assert_eq!(
                h.inspect(&format!("seg-label-{i}")).unwrap().text_color,
                Some(colour(ink))
            );
        }
    }
}

#[test]
fn selected_ink_preserves_flat_underline() {
    for dark in [false, true] {
        let h = ready((), seg_with_selected_ink, dark);
        assert_eq!(h.inspect("seg").unwrap().fill, r::Color::TRANSPARENT);
        assert_eq!(
            h.inspect("seg-indicator").unwrap().fill,
            colour(tone(dark).accent_text)
        );
        near(h.find("seg-indicator").unwrap().rect.h, 3.);
        assert!(h.shadows("seg-indicator").is_empty());
    }
}

#[test]
fn tint_overrides_selected_ink_with_or_without_dots() {
    for dark in [false, true] {
        for dots in [false, true] {
            let h = ready(
                dots,
                |dots, cx| {
                    let t = theme(cx);
                    let q = t.tone();
                    let seg = Segmented::new("seg", &["Active", "Pending"], 0)
                        .tint(q.accent, q.on_accent)
                        .selected_ink(q.green_text);
                    let seg = if *dots {
                        seg.dots(vec![q.green_text, q.red_text])
                    } else {
                        seg
                    };
                    seg.build(&t)
                },
                dark,
            );
            let q = tone(dark);
            assert_eq!(h.inspect("seg").unwrap().fill, colour(q.fill2));
            assert_eq!(h.inspect("seg-indicator").unwrap().fill, colour(q.accent));
            assert!(!h.shadows("seg-indicator").is_empty());
            if dots {
                assert_eq!(h.inspect("seg-dot-0").unwrap().fill, colour(q.on_accent));
            } else {
                assert_eq!(
                    h.inspect("seg-label-0").unwrap().text_color,
                    Some(colour(q.on_accent))
                );
            }
        }
    }
}

#[test]
fn grouped_card_list_counts_rendered_cards_and_wraps_pairs() {
    for (width, grid) in [
        (100., false),
        (640., false),
        (100., true),
        (220., true),
        (640., true),
    ] {
        let h = Harness::new(
            (width, grid),
            |(width, grid), cx| {
                let cards = GroupedCardList::new(
                    "cards",
                    vec![
                        Group::new(
                            "a",
                            "Alpha",
                            vec![
                                CardListItem::new("one", "One", text("One")),
                                CardListItem::new("two", "Two", text("Two")),
                                CardListItem::new("three", "Three", text("Three")),
                                CardListItem::new("one", "Duplicate", text("Ignored")),
                            ],
                        ),
                        Group::new(
                            "b",
                            "Beta",
                            vec![CardListItem::new("two", "Duplicate", text("Ignored"))],
                        ),
                    ],
                );
                let cards = cards.grid(*grid);
                let cards = if *grid && *width < 145. {
                    cards.available_width(*width)
                } else {
                    cards
                };
                cards.build(&theme(cx))
            },
            (width, 700.),
            false,
        );
        assert_eq!(h.find("cards-group-a-heading").unwrap().text, "Alpha · 3");
        assert_eq!(h.find("cards-group-b-heading").unwrap().text, "Beta · 0");
        assert!(h.find("cards-empty-b").is_some());
        let a = h.find("cards-item-one").unwrap().rect;
        let b = h.find("cards-item-two").unwrap().rect;
        let c = h.find("cards-item-three").unwrap().rect;
        for item in [a, b, c] {
            assert!(item.x + item.w <= width + 0.5);
        }
        if grid && width > 500. {
            assert!((a.y - b.y).abs() < 0.5);
            assert!(b.x >= a.x + a.w);
        } else {
            assert!(b.y >= a.y + a.h);
        }
        assert!(c.y >= b.y + b.h);
        assert!((c.w - width).abs() < 0.5);
    }
}

#[test]
fn workspace_tabs_and_toolbar_use_reference_outlines() {
    for dark in [false, true] {
        let h = ready(
            WorkspaceLayout {
                panels: vec![PanelFrame::new(
                    "a",
                    "Panel",
                    WorkspaceRect {
                        x: 0.,
                        y: 0.,
                        w: 300.,
                        h: 240.,
                    },
                    vec![TabMeta::new("a1", "One"), TabMeta::new("a2", "Two")],
                )],
                active_panel: Some("a".into()),
                locked: false,
            },
            |s, cx| {
                let t = theme(cx);
                col()
                    .child(
                        DockableWorkspace::new("ws", "Workspace", s)
                            .bounds(WorkspaceRect {
                                x: 0.,
                                y: 0.,
                                w: 600.,
                                h: 600.,
                            })
                            .on_layout_change(|s: &mut WorkspaceLayout, next, _| *s = next)
                            .build(&t),
                    )
                    .child(
                        Tabs::new("ordinary", "Tabs", &[NavItem::new("one", "One")])
                            .selected(Some(0))
                            .build(&t),
                    )
            },
            dark,
        );
        let active = h.inspect("ws-panel-a-tabs-tab-a1").unwrap();
        assert_eq!(active.border_color, Some(colour(tone(dark).accent_text)));
        assert_eq!(
            h.inspect("ws-lock").unwrap().border_color,
            Some(colour(tone(dark).sep))
        );
        assert_ne!(
            h.inspect("ws-panel-a-tabs-tab-a2").unwrap().border_color,
            Some(colour(tone(dark).accent_text))
        );
        assert_ne!(
            h.inspect("ordinary-tab-one").unwrap().border_color,
            Some(colour(tone(dark).accent_text))
        );
    }
}
