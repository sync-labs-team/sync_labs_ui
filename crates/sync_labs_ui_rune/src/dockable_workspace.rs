use crate::button::{act, ring};
use crate::theme::{colour, text_style};
use crate::{Button, Dialog, NavItem, Node, Surface, Tabs, Theme, Tx};
use rune as r;
use std::{
    any::Any,
    collections::{HashMap, HashSet},
    rc::Rc,
};
pub use sync_labs_ui_core::workspace_layout::{
    DockTarget, LayoutError, PanelFrame, PresetAction, ResizeHandle, RestoreFrame, TabMeta,
    WorkspaceEdit, WorkspaceLayout, WorkspacePreset, WorkspaceRect, apply_layout_edit,
    separate_group_member, split_adjacent, validate_layout, validate_preset,
};
use sync_labs_ui_tokens as tok;

type PreviewFn = Rc<dyn Fn(&mut dyn Any, Option<WorkspaceLayout>, &mut Tx<'_>)>;
struct Preview(PreviewFn);
type TabWire = Rc<dyn Fn(Tabs, String, Vec<String>, Rc<WorkspaceLayout>, WorkspaceRect) -> Tabs>;
type TabPick = Rc<dyn Fn(Tabs, String, Vec<String>) -> Tabs>;
type GestureWire<E> = Rc<
    dyn Fn(
        E,
        String,
        Option<ResizeHandle>,
        Rc<WorkspaceLayout>,
        WorkspaceRect,
        Option<Rc<Preview>>,
    ) -> E,
>;
type PressWire<E> =
    Rc<dyn Fn(E, WorkspaceEdit, Rc<WorkspaceLayout>, WorkspaceRect, Option<String>) -> E>;
type CloseWire<E> = Rc<dyn Fn(E, String, Option<String>) -> E>;
struct ToolbarOverflow<'a> {
    layer: &'a mut Vec<Node>,
    label: String,
    open: bool,
    opener: Box<dyn Fn(Button) -> Button>,
    dialog: Box<dyn Fn(Dialog) -> Dialog>,
}
struct LayoutWire {
    tab: TabWire,
    press: PressWire<r::El>,
    gesture: GestureWire<r::El>,
    proposal: Rc<dyn Fn(r::El, WorkspaceLayout, Option<String>) -> r::El>,
}
fn direction(key: &r::Key) -> Option<(f32, f32)> {
    match key {
        r::Key::Left => Some((-8., 0.)),
        r::Key::Right => Some((8., 0.)),
        r::Key::Up => Some((0., -8.)),
        r::Key::Down => Some((0., 8.)),
        _ => None,
    }
}
fn edit(panel: String, handle: Option<ResizeHandle>, dx: f32, dy: f32) -> WorkspaceEdit {
    match handle {
        Some(handle) => WorkspaceEdit::Resize {
            panel,
            handle,
            dx,
            dy,
        },
        None => WorkspaceEdit::Move { panel, dx, dy },
    }
}
/// App-supplied names for workspace commands. The default preserves the original English labels.
/// `group`, `preview_preset`, `restore_preset` and `delete_preset` are prefixes followed by a
/// space and the app's panel or preset name. Panel/tab names and layout status are separate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceLabels {
    pub lock: String,
    pub unlock: String,
    pub free: String,
    pub dock_left: String,
    pub dock_right: String,
    pub dock_top: String,
    pub dock_bottom: String,
    pub maximize: String,
    pub restore: String,
    pub ungroup: String,
    pub group: String,
    pub hide: String,
    pub close: String,
    pub save_preset: String,
    pub preview_preset: String,
    pub restore_preset: String,
    pub delete_preset: String,
}
impl Default for WorkspaceLabels {
    fn default() -> Self {
        Self {
            lock: "Lock".into(),
            unlock: "Unlock".into(),
            free: "Free".into(),
            dock_left: "Dock left".into(),
            dock_right: "Dock right".into(),
            dock_top: "Dock top".into(),
            dock_bottom: "Dock bottom".into(),
            maximize: "Maximize".into(),
            restore: "Restore".into(),
            ungroup: "Ungroup".into(),
            group: "Group".into(),
            hide: "Hide".into(),
            close: "Close".into(),
            save_preset: "Save preset".into(),
            preview_preset: "Preview".into(),
            restore_preset: "Restore".into(),
            delete_preset: "Delete".into(),
        }
    }
}
const DEFAULT_BOUNDS: WorkspaceRect = WorkspaceRect {
    x: 0.,
    y: 0.,
    w: 900.,
    h: 480.,
};

