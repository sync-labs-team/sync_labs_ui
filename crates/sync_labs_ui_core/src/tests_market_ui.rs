use super::{series_view::*, workspace_layout::*};
fn rect(x: f32, y: f32, w: f32, h: f32) -> WorkspaceRect {
    WorkspaceRect { x, y, w, h }
}
fn fixture() -> WorkspaceLayout {
    WorkspaceLayout {
        panels: vec![
            PanelFrame::new(
                "a",
                "First",
                rect(10., 10., 300., 200.),
                vec![TabMeta::new("a1", "Alpha"), TabMeta::new("a2", "Beta")],
            ),
            PanelFrame::new(
                "b",
                "Second",
                rect(320., 10., 300., 200.),
                vec![TabMeta::new("b1", "Gamma")],
            ),
        ],
        active_panel: Some("a".into()),
        locked: false,
    }
}
#[test]
fn layout_move_resize_bounds_and_lock_atomic() {
    let original = fixture();
    let bounds = rect(0., 0., 640., 480.);
    let moved = apply_layout_edit(
        &original,
        WorkspaceEdit::Move {
            panel: "a".into(),
            dx: 5000.,
            dy: 5000.,
        },
        bounds,
    )
    .unwrap();
    assert_eq!(moved.panels[0].rect, rect(340., 280., 300., 200.));
    for handle in ResizeHandle::ALL {
        let x = apply_layout_edit(
            &original,
            WorkspaceEdit::Resize {
                panel: "a".into(),
                handle,
                dx: 9000.,
                dy: -9000.,
            },
            bounds,
        )
        .unwrap();
        assert!(validate_layout(&x, bounds).is_ok());
    }
    assert!(
        apply_layout_edit(
            &original,
            WorkspaceEdit::Move {
                panel: "a".into(),
                dx: f32::NAN,
                dy: 0.
            },
            bounds
        )
        .is_err()
    );
    assert_eq!(original, fixture());
    let locked = apply_layout_edit(&original, WorkspaceEdit::SetLocked(true), bounds).unwrap();
    assert!(
        apply_layout_edit(
            &locked,
            WorkspaceEdit::Move {
                panel: "a".into(),
                dx: 1.,
                dy: 0.
            },
            bounds
        )
        .is_err()
    );
}
#[test]
fn layout_dock_max_restore_group_hide_and_tab() {
    let bounds = rect(0., 0., 640., 480.);
    let mut state = fixture();
    let before = state.panels[0].rect;
    for target in [
        DockTarget::Left,
        DockTarget::Right,
        DockTarget::Top,
        DockTarget::Bottom,
    ] {
        state = apply_layout_edit(
            &state,
            WorkspaceEdit::Dock {
                panel: "a".into(),
                target,
            },
            bounds,
        )
        .unwrap();
        let docked = state.panels[0].rect;
        state = apply_layout_edit(
            &state,
            WorkspaceEdit::Maximize { panel: "a".into() },
            bounds,
        )
        .unwrap();
        assert_eq!(state.panels[0].rect, bounds);
        state = apply_layout_edit(&state, WorkspaceEdit::Restore { panel: "a".into() }, bounds)
            .unwrap();
        assert_eq!(state.panels[0].rect, docked);
        state = apply_layout_edit(
            &state,
            WorkspaceEdit::Dock {
                panel: "a".into(),
                target: DockTarget::Free,
            },
            bounds,
        )
        .unwrap();
        assert_eq!(state.panels[0].rect, before);
    }
    state = apply_layout_edit(
        &state,
        WorkspaceEdit::Group {
            panel: "a".into(),
            target: Some("b".into()),
        },
        bounds,
    )
    .unwrap();
    assert_eq!(state.panels[0].group, state.panels[1].group);
    assert_eq!(state.panels[0].rect, state.panels[1].rect);
    state = apply_layout_edit(
        &state,
        WorkspaceEdit::SelectTab {
            panel: "a".into(),
            tab: "a2".into(),
        },
        bounds,
    )
    .unwrap();
    assert_eq!(state.panels[0].active_tab.as_deref(), Some("a2"));
    state = apply_layout_edit(&state, WorkspaceEdit::Hide { panel: "a".into() }, bounds).unwrap();
    assert_eq!(state.active_panel.as_deref(), Some("b"));
    state = apply_layout_edit(&state, WorkspaceEdit::Open { panel: "a".into() }, bounds).unwrap();
    assert_eq!(state.active_panel.as_deref(), Some("a"));
}
#[test]
fn preset_validation_and_narrow_fit_are_atomic() {
    let state = fixture();
    let bounds = rect(0., 0., 640., 480.);
    let tiny = rect(0., 0., 180., 130.);
    let fitted = apply_layout_edit(&state, WorkspaceEdit::FitBounds, tiny).unwrap();
    assert!(validate_layout(&fitted, tiny).is_ok());
    let mut bad = state.clone();
    bad.panels[1].id = "a".into();
    assert!(validate_layout(&bad, bounds).is_err());
    assert!(
        validate_preset(
            &WorkspacePreset {
                id: "p".into(),
                name: " ".into(),
                layout: state.clone()
            },
            bounds
        )
        .is_err()
    );
    assert!(
        validate_preset(
            &WorkspacePreset {
                id: "p".into(),
                name: "Layout demo".into(),
                layout: state
            },
            bounds
        )
        .is_ok()
    );
}
#[test]
fn series_validation_rejects_invalid_bars_and_keeps_zero_volume() {
    let mut b = OhlcBar {
        id: "a".into(),
        time_label: "T1".into(),
        open: 2.,
        high: 4.,
        low: 1.,
        close: 3.,
        volume: Some(0.),
    };
    assert!(validate_ohlc(&b));
    assert_eq!(valid_volume(b.volume), Some(0.));
    b.high = 2.;
    assert!(!validate_ohlc(&b));
    b.high = f64::INFINITY;
    assert!(!validate_ohlc(&b));
    assert_eq!(valid_volume(Some(-1.)), None);
}
#[test]
fn chart_window_pan_zoom_clamps_and_layer_invalid() {
    let w = ChartWindow { start: 3, end: 7 };
    assert_eq!(w.pan(100, 10), ChartWindow { start: 6, end: 10 });
    assert_eq!(w.pan(-100, 10), ChartWindow { start: 0, end: 4 });
    assert_eq!(w.zoom(-100, 10).end - w.zoom(-100, 10).start, 1);
    assert_eq!(w.zoom(100, 10), ChartWindow { start: 0, end: 10 });
    assert_eq!(w.clamp(0), ChartWindow { start: 0, end: 0 });
    assert!(!valid_anchors(&[[0., f64::NAN]]));
    assert!(valid_anchors(&[[0., 0.], [1., 1.]]));
}

