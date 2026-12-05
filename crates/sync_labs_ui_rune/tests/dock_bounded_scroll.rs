use sync_labs_ui_rune::{
    Accent, Ctx, DockableWorkspace, Node, PanelFrame, TabMeta, Theme, WorkspaceLayout,
    WorkspaceRect, col, testing::Harness, text,
};
const BOUNDS: WorkspaceRect = WorkspaceRect {
    x: 0.,
    y: 0.,
    w: 640.,
    h: 440.,
};
struct State {
    layout: WorkspaceLayout,
    bounded: bool,
    explicit: bool,
    direct: bool,
}
fn state(bounded: bool, explicit: bool, direct: bool, group: bool) -> State {
    let rect = WorkspaceRect {
        x: 0.,
        y: 0.,
        w: 260.,
        h: 260.,
    };
    let mut a = PanelFrame::new(
        "a",
        "Sample",
        rect,
        vec![
            TabMeta::new("rows", "Rows"),
            TabMeta::new("legacy", "Legacy"),
        ],
    );
    let mut panels = vec![];
    if group {
        a.group = Some("pair".into());
        let mut b = PanelFrame::new("b", "Second", rect, vec![TabMeta::new("rows-b", "Rows")]);
        b.group = Some("pair".into());
        panels.push(b);
    }
    panels.insert(0, a);
    State {
        layout: WorkspaceLayout {
            panels,
            active_panel: Some("a".into()),
            locked: false,
        },
        bounded,
        explicit,
        direct,
    }
}
fn rows(prefix: &str, explicit: bool) -> Node {
    let pane = col().w_full().key(format!("{prefix}-content"));
    let pane = if explicit {
        pane.h(150.)
    } else {
        pane.h_full()
    };
    pane.child(text("Header").h(24.)).child(
        col()
            .key(format!("{prefix}-viewport"))
            .children((0..20).map(|i| {
                text(format!("Row {i}"))
                    .key(format!("{prefix}-row-{i}"))
                    .h(20.)
            }))
            .grow(1.)
            .scroll_y(),
    )
}
fn view(s: &State, cx: &Ctx) -> Node {
    let t = Theme::new(cx.system_dark, Accent::Blue);
    let out = if s.direct {
        col().w(260.).h(260.).child(rows("a", s.explicit))
    } else {
        let mut ws = DockableWorkspace::new("ws", "Generic", &s.layout)
            .bounds(BOUNDS)
            .content(
                "a",
                "legacy",
                col().children((0..20).map(|i| {
                    text(format!("Legacy {i}"))
                        .key(format!("legacy-{i}"))
                        .h(20.)
                })),
            )
            .on_layout_change(|s: &mut State, next, _| s.layout = next);
        for p in &s.layout.panels {
            let content = rows(&p.id, s.explicit);
            let tab = if p.id == "b" { "rows-b" } else { "rows" };
            ws = if s.bounded {
                ws.bounded_content(p.id.clone(), tab, content)
            } else {
                ws.content(p.id.clone(), tab, content)
            };
        }
        ws.build(&t)
    };
    col().w_full().h_full().child(out)
}
#[test]
fn bounded_viewport_is_finite_scrolls_and_resizes() {
    let mut h = Harness::new(state(true, false, false, false), view, (1280., 720.), false);
    let v = h.find("a-viewport").unwrap().rect;
    let first = h.find("a-row-0").unwrap().rect;
    println!("bounded={v:?} first={first:?}");
    assert!(v.h > 20. && v.h < 260. && first.y >= v.y && first.y + first.h <= v.y + v.h);
    h.wheel("a-viewport", -100.);
    h.frame(0.5);
    assert!(h.find("a-row-0").unwrap().rect.y < first.y);
    h.update(|s, _| s.layout.panels[0].rect.h += 80.);
    h.frame(1.);
    let resized = h.find("a-viewport").unwrap().rect;
    assert!(resized.h > v.h + 60., "not resized: {resized:?}");
    h.press("ws-panel-a-tabs-tab-legacy");
    h.frame(0.1);
    assert!(h.find("a-viewport").is_none());
    h.press("ws-panel-a-tabs-tab-rows");
    h.frame(0.1);
    assert!(h.find("a-viewport").unwrap().rect.h > 20.);
    h.press("ws-panel-a-tabs-tab-legacy");
    h.frame(0.1);
    let legacy = h.find("legacy-0").unwrap().rect;
    h.wheel("legacy-0", -100.);
    h.frame(0.5);
    assert!(h.find("legacy-0").unwrap().rect.y < legacy.y);
}
#[test]
fn default_legacy_and_explicit_control_preserved() {
    for (b, e, d) in [
        (false, false, false),
        (false, true, false),
        (false, false, true),
    ] {
        let h = Harness::new(state(b, e, d, false), view, (1280., 720.), false);
        let v = h.find("a-viewport").unwrap().rect;
        println!("control {e}/{d}: {v:?}");
        if !e && !d {
            assert!(v.h <= 1.);
        } else {
            assert!(v.h > 20.);
        }
    }
}
#[test]
fn grouped_members_mount_only_active_bounded_panel() {
    let mut h = Harness::new(state(true, false, false, true), view, (1280., 720.), false);
    assert!(h.find("a-viewport").unwrap().rect.h > 20.);
    assert!(h.find("b-viewport").is_none());
    h.press("ws-group-member-b");
    h.frame(0.1);
    assert!(h.find("b-viewport").unwrap().rect.h > 20.);
    assert!(h.find("a-viewport").is_none());
}