/// A generic dockable desktop workspace. The app owns committed frames, tab contents, previews and
/// named presets. Pointer gestures propose geometry only; Escape cancels the current gesture.
/// ```
/// use sync_labs_ui_rune::{DockableWorkspace,WorkspaceLayout,Theme,Accent};
/// let _=DockableWorkspace::new("layout","Workspace",&WorkspaceLayout::default()).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct DockableWorkspace<'a> {
    key: String,
    label: String,
    layout: &'a WorkspaceLayout,
    bounds: Option<WorkspaceRect>,
    compact: bool,
    fit_toolbar: bool,
    target_splits: bool,
    labels: WorkspaceLabels,
    content: HashMap<(String, String), (Node, bool)>,
    preview: Option<&'a WorkspaceLayout>,
    presets: &'a [WorkspacePreset],
    preset_name: String,
    wire: Option<LayoutWire>,
    preview_wire: Option<Rc<Preview>>,
    tab: Option<TabPick>,
    focus: Option<Rc<dyn Fn(r::El, String) -> r::El>>,
    close: Option<CloseWire<r::El>>,
    preset: Option<Rc<dyn Fn(Button, PresetAction) -> Button>>,
}
impl<'a> DockableWorkspace<'a> {
    /// Uses a 900 × 480 point default canvas if `bounds` is omitted. If fitting would
    /// change the host-provided geometry, the workspace displays an alert requesting explicit
    /// bounds. Provide the actual container bounds for responsive layouts.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        layout: &'a WorkspaceLayout,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            layout,
            bounds: None,
            compact: false,
            fit_toolbar: false,
            target_splits: false,
            labels: WorkspaceLabels::default(),
            content: HashMap::new(),
            preview: None,
            presets: &[],
            preset_name: String::new(),
            wire: None,
            preview_wire: None,
            tab: None,
            focus: None,
            close: None,
            preset: None,
        }
    }
    /// The host-owned canvas bounds in logical points. Rendering fits panel and restore
    /// geometry to these bounds without mutating the supplied layout.
    pub fn bounds(mut self, b: WorkspaceRect) -> Self {
        self.bounds = Some(b);
        self
    }
    pub fn compact(mut self, on: bool) -> Self {
        self.compact = on;
        self
    }
    /// Replace command labels independently of layout and spacing. Blank labels fall back to
    /// their defaults so commands always have accessible names.
    pub fn labels(mut self, mut labels: WorkspaceLabels) -> Self {
        let defaults = WorkspaceLabels::default();
        for (label, default) in [
            (&mut labels.lock, defaults.lock),
            (&mut labels.unlock, defaults.unlock),
            (&mut labels.free, defaults.free),
            (&mut labels.dock_left, defaults.dock_left),
            (&mut labels.dock_right, defaults.dock_right),
            (&mut labels.dock_top, defaults.dock_top),
            (&mut labels.dock_bottom, defaults.dock_bottom),
            (&mut labels.maximize, defaults.maximize),
            (&mut labels.restore, defaults.restore),
            (&mut labels.ungroup, defaults.ungroup),
            (&mut labels.group, defaults.group),
            (&mut labels.hide, defaults.hide),
            (&mut labels.close, defaults.close),
            (&mut labels.save_preset, defaults.save_preset),
            (&mut labels.preview_preset, defaults.preview_preset),
            (&mut labels.restore_preset, defaults.restore_preset),
            (&mut labels.delete_preset, defaults.delete_preset),
        ] {
            if label.trim().is_empty() {
                *label = default;
            }
        }
        self.labels = labels;
        self
    }
    /// Fit command buttons to their labels, wrapping the toolbar as necessary. The default
    /// preserves fixed command widths. This does not change compact panel layout.
    pub fn fit_toolbar(mut self, on: bool) -> Self {
        self.fit_toolbar = on;
        self
    }
    /// Enable explicit 50/50 splits against named target panels and non-overlapping ungroup
    /// in the noncompact workspace. Default off; the original Free and Dock actions are unchanged.
    /// Split geometry remains independently movable/resizable; later moves may overlap.
    /// ```
    /// use sync_labs_ui_rune::{DockableWorkspace, WorkspaceLayout, Theme, Accent};
    /// let layout = WorkspaceLayout::default();
    /// let _ = DockableWorkspace::new("sensors", "Sensors", &layout)
    ///     .target_splits(true).build(&Theme::new(false, Accent::Blue));
    /// ```
    pub fn target_splits(mut self, on: bool) -> Self {
        self.target_splits = on;
        self
    }
    /// Content uses the legacy outer scroll, suited to naturally sized children.
    pub fn content(mut self, panel: impl Into<String>, tab: impl Into<String>, node: Node) -> Self {
        self.content
            .insert((panel.into(), tab.into()), (node, false));
        self
    }

    /// Opt in to a bounded content viewport for a panel/tab. The child receives the remaining
    /// panel height after workspace chrome, and owns its own scrolling. Other tabs keep the
    /// legacy outer scroll; calling either method again for the same IDs replaces the prior mode.
    /// Use a flex child with `h_full()` and an inner `grow(1.).scroll_y()` for a fixed header
    /// followed by a scrolling body.
    ///
    /// ```
    /// use sync_labs_ui_rune::{DockableWorkspace, WorkspaceLayout, Theme, Accent, col, text};
    /// let layout = WorkspaceLayout::default();
    /// let content = col().h_full().child(text("Header")).child(col().grow(1.).scroll_y());
    /// let _ = DockableWorkspace::new("workspace", "Panels", &layout)
    ///     .bounded_content("panel", "tab", content).build(&Theme::new(false, Accent::Blue));
    /// ```
    pub fn bounded_content(
        mut self,
        panel: impl Into<String>,
        tab: impl Into<String>,
        node: Node,
    ) -> Self {
        self.content
            .insert((panel.into(), tab.into()), (node, true));
        self
    }
    pub fn preview(mut self, layout: Option<&'a WorkspaceLayout>) -> Self {
        self.preview = layout;
        self
    }
    pub fn presets(mut self, presets: &'a [WorkspacePreset]) -> Self {
        self.presets = presets;
        self
    }
    pub fn preset_name(mut self, name: impl Into<String>) -> Self {
        self.preset_name = name.into();
        self
    }
    pub fn on_layout_preview<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<WorkspaceLayout>, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.preview_wire = Some(Rc::new(Preview(Rc::new(move |s, p, tx| {
            if let Some(s) = s.downcast_mut::<S>() {
                f(s, p, tx)
            }
        }))));
        self
    }
    pub fn on_layout_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, WorkspaceLayout, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        let tab = f.clone();
        let press = f.clone();
        let gesture = f.clone();
        let proposal = f.clone();
        let prefix = self.key.clone();
        self.wire = Some(LayoutWire {
            tab: Rc::new(move |tabs, panel, ids, layout, bounds| {
                let f = tab.clone();
                tabs.on_pick(move |s: &mut S, i, tx| {
                    if let Some(id) = ids.get(i)
                        && let Ok(new) = apply_layout_edit(
                            &layout,
                            WorkspaceEdit::SelectTab {
                                panel: panel.clone(),
                                tab: id.clone(),
                            },
                            bounds,
                        )
                    {
                        f(s, new, tx)
                    }
                })
            }),
            press: Rc::new(move |el, action, layout, bounds, modal_focus| {
                let f = press.clone();
                let prefix = prefix.clone();
                act(move |s: &mut S, tx| {
                    if let Ok(layout) = apply_layout_edit(&layout, action.clone(), bounds) {
                        let focus = layout.active_panel.clone();
                        f(s, layout, tx);
                        if matches!(
                            action,
                            WorkspaceEdit::Hide { .. }
                                | WorkspaceEdit::Close { .. }
                                | WorkspaceEdit::Open { .. }
                                | WorkspaceEdit::SelectPanel { .. }
                        ) {
                            if let Some(key) = &modal_focus {
                                tx.focus(key);
                            } else if let Some(id) = focus {
                                tx.focus_when_shown(&format!("{prefix}-panel-{id}-title"))
                            } else {
                                tx.focus(&format!("{prefix}-lock"));
                            }
                        }
                    }
                })
                .apply(el)
            }),
            proposal: Rc::new(move |el, next, modal_focus| {
                let f = proposal.clone();
                act(move |s: &mut S, tx| {
                    f(s, next.clone(), tx);
                    if let Some(key) = &modal_focus {
                        tx.focus(key);
                    }
                })
                .apply(el)
            }),
            gesture: Rc::new(move |el, panel, handle, layout, bounds, preview| {
                let f = gesture.clone();
                let g = f.clone();
                let p = panel.clone();
                let l = layout.clone();
                let key_preview = preview.clone();
                el.on_drag(move |s: &mut S, d, tx| {
                    let mut tx = Tx::new(tx);
                    match d.phase {
                        r::Phase::Down => {}
                        r::Phase::Move => {
                            if let Some(preview) = &preview {
                                let proposed = apply_layout_edit(
                                    &layout,
                                    edit(panel.clone(), handle, d.dx, d.dy),
                                    bounds,
                                )
                                .ok();
                                (preview.0)(s, proposed, &mut tx)
                            }
                        }
                        r::Phase::Up => {
                            if let Some(preview) = &preview {
                                (preview.0)(s, None, &mut tx)
                            }
                            if !d.cancelled()
                                && (d.dx.abs() > 1. || d.dy.abs() > 1.)
                                && let Ok(new) = apply_layout_edit(
                                    &layout,
                                    edit(panel.clone(), handle, d.dx, d.dy),
                                    bounds,
                                )
                            {
                                f(s, new, &mut tx)
                            }
                        }
                    }
                })
                .on_key(move |s: &mut S, ev, tx| {
                    if ev.key == r::Key::Escape {
                        if let Some(preview) = &key_preview {
                            (preview.0)(s, None, &mut Tx::new(tx));
                        }
                        return false;
                    }
                    let Some((dx, dy)) = direction(&ev.key) else {
                        return false;
                    };
                    let resize = if ev.mods.shift && handle.is_none() {
                        Some(ResizeHandle::BottomRight)
                    } else {
                        handle
                    };
                    if let Ok(new) = apply_layout_edit(&l, edit(p.clone(), resize, dx, dy), bounds)
                    {
                        g(s, new, &mut Tx::new(tx))
                    }
                    true
                })
            }),
        });
        self
    }
    pub fn on_tab_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.tab = Some(Rc::new(move |tabs, panel, ids| {
            let f = f.clone();
            tabs.on_pick(move |s: &mut S, i, tx| {
                if let Some(id) = ids.get(i) {
                    f(s, panel.clone(), id.clone(), tx)
                }
            })
        }));
        self
    }
    pub fn on_focus<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.focus = Some(Rc::new(move |el, id| {
            let f = f.clone();
            el.on_focus_within_change(move |s: &mut S, on, tx| {
                if on {
                    f(s, id.clone(), &mut Tx::new(tx))
                }
            })
        }));
        self
    }
    pub fn on_close<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.close = Some(Rc::new(move |el, id, modal_focus| {
            let f = f.clone();
            act(move |s: &mut S, tx| {
                f(s, id.clone(), tx);
                if let Some(key) = &modal_focus {
                    tx.focus(key);
                }
            })
            .apply(el)
        }));
        self
    }
    pub fn on_preset<S: 'static>(
        mut self,
        f: impl Fn(&mut S, PresetAction, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.preset = Some(Rc::new(move |b, a| {
            let f = f.clone();
            b.on_press(move |s: &mut S, tx| f(s, a.clone(), tx))
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        self.build_inner(t, None)
    }
    /// Opt into a single workspace command strip and scrollable command dialog. Panel geometry
    /// and the `compact` panel mode are unchanged. The host owns `open` and closes or invalidates
    /// it when replacing the workspace; compose `layer` with the app's normal root overlays.
    /// ```
    /// use sync_labs_ui_rune::{DockableWorkspace, WorkspaceLayout, Theme, Accent};
    /// let layout = WorkspaceLayout::default();
    /// let mut layer = vec![];
    /// let _ = DockableWorkspace::new("ws", "Sensors", &layout).build_condensed_toolbar(
    ///     &Theme::new(false, Accent::Blue), &mut layer, "Panels and layout", false,
    ///     |open: &mut bool, value, _| *open = value);
    /// ```
    pub fn build_condensed_toolbar<S: 'static>(
        self,
        t: &Theme,
        layer: &mut Vec<Node>,
        overflow_label: &str,
        open: bool,
        set_open: impl Fn(&mut S, bool, &mut Tx<'_>) + 'static,
    ) -> Node {
        let set_open = Rc::new(set_open);
        let opener = set_open.clone();
        let label = if overflow_label.trim().is_empty() {
            "Workspace commands".into()
        } else {
            overflow_label.into()
        };
        self.build_inner(
            t,
            Some(ToolbarOverflow {
                layer,
                label,
                open,
                opener: Box::new(move |b| {
                    let f = opener.clone();
                    b.on_press(move |s: &mut S, tx| f(s, true, tx))
                }),
                dialog: Box::new(move |d| {
                    let f = set_open.clone();
                    d.on_close(move |s: &mut S, tx| f(s, false, tx))
                }),
            }),
        )
    }
    fn build_inner(mut self, t: &Theme, overflow: Option<ToolbarOverflow<'_>>) -> Node {
        let q = t.tone();
        let key = self.key;
        let mut root = r::col()
            .key(key.clone())
            .role("group")
            .label(self.label.clone())
            .w_full()
            .gap(tok::SPACE.s);
        if overflow.is_none() {
            root = root.child(
                r::text(self.label.clone())
                    .font(text_style(tok::TYPE.section))
                    .color(colour(q.text)),
            );
        }
        let bounds = self.bounds.unwrap_or(DEFAULT_BOUNDS);
        let Ok(fitted) = apply_layout_edit(self.layout, WorkspaceEdit::FitBounds, bounds) else {
            return Node::from_el(
                root.child(
                    r::text("Layout invalido")
                        .role("alert")
                        .color(colour(q.red_text)),
                ),
            );
        };
        if self.bounds.is_none() && fitted != *self.layout {
            return Node::from_el(root.child(
                r::text("Os limites padrão de 900 × 480 alterariam a geometria do layout. Informe os limites reais do contêiner com .bounds(...).")
                    .key(format!("{key}-bounds-required"))
                    .role("alert")
                    .color(colour(q.red_text))
                    .wrap_anywhere(),
            ));
        }
        let layout = Rc::new(fitted);
        let labels = &self.labels;
        let condensed = overflow.is_some();
        let show_commands = overflow.as_ref().is_none_or(|o| o.open);
        let fit_toolbar = self.fit_toolbar || condensed;
        let focus_in_dialog = overflow
            .as_ref()
            .filter(|o| o.open)
            .map(|_| format!("{key}-overflow-dialog-close"));
        let mut menu = r::col().w_full().gap(tok::SPACE.s);
        let outline = |el: r::El| el.border(1., colour(q.sep)).fill(colour(q.card));
        let fit = |button: Button, width| {
            let el = outline(button.fit_row(fit_toolbar).build(t).el);
            if fit_toolbar { el } else { el.w(width) }
        };
        let wire = |el: r::El, e: WorkspaceEdit, disabled: bool| {
            if !disabled && let Some(w) = &self.wire {
                (w.press)(
                    ring(el, t, 1.),
                    e,
                    layout.clone(),
                    bounds,
                    focus_in_dialog.clone(),
                )
            } else {
                el.disabled(true)
            }
        };
        let button = |id: &str, label: &str, e: WorkspaceEdit, disabled: bool| {
            wire(
                fit(Button::row(format!("{key}-{id}"), label), 120.),
                e,
                disabled,
            )
        };
        let target_splits = self.target_splits && !self.compact;
        let proposal_button =
            |id: &str, label: &str, next: Result<WorkspaceLayout, LayoutError>, fit_label| {
                let b = Button::row(format!("{key}-{id}"), label);
                let el = if fit_label {
                    outline(b.fit_row(true).build(t).el)
                } else {
                    fit(b, 120.)
                };
                if let (Ok(next), Some(w)) = (next, &self.wire) {
                    (w.proposal)(ring(el, t, 1.), next, focus_in_dialog.clone())
                } else {
                    el.disabled(true)
                }
            };
        let lock = button(
            "lock",
            if layout.locked {
                &labels.unlock
            } else {
                &labels.lock
            },
            WorkspaceEdit::SetLocked(!layout.locked),
            false,
        );
        let mut tools = r::row().w_full().flex_wrap().gap(tok::SPACE.xs);
        if let Some(o) = &overflow {
            let summary = layout
                .active_panel
                .as_ref()
                .and_then(|id| layout.panels.iter().find(|p| &p.id == id))
                .map_or_else(
                    || self.label.clone(),
                    |p| format!("{}: {}", self.label, p.label),
                );
            let opener = (o.opener)(
                Button::row(format!("{key}-overflow-open"), &o.label)
                    .fit_row(true)
                    .expanded(o.open)
                    .controls(format!("{key}-overflow-dialog")),
            )
            .build(t)
            .el;
            root = root.child(
                r::row()
                    .key(format!("{key}-toolbar"))
                    .w_full()
                    .flex_wrap()
                    .gap(tok::SPACE.xs)
                    .center_y()
                    .child(
                        r::text(summary)
                            .font(text_style(tok::TYPE.section))
                            .color(colour(q.text))
                            .grow(1.)
                            .shrink()
                            .min_w(0.)
                            .truncate(),
                    )
                    .child(lock)
                    .child(opener),
            );
        } else {
            tools = tools.child(lock);
        }
        for p in layout.panels.iter().filter(|_| show_commands) {
            let id = p.id.clone();
            let e = if p.hidden {
                WorkspaceEdit::Open { panel: id.clone() }
            } else {
                WorkspaceEdit::SelectPanel { panel: id.clone() }
            };
            tools = tools.child(button(
                &format!("choose-{id}"),
                &p.label,
                e,
                p.hidden && layout.locked,
            ));
        }
        if condensed {
            menu = menu.child(tools);
        } else {
            root = root.child(tools);
        }
        if let Some(p) = layout
            .active_panel
            .as_ref()
            .filter(|_| show_commands)
            .and_then(|id| layout.panels.iter().find(|p| &p.id == id))
        {
            let id = p.id.clone();
            let mut actions = r::row().w_full().flex_wrap().gap(tok::SPACE.xs);
            for (suffix, label, target) in [
                ("free", labels.free.as_str(), DockTarget::Free),
                ("left", labels.dock_left.as_str(), DockTarget::Left),
                ("right", labels.dock_right.as_str(), DockTarget::Right),
                ("top", labels.dock_top.as_str(), DockTarget::Top),
                ("bottom", labels.dock_bottom.as_str(), DockTarget::Bottom),
            ] {
                actions = actions.child(button(
                    suffix,
                    label,
                    WorkspaceEdit::Dock {
                        panel: id.clone(),
                        target,
                    },
                    layout.locked,
                ))
            }
            actions = actions.child(button(
                "maximize",
                if p.maximized {
                    &labels.restore
                } else {
                    &labels.maximize
                },
                if p.maximized {
                    WorkspaceEdit::Restore { panel: id.clone() }
                } else {
                    WorkspaceEdit::Maximize { panel: id.clone() }
                },
                layout.locked,
            ));
            if p.group.is_some() {
                actions = actions.child(if target_splits {
                    proposal_button(
                        "ungroup",
                        &labels.ungroup,
                        separate_group_member(&layout, &id, bounds),
                        false,
                    )
                } else {
                    button(
                        "ungroup",
                        &labels.ungroup,
                        WorkspaceEdit::Group {
                            panel: id.clone(),
                            target: None,
                        },
                        layout.locked,
                    )
                })
            }
            for other in layout
                .panels
                .iter()
                .filter(|other| !other.hidden && other.id != id)
            {
                actions = actions.child(button(
                    &format!("group-{}", other.id),
                    &format!("{} {}", labels.group, other.label),
                    WorkspaceEdit::Group {
                        panel: id.clone(),
                        target: Some(other.id.clone()),
                    },
                    layout.locked,
                ))
            }
            if target_splits {
                for other in layout.panels.iter().filter(|q| {
                    !q.hidden && q.id != id && (p.group.is_none() || p.group != q.group)
                }) {
                    for (suffix, label, side) in [
                        ("left", &labels.dock_left, DockTarget::Left),
                        ("right", &labels.dock_right, DockTarget::Right),
                        ("top", &labels.dock_top, DockTarget::Top),
                        ("bottom", &labels.dock_bottom, DockTarget::Bottom),
                    ] {
                        actions = actions.child(proposal_button(
                            &format!("split-{suffix}-{}", other.id),
                            &format!("{label}: {}", other.label),
                            split_adjacent(&layout, &id, &other.id, side, bounds),
                            true,
                        ));
                    }
                }
            }
            actions = actions.child(button(
                "hide",
                &labels.hide,
                WorkspaceEdit::Hide { panel: id.clone() },
                layout.locked,
            ));
            let close = fit(Button::row(format!("{key}-close"), &labels.close), 120.);
            let close = if layout.locked {
                close.disabled(true)
            } else if let Some(close_wire) = &self.close {
                close_wire(ring(close, t, 1.), id.clone(), focus_in_dialog.clone())
            } else {
                wire(close, WorkspaceEdit::Close { panel: id }, false)
            };
            if condensed {
                menu = menu.child(actions.child(close));
            } else {
                root = root.child(actions.child(close));
            }
        }
        let mut canvas = if self.compact {
            r::col().w_full().gap(tok::SPACE.s)
        } else {
            r::col()
                .size(bounds.w, bounds.h)
                .fill(colour(q.side))
                .radius(tok::RADIUS.card)
        };
        let mut visible: Vec<_> = layout.panels.iter().filter(|p| !p.hidden).collect();
        visible.sort_by_key(|p| layout.active_panel.as_ref() == Some(&p.id));
        let max = visible
            .iter()
            .find(|p| p.maximized && layout.active_panel.as_ref() == Some(&p.id))
            .map(|p| p.id.clone());
        let mut groups = HashSet::new();
        for p in visible.iter().copied() {
            if self.compact && layout.active_panel.as_ref().is_some_and(|id| id != &p.id) {
                continue;
            }
            if max.as_ref().is_some_and(|id| id != &p.id) {
                continue;
            }
            if let Some(group) = &p.group {
                if groups.contains(group) {
                    continue;
                }
                if let Some(active) = layout.active_panel.as_ref().and_then(|id| {
                    visible
                        .iter()
                        .find(|v| &v.id == id && v.group.as_ref() == Some(group))
                }) && active.id != p.id
                {
                    continue;
                }
                groups.insert(group.clone());
            }
            let prefix = format!("{key}-panel-{}", p.id);
            let selected = layout.active_panel.as_ref() == Some(&p.id);
            let mut title = r::row()
                .key(format!("{prefix}-title"))
                .role("button")
                .label(format!("Painel {}", p.label))
                .a11y_value(if selected { "Ativo" } else { "Inativo" })
                .w_full()
                .min_h(32.)
                .padding(tok::SPACE.s)
                .radius(tok::RADIUS.control)
                .fill(colour(if selected { q.fill2 } else { q.fill }))
                .child(
                    r::text(p.label.clone())
                        .font(text_style(tok::TYPE.callout_strong))
                        .color(colour(q.text))
                        .wrap(),
                );
            title = wire(
                title,
                WorkspaceEdit::SelectPanel {
                    panel: p.id.clone(),
                },
                false,
            );
            if !layout.locked
                && !self.compact
                && !p.maximized
                && let Some(w) = &self.wire
            {
                title = (w.gesture)(
                    title,
                    p.id.clone(),
                    None,
                    layout.clone(),
                    bounds,
                    self.preview_wire.clone(),
                )
            }
            let mut inner = r::col()
                .w_full()
                .h_full()
                .gap(tok::SPACE.xs)
                .padding(tok::SPACE.s)
                .child(title);
            if let Some(group) = &p.group {
                let mut choices = r::row().w_full().flex_wrap().gap(tok::SPACE.xs);
                for member in visible
                    .iter()
                    .filter(|member| member.group.as_ref() == Some(group))
                {
                    choices = choices.child(button(
                        &format!("group-member-{}", member.id),
                        &member.label,
                        WorkspaceEdit::SelectPanel {
                            panel: member.id.clone(),
                        },
                        false,
                    ))
                }
                inner = inner.child(choices);
            }
            let items: Vec<_> = p
                .tabs
                .iter()
                .map(|tab| NavItem::new(tab.id.clone(), tab.label.clone()))
                .collect();
            let active = p
                .active_tab
                .as_ref()
                .and_then(|id| p.tabs.iter().position(|t| &t.id == id));
            let bounded = active
                .and_then(|i| p.tabs.get(i))
                .and_then(|tab| self.content.get(&(p.id.clone(), tab.id.clone())))
                .is_some_and(|(_, bounded)| *bounded);
            let mut tabs = Tabs::new(
                format!("{prefix}-tabs"),
                format!("Abas {}", p.label),
                &items,
            )
            .selected(active)
            .outlined(true)
            .bounded_panel(bounded);
            for (i, tab) in p.tabs.iter().enumerate() {
                let (content, bounded_content) = self
                    .content
                    .remove(&(p.id.clone(), tab.id.clone()))
                    .unwrap_or_else(|| (crate::text("Sem conteudo"), false));
                let surface =
                    Surface::legacy_tile(format!("{prefix}-content-{i}"), content).build(t);
                let surface = if bounded_content {
                    surface.w_full().grow(1.).shrink().min_h(0.)
                } else {
                    surface
                };
                tabs = tabs.panel(i, surface);
            }
            if let Some(f) = &self.tab {
                tabs = f(
                    tabs,
                    p.id.clone(),
                    p.tabs.iter().map(|t| t.id.clone()).collect(),
                )
            } else if let Some(w) = &self.wire {
                tabs = (w.tab)(
                    tabs,
                    p.id.clone(),
                    p.tabs.iter().map(|t| t.id.clone()).collect(),
                    layout.clone(),
                    bounds,
                );
            }

            let viewport = r::col().w_full().grow(1.).shrink().min_h(0.);
            let viewport = if bounded {
                viewport
            } else {
                viewport.scroll(r::ScrollSpec {
                    stick_bottom: false,
                })
            };
            inner = inner.child(viewport.child(tabs.build(t).el));
            let mut panel = r::col()
                .key(prefix.clone())
                .role("group")
                .label(p.label.clone())
                .a11y_value(format!(
                    "{}, {} x {}",
                    if selected { "Ativo" } else { "Inativo" },
                    p.rect.w,
                    p.rect.h
                ))
                .radius(tok::RADIUS.card)
                .border(
                    if selected { 2. } else { 1. },
                    colour(if selected { q.accent_text } else { q.sep }),
                )
                .fill(colour(q.card))
                .clip_rounded(tok::RADIUS.card)
                .child(inner);
            panel = if self.compact {
                panel.w_full().h(420.)
            } else {
                panel
                    .absolute(p.rect.x - bounds.x, p.rect.y - bounds.y)
                    .size(p.rect.w, p.rect.h)
            };
            if let Some(f) = &self.focus {
                panel = f(panel, p.id.clone())
            }
            if !self.compact
                && !layout.locked
                && !p.maximized
                && p.rect.w >= 24.
                && p.rect.h >= 24.
                && let Some(w) = &self.wire
            {
                for (handle, name, x, y) in [
                    (ResizeHandle::Left, "left", 0., p.rect.h / 2. - 12.),
                    (
                        ResizeHandle::Right,
                        "right",
                        p.rect.w - 24.,
                        p.rect.h / 2. - 12.,
                    ),
                    (ResizeHandle::Top, "top", p.rect.w / 2. - 12., 0.),
                    (
                        ResizeHandle::Bottom,
                        "bottom",
                        p.rect.w / 2. - 12.,
                        p.rect.h - 24.,
                    ),
                    (ResizeHandle::TopLeft, "top-left", 0., 0.),
                    (ResizeHandle::TopRight, "top-right", p.rect.w - 24., 0.),
                    (ResizeHandle::BottomLeft, "bottom-left", 0., p.rect.h - 24.),
                    (
                        ResizeHandle::BottomRight,
                        "bottom-right",
                        p.rect.w - 24.,
                        p.rect.h - 24.,
                    ),
                ] {
                    let handle_el = r::el()
                        .key(format!("{prefix}-resize-{name}"))
                        .role("button")
                        .label(format!("Resize {} {name}", p.label))
                        .absolute(x.max(0.), y.max(0.))
                        .size(24., 24.)
                        .radius(tok::RADIUS.control)
                        .border(1., colour(q.sep));
                    panel = panel.child((w.gesture)(
                        ring(handle_el, t, 1.),
                        p.id.clone(),
                        Some(handle),
                        layout.clone(),
                        bounds,
                        self.preview_wire.clone(),
                    ));
                }
            }
            canvas = canvas.child(panel);
        }
        if visible.is_empty() {
            canvas = canvas.child(
                r::text("Nenhum painel visivel")
                    .role("status")
                    .color(colour(q.text2)),
            )
        }
        if !self.compact
            && let Some(preview) = self.preview.filter(|p| validate_layout(p, bounds).is_ok())
        {
            for p in preview.panels.iter().filter(|p| !p.hidden) {
                if layout
                    .panels
                    .iter()
                    .any(|old| old.id == p.id && old.rect != p.rect)
                {
                    canvas = canvas.child(
                        r::el()
                            .absolute(p.rect.x - bounds.x, p.rect.y - bounds.y)
                            .size(p.rect.w, p.rect.h)
                            .border(2., colour(q.accent_text))
                            .radius(tok::RADIUS.card)
                            .a11y_hidden(),
                    )
                }
            }
        }
        root = root.child(if self.compact {
            canvas
        } else {
            r::col().w_full().scroll_x().child(canvas)
        });
        if show_commands && let Some(f) = &self.preset {
            let mut presets = r::row().w_full().flex_wrap().gap(tok::SPACE.xs);
            let name = self.preset_name.trim();
            let save = f(
                Button::row(format!("{key}-preset-save"), &labels.save_preset)
                    .disabled(name.is_empty() || name.chars().count() > 80),
                PresetAction::Save {
                    name: name.into(),
                    layout: (*layout).clone(),
                },
            );
            presets = presets.child(fit(save, 130.));
            let mut seen = HashSet::new();
            for p in self.presets {
                if p.id.is_empty() || !seen.insert(&p.id) {
                    continue;
                }
                for (suffix, label, a) in [
                    (
                        "preview",
                        labels.preview_preset.as_str(),
                        PresetAction::Preview { id: p.id.clone() },
                    ),
                    (
                        "restore",
                        labels.restore_preset.as_str(),
                        PresetAction::Restore { id: p.id.clone() },
                    ),
                    (
                        "delete",
                        labels.delete_preset.as_str(),
                        PresetAction::Delete { id: p.id.clone() },
                    ),
                ] {
                    let invalid = suffix != "delete" && validate_preset(p, bounds).is_err();
                    presets = presets.child(fit(
                        f(
                            Button::row(
                                format!("{key}-preset-{}-{suffix}", p.id),
                                format!("{label} {}", p.name),
                            )
                            .disabled(invalid),
                            a,
                        ),
                        168.,
                    ));
                }
            }
            if condensed {
                menu = menu.child(presets);
            } else {
                root = root.child(presets);
            }
        }
        if let Some(o) = overflow.filter(|o| o.open) {
            let dialog_key = format!("{key}-overflow-dialog");
            let initial = layout
                .active_panel
                .as_ref()
                .filter(|_| self.wire.is_some())
                .map_or_else(
                    || format!("{dialog_key}-close"),
                    |id| format!("{key}-choose-{id}"),
                );
            (o.dialog)(
                Dialog::new(dialog_key, o.label)
                    .opener(format!("{key}-overflow-open"))
                    .initial_focus(initial)
                    .body(Node::from_el(menu)),
            )
            .build(t, o.layer);
        }
        Node::from_el(root)
    }
}

#[cfg(test)]
mod flex_tests {
    use super::*;
    use crate::{Accent, Ctx, col, testing::Harness, text};
    const BOUNDS: WorkspaceRect = WorkspaceRect {
        x: 0.,
        y: 0.,
        w: 900.,
        h: 720.,
    };
    #[derive(Clone)]
    struct State {
        layout: WorkspaceLayout,
        flex: bool,
        commits: usize,
        preview: Option<WorkspaceLayout>,
    }
    fn state(flex: bool) -> State {
        State {
            layout: WorkspaceLayout {
                panels: vec![
                    PanelFrame::new(
                        "a",
                        "Temperature",
                        WorkspaceRect {
                            x: 0.,
                            y: 100.,
                            w: 300.,
                            h: 450.,
                        },
                        vec![TabMeta::new("sensor-a", "Sensor A")],
                    ),
                    PanelFrame::new(
                        "b",
                        "Humidity",
                        WorkspaceRect {
                            x: 350.,
                            y: 0.,
                            w: 400.,
                            h: 300.,
                        },
                        vec![TabMeta::new("sensor-b", "Sensor B")],
                    ),
                    PanelFrame::new(
                        "c",
                        "Pressure",
                        WorkspaceRect {
                            x: 500.,
                            y: 350.,
                            w: 350.,
                            h: 300.,
                        },
                        vec![TabMeta::new("sensor-c", "Sensor C")],
                    ),
                ],
                active_panel: Some("a".into()),
                locked: false,
            },
            flex,
            commits: 0,
            preview: None,
        }
    }
    fn view(s: &State, cx: &Ctx) -> Node {
        col().w_full().h_full().scroll_y().key("scroll").child(
            DockableWorkspace::new("ws", "Sensors", &s.layout)
                .bounds(BOUNDS)
                .target_splits(s.flex)
                .preview(s.preview.as_ref())
                .content("a", "sensor-a", text("Temperature sample"))
                .content("b", "sensor-b", text("Humidity sample"))
                .content("c", "sensor-c", text("Pressure sample"))
                .on_layout_change(|s: &mut State, next, _| {
                    s.layout = next;
                    s.commits += 1;
                })
                .on_layout_preview(|s: &mut State, next, _| s.preview = next)
                .build(&Theme::new(cx.system_dark, Accent::Blue)),
        )
    }
    #[test]
    fn flex_target_controls_and_ungroup_are_explicit_and_atomic() {
        let mut h = Harness::new(state(true), view, (1280., 900.), false);
        let key = "ws-split-left-b";
        let ax = h.a11y(key).unwrap();
        assert_eq!(ax["name"], "Dock left: Humidity");
        assert_eq!(ax["role"], "button");
        assert!(
            ax["actions"]
                .as_array()
                .unwrap()
                .iter()
                .any(|x| x == "click")
        );
        assert!(
            ax["actions"]
                .as_array()
                .unwrap()
                .iter()
                .any(|x| x == "focus")
        );
        let before = h.state().layout.clone();
        h.press(key);
        assert_eq!(h.state().commits, 1);
        assert_eq!(
            h.state().layout.panels[0].rect,
            WorkspaceRect {
                x: 350.,
                y: 0.,
                w: 200.,
                h: 300.
            }
        );
        assert_eq!(
            h.state().layout.panels[1].rect,
            WorkspaceRect {
                x: 550.,
                y: 0.,
                w: 200.,
                h: 300.
            }
        );
        assert_eq!(h.state().layout.panels[2], before.panels[2]);
        assert_eq!(h.state().layout.panels[0].tabs, before.panels[0].tabs);
        h.frame(0.5);
        h.press("ws-group-b");
        assert_eq!(
            h.state().layout.panels[0].rect,
            h.state().layout.panels[1].rect
        );
        // Let Rune finish reflow before pressing a newly visible toolbar button.
        h.frame(0.5);
        // A 200 x 300 region can split vertically, not horizontally.
        h.press("ws-ungroup");
        assert_eq!(h.state().layout.panels[0].group, None);
        assert_ne!(
            h.state().layout.panels[0].rect,
            h.state().layout.panels[1].rect
        );
        h.frame(0.5);
        h.press("ws-lock");
        h.frame(0.5);
        let locked = h.state().layout.clone();
        let disabled = h.a11y("ws-split-left-c").unwrap();
        assert!(
            disabled["states"]
                .as_array()
                .unwrap()
                .iter()
                .any(|x| x == "disabled")
        );
        h.press("ws-split-left-c");
        assert_eq!(h.state().layout, locked);
        h.press("ws-lock");
        h.frame(0.5);
        let rect = h.find("ws-split-left-c").unwrap().rect;
        let (x, y) = (rect.x + rect.w / 2., rect.y + rect.h / 2.);
        h.pointer_down(x, y);
        h.frame(0.);
        h.update(|s, _| s.layout.panels.retain(|p| p.id != "c"));
        h.frame(0.5);
        let before = h.state().clone();
        h.pointer_up(x, y);
        h.frame(0.);
        assert!(h.find("ws-split-left-c").is_none());
        assert_eq!(h.state().layout, before.layout);
        assert_eq!(h.state().commits, before.commits);
    }
    #[test]
    fn flex_default_does_not_add_controls() {
        for height in [720., 900., 1080.] {
            for dark in [false, true] {
                let h = Harness::new(state(false), view, (1280., height), dark);
                assert!(h.find("ws-split-left-b").is_none());
                assert_eq!(h.a11y("ws-left").unwrap()["name"], "Dock left");
            }
        }
    }
}

#[cfg(test)]
mod condensed_tests {
    use super::*;
    use crate::{
        Accent, Ctx, col, root,
        testing::{Harness, Key},
        text,
    };
    const B: WorkspaceRect = WorkspaceRect {
        x: 0.,
        y: 0.,
        w: 900.,
        h: 720.,
    };
    struct State {
        layout: WorkspaceLayout,
        open: bool,
        commits: usize,
        preset_actions: Vec<PresetAction>,
    }
    fn state(count: usize) -> State {
        let mut panels = vec![];
        for i in 0..count {
            panels.push(PanelFrame::new(
                format!("p{i}"),
                format!("Sensor {i}"),
                WorkspaceRect {
                    x: (i % 2) as f32 * 400.,
                    y: (i % 3) as f32 * 100.,
                    w: 400.,
                    h: 300.,
                },
                vec![TabMeta::new(format!("tab{i}"), "Readings")],
            ));
        }
        if let Some(p) = panels.get_mut(3) {
            p.hidden = true;
        }
        State {
            layout: WorkspaceLayout {
                panels,
                active_panel: (count > 0).then(|| "p0".into()),
                locked: false,
            },
            open: false,
            commits: 0,
            preset_actions: vec![],
        }
    }
    fn view(s: &State, cx: &Ctx) -> Node {
        let t = Theme::new(cx.system_dark, Accent::Blue);
        let mut layer = vec![];
        let presets = [WorkspacePreset {
            id: "sample".into(),
            name: "Example".into(),
            layout: s.layout.clone(),
        }];
        let base = DockableWorkspace::new("ws", "Sensors", &s.layout)
            .bounds(B)
            .target_splits(true)
            .fit_toolbar(true)
            .content("p0", "tab0", text("Readings"))
            .presets(&presets)
            .preset_name("Example")
            .on_preset(|s: &mut State, a, _| s.preset_actions.push(a))
            .on_layout_change(|s: &mut State, next, _| {
                s.layout = next;
                s.commits += 1;
            })
            .build_condensed_toolbar(
                &t,
                &mut layer,
                "Panels and layout",
                s.open,
                |s: &mut State, open, _| s.open = open,
            );
        root(col().h_full().w_full().scroll_y().child(base), layer)
    }
    #[test]
    fn condensed_strip_opens_all_commands_without_editing_geometry() {
        let mut h = Harness::new(state(4), view, (1280., 720.), false);
        h.reduced_motion(true);
        assert!(h.find("ws-toolbar").unwrap().rect.h <= 37.1);
        assert!(h.find("ws-panel-p0").unwrap().rect.y <= 45.1);
        assert!(h.find("ws-panel-p1").is_some() && h.find("ws-panel-p2").is_some());
        assert!(h.find("ws-choose-p3").is_none());
        let initial = h.state().layout.clone();
        let key = "ws-overflow-open";
        let ax = h.a11y(key).unwrap();
        assert_eq!(ax["name"], "Panels and layout");
        h.press(key);
        h.frame(1.);
        assert!(h.state().open && h.state().commits == 0);
        assert_eq!(h.state().layout, initial);
        assert_eq!(h.find("ws-overflow-dialog").unwrap().role, "dialog");
        assert!(h.find("ws-choose-p0").unwrap().focused);
        for key in [
            "ws-choose-p3",
            "ws-free",
            "ws-left",
            "ws-right",
            "ws-top",
            "ws-bottom",
            "ws-maximize",
            "ws-group-p1",
            "ws-split-left-p1",
            "ws-hide",
            "ws-close",
            "ws-preset-save",
            "ws-preset-sample-preview",
            "ws-preset-sample-restore",
            "ws-preset-sample-delete",
        ] {
            assert!(h.a11y(key).is_some(), "missing {key}");
        }
        h.press("ws-choose-p3");
        h.frame(1.);
        assert_eq!(h.state().commits, 1);
        assert!(!h.state().layout.panels[3].hidden && h.state().open);
        assert!(h.find("ws-overflow-dialog-close").unwrap().focused);
        h.key(Key::Escape);
        h.frame(1.);
        assert!(!h.state().open && h.state().commits == 1);
        assert!(h.find(key).unwrap().focused);
        h.key(Key::Enter);
        h.frame(1.);
        assert!(h.state().open);
        h.press_at(1., 1.);
        h.frame(1.);
        assert!(!h.state().open && h.find(key).unwrap().focused);
    }
    #[test]
    fn condensed_large_dialog_scrolls_and_keeps_lock_and_presets() {
        let mut h = Harness::new(state(32), view, (1280., 720.), true);
        h.reduced_motion(true);
        h.press("ws-overflow-open");
        h.frame(1.);
        let d = h.find("ws-overflow-dialog").unwrap().rect;
        assert!(d.y >= 0. && d.y + d.h <= 720.);
        let body = h.find("ws-overflow-dialog-body").unwrap().rect;
        let last = h.find("ws-preset-sample-delete").unwrap().rect;
        assert!(last.y > body.y + body.h);
        for _ in 0..12 {
            h.wheel("ws-overflow-dialog-body", -500.);
            h.frame(0.5);
        }
        let last = h.find("ws-preset-sample-delete").unwrap().rect;
        assert!(last.y >= body.y && last.y + last.h <= body.y + body.h);
        h.press("ws-preset-sample-delete");
        h.frame(1.);
        assert_eq!(
            h.state().preset_actions,
            vec![PresetAction::Delete {
                id: "sample".into()
            }]
        );
        h.key(Key::Escape);
        h.frame(1.);
        h.press("ws-lock");
        h.frame(1.);
        assert!(h.state().layout.locked);
        h.press("ws-overflow-open");
        h.frame(1.);
        let ax = h.a11y("ws-split-left-p1").unwrap();
        assert!(
            ax["states"]
                .as_array()
                .unwrap()
                .iter()
                .any(|x| x == "disabled")
        );
        assert!(h.state().layout.locked);
        h.key(Key::Escape);
        h.frame(1.);
        assert_eq!(h.state().commits, 1);
    }
    #[test]
    fn condensed_keyboard_reaches_last_choice() {
        let mut h = Harness::new(state(32), view, (1280., 720.), false);
        h.reduced_motion(true);
        h.press("ws-overflow-open");
        h.frame(1.);
        assert!(h.find("ws-choose-p0").unwrap().focused);
        for _ in 0..31 {
            h.key(Key::Tab);
            h.frame(0.1);
        }
        let last = h.find("ws-choose-p31").unwrap();
        assert!(last.focused, "last chooser not reached by Tab");
        let body = h.find("ws-overflow-dialog-body").unwrap().rect;
        assert!(last.rect.y >= body.y && last.rect.y + last.rect.h <= body.y + body.h);
        h.key(Key::Enter);
        h.frame(1.);
        assert_eq!(h.state().layout.active_panel.as_deref(), Some("p31"));
        assert_eq!(h.state().commits, 1);
        h.key(Key::Escape);
        h.frame(1.);
        assert!(h.find("ws-overflow-open").unwrap().focused);
    }
    #[test]
    fn condensed_routes_flex_and_rejects_removed_targets() {
        let mut h = Harness::new(state(4), view, (1280., 900.), false);
        h.reduced_motion(true);
        h.press("ws-overflow-open");
        h.frame(1.);
        let third = h.state().layout.panels[2].clone();
        h.press("ws-split-left-p1");
        h.frame(1.);
        assert_eq!(h.state().commits, 1);
        assert_eq!(
            h.state().layout.panels[0].rect,
            WorkspaceRect {
                x: 400.,
                y: 100.,
                w: 200.,
                h: 300.
            }
        );
        assert_eq!(
            h.state().layout.panels[1].rect,
            WorkspaceRect {
                x: 600.,
                y: 100.,
                w: 200.,
                h: 300.
            }
        );
        assert_eq!(h.state().layout.panels[2], third);
        h.press("ws-group-p1");
        h.frame(1.);
        assert_eq!(
            h.state().layout.panels[0].rect,
            h.state().layout.panels[1].rect
        );
        h.press("ws-ungroup");
        h.frame(1.);
        assert_eq!(h.state().commits, 3);
        assert_eq!(h.state().layout.panels[0].group, None);
        assert_ne!(
            h.state().layout.panels[0].rect,
            h.state().layout.panels[1].rect
        );
        assert!(h.find("ws-overflow-dialog-close").unwrap().focused);
        let r = h.find("ws-split-left-p2").unwrap().rect;
        let pt = (r.x + r.w / 2., r.y + r.h / 2.);
        h.pointer_down(pt.0, pt.1);
        h.frame(0.);
        h.update(|s, _| s.layout.panels.retain(|p| p.id != "p2"));
        h.frame(1.);
        let before = h.state().layout.clone();
        h.pointer_up(pt.0, pt.1);
        h.frame(1.);
        assert_eq!(h.state().layout, before);
        assert_eq!(h.state().commits, 3);
        assert!(h.state().open);
    }
    #[test]
    fn condensed_long_panel_name_keeps_desktop_strip_on_one_row() {
        let mut s = state(1);
        s.layout.panels[0].label = "Very long sensor context description ".repeat(12);
        let h = Harness::new(s, view, (1280., 720.), false);
        assert!(h.find("ws-toolbar").unwrap().rect.h <= 37.1);
        assert!(h.find("ws-overflow-open").unwrap().rect.y <= 37.1);
    }
    #[test]
    fn condensed_blank_opener_and_custom_close_wire_are_accessible() {
        let mut h = Harness::new(
            (state(1), Vec::<String>::new()),
            |s, cx| {
                let t = Theme::new(cx.system_dark, Accent::Blue);
                let mut layer = vec![];
                let base = DockableWorkspace::new("ws", "", &s.0.layout)
                    .bounds(B)
                    .on_close(|s: &mut (State, Vec<String>), id, _| s.1.push(id))
                    .build_condensed_toolbar(
                        &t,
                        &mut layer,
                        "",
                        s.0.open,
                        |s: &mut (State, Vec<String>), open, _| s.0.open = open,
                    );
                root(base, layer)
            },
            (1280., 720.),
            false,
        );
        assert_eq!(
            h.a11y("ws-overflow-open").unwrap()["name"],
            "Workspace commands"
        );
        h.press("ws-overflow-open");
        h.frame(1.);
        h.press("ws-close");
        h.frame(1.);
        assert_eq!(h.state().1, vec!["p0"]);
        assert!(h.state().0.open && h.find("ws-overflow-dialog-close").unwrap().focused);
    }
    #[test]
    fn condensed_empty_workspace_still_has_overflow() {
        let mut h = Harness::new(state(0), view, (1280., 720.), false);
        h.press("ws-overflow-open");
        h.frame(1.);
        assert!(h.state().open && h.find("ws-overflow-dialog-close").unwrap().focused);
    }
}