#[test]
fn grouping_docked_restore_preserves_membership_and_rejects_inconsistent_preset() {
    let b = rect(0., 0., 640., 480.);
    let initial = fixture();
    let dock = apply_layout_edit(
        &initial,
        WorkspaceEdit::Dock {
            panel: "b".into(),
            target: DockTarget::Right,
        },
        b,
    )
    .unwrap();
    let grouped = apply_layout_edit(
        &dock,
        WorkspaceEdit::Group {
            panel: "a".into(),
            target: Some("b".into()),
        },
        b,
    )
    .unwrap();
    let group = grouped.panels[0].group.clone();
    let restored =
        apply_layout_edit(&grouped, WorkspaceEdit::Restore { panel: "a".into() }, b).unwrap();
    assert_eq!(restored.panels[0].group, group);
    assert_eq!(restored.panels[1].group, group);
    assert_eq!(restored.panels[0].rect, restored.panels[1].rect);
    let mut wrong = restored.clone();
    wrong.panels[1].rect.x -= 8.;
    assert!(validate_layout(&wrong, b).is_err());
    assert!(
        validate_preset(
            &WorkspacePreset {
                id: "bad".into(),
                name: "Bad".into(),
                layout: wrong
            },
            b
        )
        .is_err()
    );
}
#[test]
fn group_identity_does_not_reuse_an_existing_detached_target_id() {
    let b = rect(0., 0., 640., 480.);
    let mut initial = fixture();
    initial.panels.push(PanelFrame::new(
        "c",
        "C",
        rect(0., 250., 300., 200.),
        vec![],
    ));
    initial.panels[2].group = Some("group-b".into());
    let grouped = apply_layout_edit(
        &initial,
        WorkspaceEdit::Group {
            panel: "a".into(),
            target: Some("b".into()),
        },
        b,
    )
    .unwrap();
    assert_ne!(grouped.panels[0].group, grouped.panels[2].group);
}
#[test]
fn selecting_a_different_panel_restores_maximized_previous_group() {
    let b = rect(0., 0., 640., 480.);
    let initial = fixture();
    let max =
        apply_layout_edit(&initial, WorkspaceEdit::Maximize { panel: "a".into() }, b).unwrap();
    let next =
        apply_layout_edit(&max, WorkspaceEdit::SelectPanel { panel: "b".into() }, b).unwrap();
    assert_eq!(next.active_panel.as_deref(), Some("b"));
    assert!(!next.panels[0].maximized);
    assert_eq!(next.panels[0].rect, initial.panels[0].rect);
}

