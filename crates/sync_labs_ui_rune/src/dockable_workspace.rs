use crate::button::{act, ring};
use crate::theme::{colour, text_style};
use crate::{Button, NavItem, Node, Surface, Tabs, Theme, Tx};
use rune as r;
use std::{
    any::Any,
    collections::{HashMap, HashSet},
    rc::Rc,
};
pub use sync_labs_ui_core::workspace_layout::{
    DockTarget, LayoutError, PanelFrame, PresetAction, ResizeHandle, RestoreFrame, TabMeta,
    WorkspaceEdit, WorkspaceLayout, WorkspacePreset, WorkspaceRect, apply_layout_edit,
    validate_layout, validate_preset,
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
struct LayoutWire {
    tab: TabWire,
    press: Rc<dyn Fn(r::El, WorkspaceEdit, Rc<WorkspaceLayout>, WorkspaceRect) -> r::El>,
    gesture: GestureWire<r::El>,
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
    bounds: WorkspaceRect,
    compact: bool,
    content: HashMap<(String, String), Node>,
    preview: Option<&'a WorkspaceLayout>,
    presets: &'a [WorkspacePreset],
    preset_name: String,
    wire: Option<LayoutWire>,
    preview_wire: Option<Rc<Preview>>,
    tab: Option<TabPick>,
    focus: Option<Rc<dyn Fn(r::El, String) -> r::El>>,
    close: Option<Rc<dyn Fn(r::El, String) -> r::El>>,
    preset: Option<Rc<dyn Fn(Button, PresetAction) -> Button>>,
}
impl<'a> DockableWorkspace<'a> {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        layout: &'a WorkspaceLayout,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            layout,
            bounds: WorkspaceRect {
                x: 0.,
                y: 0.,
                w: 900.,
                h: 480.,
            },
            compact: false,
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
    pub fn bounds(mut self, b: WorkspaceRect) -> Self {
        self.bounds = b;
        self
    }
    pub fn compact(mut self, on: bool) -> Self {
        self.compact = on;
        self
    }
    pub fn content(mut self, panel: impl Into<String>, tab: impl Into<String>, node: Node) -> Self {
        self.content.insert((panel.into(), tab.into()), node);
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
            press: Rc::new(move |el, action, layout, bounds| {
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
                            if let Some(id) = focus {
                                tx.focus_when_shown(&format!("{prefix}-panel-{id}-title"))
                            } else {
                                tx.focus(&format!("{prefix}-lock"));
                            }
                        }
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
        self.close = Some(Rc::new(move |el, id| {
            let f = f.clone();
            act(move |s: &mut S, tx| f(s, id.clone(), tx)).apply(el)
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
    pub fn build(mut self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key;
        let mut root = r::col()
            .key(key.clone())
            .role("group")
            .label(self.label.clone())
            .w_full()
            .gap(tok::SPACE.s)
            .child(
                r::text(self.label)
                    .font(text_style(tok::TYPE.section))
                    .color(colour(q.text)),
            );
        let Ok(fitted) = apply_layout_edit(self.layout, WorkspaceEdit::FitBounds, self.bounds)
        else {
            return Node::from_el(
                root.child(
                    r::text("Layout invalido")
                        .role("alert")
                        .color(colour(q.red_text)),
                ),
            );
        };
        let layout = Rc::new(fitted);
        let bounds = self.bounds;
        let wire = |el: r::El, e: WorkspaceEdit, disabled: bool| {
            if !disabled && let Some(w) = &self.wire {
                (w.press)(ring(el, t, 1.), e, layout.clone(), bounds)
            } else {
                el.disabled(true)
            }
        };
        let button = |id: &str, label: &str, e: WorkspaceEdit, disabled: bool| {
            wire(
                Button::row(format!("{key}-{id}"), label)
                    .build(t)
                    .el
                    .w(120.),
                e,
                disabled,
            )
        };
        let mut tools = r::row()
            .w_full()
            .flex_wrap()
            .gap(tok::SPACE.xs)
            .child(button(
                "lock",
                if layout.locked { "Unlock" } else { "Lock" },
                WorkspaceEdit::SetLocked(!layout.locked),
                false,
            ));
        for p in &layout.panels {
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
        root = root.child(tools);
        if let Some(p) = layout
            .active_panel
            .as_ref()
            .and_then(|id| layout.panels.iter().find(|p| &p.id == id))
        {
            let id = p.id.clone();
            let mut actions = r::row().w_full().flex_wrap().gap(tok::SPACE.xs);
            for (suffix, label, target) in [
                ("free", "Free", DockTarget::Free),
                ("left", "Dock left", DockTarget::Left),
                ("right", "Dock right", DockTarget::Right),
                ("top", "Dock top", DockTarget::Top),
                ("bottom", "Dock bottom", DockTarget::Bottom),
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
                if p.maximized { "Restore" } else { "Maximize" },
                if p.maximized {
                    WorkspaceEdit::Restore { panel: id.clone() }
                } else {
                    WorkspaceEdit::Maximize { panel: id.clone() }
                },
                layout.locked,
            ));
            if p.group.is_some() {
                actions = actions.child(button(
                    "ungroup",
                    "Ungroup",
                    WorkspaceEdit::Group {
                        panel: id.clone(),
                        target: None,
                    },
                    layout.locked,
                ))
            }
            for other in layout
                .panels
                .iter()
                .filter(|other| !other.hidden && other.id != id)
            {
                actions = actions.child(button(
                    &format!("group-{}", other.id),
                    &format!("Group {}", other.label),
                    WorkspaceEdit::Group {
                        panel: id.clone(),
                        target: Some(other.id.clone()),
                    },
                    layout.locked,
                ))
            }
            actions = actions.child(button(
                "hide",
                "Hide",
                WorkspaceEdit::Hide { panel: id.clone() },
                layout.locked,
            ));
            let close = Button::row(format!("{key}-close"), "Close")
                .build(t)
                .el
                .w(120.);
            let close = if layout.locked {
                close.disabled(true)
            } else if let Some(close_wire) = &self.close {
                close_wire(ring(close, t, 1.), id.clone())
            } else {
                wire(close, WorkspaceEdit::Close { panel: id }, false)
            };
            root = root.child(actions.child(close));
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
            let mut tabs = Tabs::new(
                format!("{prefix}-tabs"),
                format!("Abas {}", p.label),
                &items,
            )
            .selected(active);
            for (i, tab) in p.tabs.iter().enumerate() {
                let content = self
                    .content
                    .remove(&(p.id.clone(), tab.id.clone()))
                    .unwrap_or_else(|| crate::text("Sem conteudo"));
                tabs = tabs.panel(
                    i,
                    Surface::legacy_tile(format!("{prefix}-content-{i}"), content).build(t),
                );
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

            inner = inner.child(
                r::col()
                    .w_full()
                    .grow(1.)
                    .shrink()
                    .min_h(0.)
                    .scroll(r::ScrollSpec {
                        stick_bottom: false,
                    })
                    .child(tabs.build(t).el),
            );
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
        if let Some(f) = &self.preset {
            let mut presets = r::row().w_full().flex_wrap().gap(tok::SPACE.xs);
            let name = self.preset_name.trim();
            let save = f(
                Button::row(format!("{key}-preset-save"), "Save preset")
                    .disabled(name.is_empty() || name.chars().count() > 80),
                PresetAction::Save {
                    name: name.into(),
                    layout: (*layout).clone(),
                },
            );
            presets = presets.child(save.build(t).el.w(130.));
            let mut seen = HashSet::new();
            for p in self.presets {
                if p.id.is_empty() || !seen.insert(&p.id) {
                    continue;
                }
                for (suffix, label, a) in [
                    (
                        "preview",
                        "Preview",
                        PresetAction::Preview { id: p.id.clone() },
                    ),
                    (
                        "restore",
                        "Restore",
                        PresetAction::Restore { id: p.id.clone() },
                    ),
                    (
                        "delete",
                        "Delete",
                        PresetAction::Delete { id: p.id.clone() },
                    ),
                ] {
                    let invalid = suffix != "delete" && validate_preset(p, bounds).is_err();
                    presets = presets.child(
                        f(
                            Button::row(
                                format!("{key}-preset-{}-{suffix}", p.id),
                                format!("{label} {}", p.name),
                            )
                            .disabled(invalid),
                            a,
                        )
                        .build(t)
                        .el
                        .w(168.),
                    );
                }
            }
            root = root.child(presets)
        }
        Node::from_el(root)
    }
}