#[test]
fn layer_kind_requires_valid_anchor_cardinality() {
    assert!(!valid_layer_anchors(LayerKind::Line, &[[0., 0.]]));
    assert!(!valid_layer_anchors(LayerKind::Area, &[[0., 0.], [1., 1.]]));
    assert!(!valid_layer_anchors(LayerKind::Rect, &[[0., 0.]]));
    assert!(valid_layer_anchors(LayerKind::Rect, &[[0., 0.], [1., 1.]]));
    assert!(valid_layer_anchors(LayerKind::Text, &[[0.5, 0.5]]));
    assert!(!valid_layer_anchors(
        LayerKind::Text,
        &[[0.5, 0.5], [0., 0.]]
    ));
}
#[test]
fn hover_uses_padded_plot_domain() {
    let padding = 8. / 400.;
    assert_eq!(sample_at_plot_x(8., 400., padding, 10), Some(0));
    assert_eq!(sample_at_plot_x(47., 400., padding, 10), Some(1));
    assert_eq!(sample_at_plot_x(391., 400., padding, 10), Some(9));
    assert_eq!(sample_at_plot_x(0., 0., padding, 10), None);
    assert_eq!(sample_at_plot_x(1., 400., padding, 0), None);
    assert_eq!(sample_at_plot_x(f64::NAN, 400., padding, 10), None);
}

#[test]
fn preset_rejects_noncanonical_latent_dock_and_valid_dock_restores_free() {
    let bounds = rect(0., 0., 640., 480.);
    let initial = fixture();
    let docked = apply_layout_edit(
        &initial,
        WorkspaceEdit::Dock {
            panel: "a".into(),
            target: DockTarget::Right,
        },
        bounds,
    )
    .unwrap();
    let max = apply_layout_edit(
        &docked,
        WorkspaceEdit::Maximize { panel: "a".into() },
        bounds,
    )
    .unwrap();
    let mut preset = WorkspacePreset {
        id: "max".into(),
        name: "Max".into(),
        layout: max.clone(),
    };
    assert!(validate_preset(&preset, bounds).is_ok());
    preset.layout.panels[0].restore.as_mut().unwrap().rect = initial.panels[0].rect;
    assert!(validate_preset(&preset, bounds).is_err());
    let mut bad = docked.clone();
    bad.panels[0].restore.as_mut().unwrap().dock = DockTarget::Right;
    assert!(validate_layout(&bad, bounds).is_err());
    let restored = apply_layout_edit(
        &max,
        WorkspaceEdit::SelectPanel { panel: "b".into() },
        bounds,
    )
    .unwrap();
    assert_eq!(restored.panels[0].rect, docked.panels[0].rect);
    let free = apply_layout_edit(
        &restored,
        WorkspaceEdit::Dock {
            panel: "a".into(),
            target: DockTarget::Free,
        },
        bounds,
    )
    .unwrap();
    assert_eq!(free.panels[0].dock, DockTarget::Free);
    assert_eq!(free.panels[0].rect, initial.panels[0].rect);
    assert!(free.panels[0].restore.is_none());
}
