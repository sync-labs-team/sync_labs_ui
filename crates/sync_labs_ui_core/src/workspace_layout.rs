//! Generic, immutable workspace layout proposals. No persistence or application data.
use std::collections::{HashMap, HashSet};
/// Logical bounds of a panel or workspace.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorkspaceRect {
    /// Left coordinate.
    pub x: f32,
    /// Top coordinate.
    pub y: f32,
    /// Width.
    pub w: f32,
    /// Height.
    pub h: f32,
}
impl WorkspaceRect {
    fn valid(self) -> bool {
        [
            self.x,
            self.y,
            self.w,
            self.h,
            self.x + self.w,
            self.y + self.h,
        ]
        .iter()
        .all(|v| v.is_finite())
            && self.w > 0.
            && self.h > 0.
    }
}
/// Panel docking edge, or free geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockTarget {
    /// Floating panel.
    Free,
    /// Left half.
    Left,
    /// Right half.
    Right,
    /// Top half.
    Top,
    /// Bottom half.
    Bottom,
}
/// Eight resizing edges/corners.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizeHandle {
    /// Left edge.
    Left,
    /// Right edge.
    Right,
    /// Top edge.
    Top,
    /// Bottom edge.
    Bottom,
    /// Top left.
    TopLeft,
    /// Top right.
    TopRight,
    /// Bottom left.
    BottomLeft,
    /// Bottom right.
    BottomRight,
}
impl ResizeHandle {
    /// All supported handles.
    pub const ALL: [Self; 8] = [
        Self::Left,
        Self::Right,
        Self::Top,
        Self::Bottom,
        Self::TopLeft,
        Self::TopRight,
        Self::BottomLeft,
        Self::BottomRight,
    ];
}
/// Host's tab identity and name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabMeta {
    /// Stable nonempty ID.
    pub id: String,
    /// Display name.
    pub label: String,
}
impl TabMeta {
    /// Construct a stable tab identifier.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}
/// Geometry before docking/maximizing, preserving the prior free rectangle when needed.
#[derive(Clone, Debug, PartialEq)]
pub struct RestoreFrame {
    /// Prior geometry.
    pub rect: WorkspaceRect,
    /// Prior dock edge.
    pub dock: DockTarget,
    /// Prior group.
    pub group: Option<String>,
    /// Prior free rectangle for a docked panel.
    pub free_rect: Option<WorkspaceRect>,
}
/// Host-owned frame and tab state.
#[derive(Clone, Debug, PartialEq)]
pub struct PanelFrame {
    /// Stable panel ID.
    pub id: String,
    /// Display name.
    pub label: String,
    /// Geometry.
    pub rect: WorkspaceRect,
    /// Dock edge.
    pub dock: DockTarget,
    /// Group ID, if any.
    pub group: Option<String>,
    /// Tabs in host order.
    pub tabs: Vec<TabMeta>,
    /// Active tab ID.
    pub active_tab: Option<String>,
    /// Hidden but retained.
    pub hidden: bool,
    /// Occupies workspace bounds.
    pub maximized: bool,
    /// Prior geometry when docked or maximized.
    pub restore: Option<RestoreFrame>,
}
impl PanelFrame {
    /// Build a free visible panel, selecting its first tab if present.
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        rect: WorkspaceRect,
        tabs: Vec<TabMeta>,
    ) -> Self {
        let active_tab = tabs.first().map(|t| t.id.clone());
        Self {
            id: id.into(),
            label: label.into(),
            rect,
            dock: DockTarget::Free,
            group: None,
            tabs,
            active_tab,
            hidden: false,
            maximized: false,
            restore: None,
        }
    }
}
/// The application owns the authoritative layout.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorkspaceLayout {
    /// Frames in display order.
    pub panels: Vec<PanelFrame>,
    /// Focused visible panel.
    pub active_panel: Option<String>,
    /// Geometry mutations blocked while locked.
    pub locked: bool,
}
/// Proposed edit, not a mutation of the input. Each variant names the host's target IDs.
#[derive(Clone, Debug, PartialEq)]
pub enum WorkspaceEdit {
    /// Move a visible panel and its group, clamped to workspace bounds.
    Move {
        /// Target panel ID.
        panel: String,
        /// Horizontal displacement in workspace coordinates.
        dx: f32,
        /// Vertical displacement in workspace coordinates.
        dy: f32,
    },
    /// Resize a visible panel and its group using the requested edge or corner.
    Resize {
        /// Target panel ID.
        panel: String,
        /// Edge or corner from which the resize is applied.
        handle: ResizeHandle,
        /// Horizontal displacement in workspace coordinates.
        dx: f32,
        /// Vertical displacement in workspace coordinates.
        dy: f32,
    },
    /// Dock a visible panel and its group, or return them to free placement.
    Dock {
        /// Target panel ID.
        panel: String,
        /// Requested docking region or free placement.
        target: DockTarget,
    },
    /// Maximize a visible panel and its group within the workspace bounds.
    Maximize {
        /// Target panel ID.
        panel: String,
    },
    /// Restore a visible panel and its group's saved geometry.
    Restore {
        /// Target panel ID.
        panel: String,
    },
    /// Join the group of a visible target or leave the current group.
    Group {
        /// Panel ID to group or separate.
        panel: String,
        /// Target panel ID, or None to separate.
        target: Option<String>,
    },
    /// Select a visible panel without changing its geometry.
    SelectPanel {
        /// Target panel ID.
        panel: String,
    },
    /// Select a tab and activate its visible panel.
    SelectTab {
        /// Target panel ID.
        panel: String,
        /// Known tab ID within the panel.
        tab: String,
    },
    /// Hide a panel while keeping its frame in the layout.
    Hide {
        /// Target panel ID.
        panel: String,
    },
    /// Show and activate a panel that already exists in the layout.
    Open {
        /// Target panel ID.
        panel: String,
    },
    /// Remove a panel frame from the proposed layout.
    Close {
        /// Target panel ID.
        panel: String,
    },
    /// Set whether layout geometry mutations are locked.
    SetLocked(bool),
    /// Fit current and saved restore geometry to new workspace bounds, even when locked.
    FitBounds,
}
/// A rejected proposal leaves its input unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutError {
    /// Invalid or duplicate identifier.
    Id,
    /// Invalid coordinates or dimensions.
    Geometry,
    /// Locked layout rejects edits.
    Locked,
    /// Invalid preset name.
    Preset,
}
/// Named snapshot supplied entirely by the app.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkspacePreset {
    /// Stable preset ID.
    pub id: String,
    /// User supplied name.
    pub name: String,
    /// Snapshot.
    pub layout: WorkspaceLayout,
}
/// UI intent only, with no automatic storage or deletion.
#[derive(Clone, Debug, PartialEq)]
pub enum PresetAction {
    /// Request that the host save a named layout snapshot.
    Save {
        /// Proposed user-visible preset name.
        name: String,
        /// Proposed layout snapshot.
        layout: WorkspaceLayout,
    },
    /// Request preview of a known preset.
    Preview {
        /// Stable preset ID.
        id: String,
    },
    /// Request restoration of a known preset.
    Restore {
        /// Stable preset ID.
        id: String,
    },
    /// Request deletion of a known preset by the host.
    Delete {
        /// Stable preset ID.
        id: String,
    },
}
fn dimensions(bounds: WorkspaceRect) -> (f32, f32) {
    (bounds.w.min(160.), bounds.h.min(100.))
}
fn inside(r: WorkspaceRect, b: WorkspaceRect) -> bool {
    let (mw, mh) = dimensions(b);
    r.valid()
        && r.w >= mw
        && r.h >= mh
        && r.x >= b.x
        && r.y >= b.y
        && r.x + r.w <= b.x + b.w + 0.01
        && r.y + r.h <= b.y + b.h + 0.01
}
fn clamp(r: WorkspaceRect, b: WorkspaceRect) -> WorkspaceRect {
    let (mw, mh) = dimensions(b);
    let w = r.w.clamp(mw, b.w);
    let h = r.h.clamp(mh, b.h);
    WorkspaceRect {
        x: r.x.clamp(b.x, (b.x + b.w - w).max(b.x)),
        y: r.y.clamp(b.y, (b.y + b.h - h).max(b.y)),
        w,
        h,
    }
}
fn structure(layout: &WorkspaceLayout) -> Result<(), LayoutError> {
    let mut panels = HashSet::new();
    let mut tabs = HashSet::new();
    let mut groups: HashMap<&str, &PanelFrame> = HashMap::new();
    for p in &layout.panels {
        if p.id.trim().is_empty()
            || !panels.insert(&p.id)
            || p.group.as_ref().is_some_and(|g| g.trim().is_empty())
        {
            return Err(LayoutError::Id);
        }
        if !p.rect.valid()
            || p.restore
                .as_ref()
                .is_some_and(|r| !r.rect.valid() || r.free_rect.is_some_and(|v| !v.valid()))
        {
            return Err(LayoutError::Geometry);
        }
        if p.maximized && p.restore.is_none() {
            return Err(LayoutError::Geometry);
        }
        if let Some(group) = p.group.as_deref()
            && let Some(other) = groups.insert(group, p)
        {
            let same_restore = match (&p.restore, &other.restore) {
                (None, None) => true,
                (Some(a), Some(b)) => {
                    a.rect == b.rect && a.dock == b.dock && a.free_rect == b.free_rect
                }
                _ => false,
            };
            if p.rect != other.rect
                || p.dock != other.dock
                || p.maximized != other.maximized
                || !same_restore
            {
                return Err(LayoutError::Geometry);
            }
        }
        for t in &p.tabs {
            if t.id.trim().is_empty() || !tabs.insert(&t.id) {
                return Err(LayoutError::Id);
            }
        }
        if p.active_tab
            .as_ref()
            .is_some_and(|id| !p.tabs.iter().any(|t| &t.id == id))
        {
            return Err(LayoutError::Id);
        }
    }
    if layout
        .active_panel
        .as_ref()
        .is_some_and(|id| !layout.panels.iter().any(|p| &p.id == id && !p.hidden))
    {
        return Err(LayoutError::Id);
    }
    let active = layout
        .active_panel
        .as_ref()
        .and_then(|id| layout.panels.iter().find(|p| &p.id == id));
    if layout.panels.iter().any(|p| {
        p.maximized
            && !active.is_some_and(|a| p.id == a.id || p.group.is_some() && p.group == a.group)
    }) {
        return Err(LayoutError::Geometry);
    }
    Ok(())
}
/// Validate geometry and identifiers against the supplied viewport.
pub fn validate_layout(layout: &WorkspaceLayout, bounds: WorkspaceRect) -> Result<(), LayoutError> {
    structure(layout)?;
    if !bounds.valid()
        || layout.panels.iter().any(|p| {
            !inside(p.rect, bounds)
                || p.maximized && p.rect != bounds
                || !p.maximized
                    && p.dock != DockTarget::Free
                    && p.rect != clamp(dock_rect(p.dock, bounds), bounds)
                || p.restore.as_ref().is_some_and(|r| {
                    !inside(r.rect, bounds)
                        || r.free_rect.is_some_and(|r| !inside(r, bounds))
                        || r.dock != DockTarget::Free
                            && r.rect != clamp(dock_rect(r.dock, bounds), bounds)
                        || p.maximized && p.dock != r.dock
                        || !p.maximized && (r.dock != DockTarget::Free || r.free_rect.is_some())
                })
        })
    {
        return Err(LayoutError::Geometry);
    }
    Ok(())
}
/// Validate a named snapshot without applying or saving it.
pub fn validate_preset(preset: &WorkspacePreset, bounds: WorkspaceRect) -> Result<(), LayoutError> {
    if preset.id.trim().is_empty()
        || preset.name.trim().is_empty()
        || preset.name.chars().count() > 80
    {
        return Err(LayoutError::Preset);
    }
    validate_layout(&preset.layout, bounds)
}
fn dock_rect(target: DockTarget, b: WorkspaceRect) -> WorkspaceRect {
    match target {
        DockTarget::Free => b,
        DockTarget::Left => WorkspaceRect { w: b.w / 2., ..b },
        DockTarget::Right => WorkspaceRect {
            x: b.x + b.w / 2.,
            w: b.w / 2.,
            ..b
        },
        DockTarget::Top => WorkspaceRect { h: b.h / 2., ..b },
        DockTarget::Bottom => WorkspaceRect {
            y: b.y + b.h / 2.,
            h: b.h / 2.,
            ..b
        },
    }
}
fn shifted(v: f32, delta: f32, lo: f32, hi: f32) -> f32 {
    (f64::from(v) + f64::from(delta)).clamp(f64::from(lo), f64::from(hi.max(lo))) as f32
}
fn move_rect(r: WorkspaceRect, dx: f32, dy: f32, b: WorkspaceRect) -> WorkspaceRect {
    WorkspaceRect {
        x: shifted(r.x, dx, b.x, b.x + b.w - r.w),
        y: shifted(r.y, dy, b.y, b.y + b.h - r.h),
        ..r
    }
}
fn resize_rect(
    r: WorkspaceRect,
    handle: ResizeHandle,
    dx: f32,
    dy: f32,
    b: WorkspaceRect,
) -> WorkspaceRect {
    use ResizeHandle::*;
    let (mw, mh) = dimensions(b);
    let (mut x, mut y, mut right, mut bottom) = (r.x, r.y, r.x + r.w, r.y + r.h);
    if matches!(handle, Left | TopLeft | BottomLeft) {
        x = shifted(x, dx, b.x, right - mw)
    }
    if matches!(handle, Right | TopRight | BottomRight) {
        right = shifted(right, dx, x + mw, b.x + b.w)
    }
    if matches!(handle, Top | TopLeft | TopRight) {
        y = shifted(y, dy, b.y, bottom - mh)
    }
    if matches!(handle, Bottom | BottomLeft | BottomRight) {
        bottom = shifted(bottom, dy, y + mh, b.y + b.h)
    }
    clamp(
        WorkspaceRect {
            x,
            y,
            w: (right - x).max(mw),
            h: (bottom - y).max(mh),
        },
        b,
    )
}
fn restore(p: &mut PanelFrame, b: WorkspaceRect) {
    if let Some(r) = p.restore.take() {
        p.rect = clamp(r.rect, b);
        p.dock = r.dock;
        p.maximized = false;
        p.restore = r.free_rect.map(|rect| RestoreFrame {
            rect,
            dock: DockTarget::Free,
            group: p.group.clone(),
            free_rect: None,
        });
    }
}
fn fresh_group(layout: &WorkspaceLayout, target: &str) -> String {
    let base = format!("group-{target}");
    let used = |id: &str| {
        layout
            .panels
            .iter()
            .any(|p| p.id == id || p.group.as_deref() == Some(id))
    };
    if !used(&base) {
        return base;
    }
    for n in 1..=layout.panels.len().saturating_mul(2).saturating_add(1) {
        let id = format!("{base}-{n}");
        if !used(&id) {
            return id;
        }
    }
    unreachable!("finite identifiers cannot exhaust suffix space")
}
fn sync_restore_group(p: &mut PanelFrame) {
    if let Some(r) = &mut p.restore {
        r.group = p.group.clone();
    }
}
fn restore_inactive_maximized(layout: &mut WorkspaceLayout, bounds: WorkspaceRect) {
    let active = layout.active_panel.clone();
    let group = active
        .as_ref()
        .and_then(|id| layout.panels.iter().find(|p| &p.id == id))
        .and_then(|p| p.group.clone());
    for p in &mut layout.panels {
        if p.maximized && active.as_ref() != Some(&p.id) && (group.is_none() || p.group != group) {
            restore(p, bounds)
        }
    }
}
/// Divide the target's current region 50/50 without changing unrelated panels.
/// The source and target can each be a group; each group moves as one. These are
/// free rectangles, not global docks. Later free moves/resizes remain independent.
/// Rejects hidden or maximized endpoints, locked layouts and insufficient space.
/// ```
/// use sync_labs_ui_core::workspace_layout::*;
/// let bounds = WorkspaceRect { x: 0., y: 0., w: 640., h: 400. };
/// let layout = WorkspaceLayout { panels: vec![
///     PanelFrame::new("a", "Temperature", bounds, vec![]),
///     PanelFrame::new("b", "Humidity", bounds, vec![]),
/// ], ..Default::default() };
/// let next = split_adjacent(&layout, "a", "b", DockTarget::Left, bounds).unwrap();
/// assert_eq!(next.panels[1].rect.x, 320.);
/// ```
pub fn split_adjacent(
    layout: &WorkspaceLayout,
    source: &str,
    target: &str,
    side: DockTarget,
    bounds: WorkspaceRect,
) -> Result<WorkspaceLayout, LayoutError> {
    validate_layout(layout, bounds)?;
    if layout.locked {
        return Err(LayoutError::Locked);
    }
    let find = |id: &str| {
        layout
            .panels
            .iter()
            .find(|p| p.id == id && !p.hidden)
            .ok_or(LayoutError::Id)
    };
    let (source, target) = (find(source)?, find(target)?);
    if same_unit(source, target) {
        return Err(LayoutError::Id);
    }
    if source.maximized || target.maximized {
        return Err(LayoutError::Geometry);
    }
    split_units(layout, source, target, side, bounds)
}

fn same_unit(a: &PanelFrame, b: &PanelFrame) -> bool {
    a.id == b.id || a.group.is_some() && a.group == b.group
}

fn split_units(
    layout: &WorkspaceLayout,
    source: &PanelFrame,
    target: &PanelFrame,
    side: DockTarget,
    bounds: WorkspaceRect,
) -> Result<WorkspaceLayout, LayoutError> {
    let opposite = match side {
        DockTarget::Left => DockTarget::Right,
        DockTarget::Right => DockTarget::Left,
        DockTarget::Top => DockTarget::Bottom,
        DockTarget::Bottom => DockTarget::Top,
        DockTarget::Free => return Err(LayoutError::Geometry),
    };
    let (a, b) = (
        dock_rect(side, target.rect),
        dock_rect(opposite, target.rect),
    );
    if !inside(a, bounds) || !inside(b, bounds) {
        return Err(LayoutError::Geometry);
    }
    let mut result = layout.clone();
    for p in &mut result.panels {
        p.rect = if same_unit(p, source) {
            a
        } else if same_unit(p, target) {
            b
        } else {
            continue;
        };
        p.dock = DockTarget::Free;
        p.restore = None;
    }
    validate_layout(&result, bounds)?;
    Ok(result)
}

/// Separate a visible member from its group within the group's existing region.
/// Prefer the longer axis, falling back to the other if necessary. If neither
/// axis fits both minimum rectangles, reject without changing the input.
pub fn separate_group_member(
    layout: &WorkspaceLayout,
    panel: &str,
    bounds: WorkspaceRect,
) -> Result<WorkspaceLayout, LayoutError> {
    validate_layout(layout, bounds)?;
    if layout.locked {
        return Err(LayoutError::Locked);
    }
    let i = layout
        .panels
        .iter()
        .position(|p| p.id == panel && !p.hidden)
        .ok_or(LayoutError::Id)?;
    let p = &layout.panels[i];
    if p.maximized {
        return Err(LayoutError::Geometry);
    }
    let mut separated = layout.clone();
    separated.panels[i].group = None;
    sync_restore_group(&mut separated.panels[i]);
    let Some(other) = layout
        .panels
        .iter()
        .find(|q| q.id != panel && same_unit(p, q))
    else {
        return Ok(separated);
    };
    let axes = if p.rect.w >= p.rect.h {
        [DockTarget::Left, DockTarget::Top]
    } else {
        [DockTarget::Top, DockTarget::Left]
    };
    for axis in axes {
        if let Ok(mut result) = split_units(&separated, &separated.panels[i], other, axis, bounds) {
            if result.panels.iter().filter(|q| same_unit(other, q)).count() == 1 {
                let last = result
                    .panels
                    .iter_mut()
                    .find(|q| q.id == other.id)
                    .ok_or(LayoutError::Id)?;
                last.group = None;
                sync_restore_group(last);
            }
            validate_layout(&result, bounds)?;
            return Ok(result);
        }
    }
    Err(LayoutError::Geometry)
}
/// Propose a complete new layout; validate first and after. Callers decide whether to commit it.
pub fn apply_layout_edit(
    layout: &WorkspaceLayout,
    edit: WorkspaceEdit,
    bounds: WorkspaceRect,
) -> Result<WorkspaceLayout, LayoutError> {
    if !bounds.valid() {
        return Err(LayoutError::Geometry);
    }
    structure(layout)?;
    if !matches!(edit, WorkspaceEdit::FitBounds) {
        validate_layout(layout, bounds)?;
    }
    if layout.locked
        && !matches!(
            edit,
            WorkspaceEdit::SetLocked(_)
                | WorkspaceEdit::SelectPanel { .. }
                | WorkspaceEdit::SelectTab { .. }
                | WorkspaceEdit::FitBounds
        )
    {
        return Err(LayoutError::Locked);
    }
    let mut result = layout.clone();
    use WorkspaceEdit::*;
    match edit {
        SetLocked(v) => result.locked = v,
        FitBounds => {
            for p in &mut result.panels {
                p.rect = if p.maximized {
                    bounds
                } else if p.dock == DockTarget::Free {
                    clamp(p.rect, bounds)
                } else {
                    clamp(dock_rect(p.dock, bounds), bounds)
                };
                if let Some(r) = &mut p.restore {
                    r.rect = if r.dock == DockTarget::Free {
                        clamp(r.rect, bounds)
                    } else {
                        clamp(dock_rect(r.dock, bounds), bounds)
                    };
                    r.free_rect = r.free_rect.map(|x| clamp(x, bounds));
                }
            }
        }
        SelectPanel { panel } => {
            if !result.panels.iter().any(|p| p.id == panel && !p.hidden) {
                return Err(LayoutError::Id);
            }
            result.active_panel = Some(panel);
        }
        SelectTab { panel, tab } => {
            let p = result
                .panels
                .iter_mut()
                .find(|p| p.id == panel && !p.hidden)
                .ok_or(LayoutError::Id)?;
            if !p.tabs.iter().any(|t| t.id == tab) {
                return Err(LayoutError::Id);
            }
            p.active_tab = Some(tab);
            result.active_panel = Some(panel);
        }
        Hide { panel } => {
            result
                .panels
                .iter_mut()
                .find(|p| p.id == panel)
                .ok_or(LayoutError::Id)?
                .hidden = true;
        }
        Open { panel } => {
            result
                .panels
                .iter_mut()
                .find(|p| p.id == panel)
                .ok_or(LayoutError::Id)?
                .hidden = false;
            result.active_panel = Some(panel);
        }
        Close { panel } => {
            let i = result
                .panels
                .iter()
                .position(|p| p.id == panel)
                .ok_or(LayoutError::Id)?;
            result.panels.remove(i);
        }
        Group { panel, target } => {
            let i = result
                .panels
                .iter()
                .position(|p| p.id == panel)
                .ok_or(LayoutError::Id)?;
            if let Some(target) = target {
                if panel == target {
                    return Err(LayoutError::Id);
                }
                let j = result
                    .panels
                    .iter()
                    .position(|p| p.id == target && !p.hidden)
                    .ok_or(LayoutError::Id)?;
                let group = result.panels[j]
                    .group
                    .clone()
                    .unwrap_or_else(|| fresh_group(&result, &target));
                result.panels[j].group = Some(group.clone());
                sync_restore_group(&mut result.panels[j]);
                let target = result.panels[j].clone();
                let p = &mut result.panels[i];
                p.group = Some(group);
                p.rect = target.rect;
                p.dock = target.dock;
                p.maximized = target.maximized;
                p.restore = target.restore;
                sync_restore_group(p);
                result.active_panel = Some(panel);
            } else {
                let p = &mut result.panels[i];
                if p.maximized {
                    restore(p, bounds);
                }
                p.group = None;
                sync_restore_group(p);
            }
        }
        action => {
            let id = match &action {
                Move { panel, .. }
                | Resize { panel, .. }
                | Dock { panel, .. }
                | Maximize { panel }
                | Restore { panel } => panel,
                _ => unreachable!(),
            };
            let index = result
                .panels
                .iter()
                .position(|p| &p.id == id && !p.hidden)
                .ok_or(LayoutError::Id)?;
            let group = result.panels[index].group.clone();
            result.active_panel = Some(id.clone());
            for (i, p) in result.panels.iter_mut().enumerate() {
                if i != index && (group.is_none() || p.group != group) {
                    continue;
                }
                match &action {
                    Move { dx, dy, .. } | Resize { dx, dy, .. }
                        if !dx.is_finite() || !dy.is_finite() =>
                    {
                        return Err(LayoutError::Geometry);
                    }
                    Move { dx, dy, .. } => {
                        if p.maximized {
                            return Err(LayoutError::Geometry);
                        }
                        p.rect = move_rect(p.rect, *dx, *dy, bounds);
                        p.dock = DockTarget::Free;
                        p.restore = None;
                    }
                    Resize { handle, dx, dy, .. } => {
                        if p.maximized {
                            return Err(LayoutError::Geometry);
                        }
                        p.rect = resize_rect(p.rect, *handle, *dx, *dy, bounds);
                        p.dock = DockTarget::Free;
                        p.restore = None;
                    }
                    Dock { target, .. } => {
                        if p.maximized {
                            restore(p, bounds)
                        }
                        if *target == DockTarget::Free {
                            if p.dock != DockTarget::Free {
                                restore(p, bounds)
                            }
                            p.dock = DockTarget::Free;
                        } else {
                            if p.dock == DockTarget::Free {
                                p.restore = Some(RestoreFrame {
                                    rect: p.rect,
                                    dock: DockTarget::Free,
                                    group: p.group.clone(),
                                    free_rect: None,
                                })
                            }
                            p.rect = clamp(dock_rect(*target, bounds), bounds);
                            p.dock = *target;
                        }
                    }
                    Maximize { .. } => {
                        if !p.maximized {
                            let free_rect = p.restore.as_ref().map(|r| r.rect);
                            p.restore = Some(RestoreFrame {
                                rect: p.rect,
                                dock: p.dock,
                                group: p.group.clone(),
                                free_rect,
                            });
                            p.rect = bounds;
                            p.maximized = true;
                        }
                    }
                    Restore { .. } => restore(p, bounds),
                    _ => unreachable!(),
                }
            }
        }
    }
    if result
        .active_panel
        .as_ref()
        .is_none_or(|id| !result.panels.iter().any(|p| &p.id == id && !p.hidden))
    {
        result.active_panel = result
            .panels
            .iter()
            .find(|p| !p.hidden)
            .map(|p| p.id.clone());
    }
    restore_inactive_maximized(&mut result, bounds);
    validate_layout(&result, bounds)?;
    Ok(result)
}

#[cfg(test)]
mod flex_tests {
    use super::*;
    const B: WorkspaceRect = WorkspaceRect {
        x: 0.,
        y: 0.,
        w: 900.,
        h: 720.,
    };
    fn fixture() -> WorkspaceLayout {
        WorkspaceLayout {
            panels: vec![
                PanelFrame::new(
                    "a",
                    "Temperature",
                    WorkspaceRect {
                        x: 0.,
                        y: 0.,
                        w: 300.,
                        h: 220.,
                    },
                    vec![TabMeta::new("t", "Sensor")],
                ),
                PanelFrame::new(
                    "b",
                    "Humidity",
                    WorkspaceRect {
                        x: 300.,
                        y: 0.,
                        w: 400.,
                        h: 240.,
                    },
                    vec![],
                ),
                PanelFrame::new(
                    "c",
                    "Pressure",
                    WorkspaceRect {
                        x: 0.,
                        y: 250.,
                        w: 350.,
                        h: 250.,
                    },
                    vec![],
                ),
            ],
            active_panel: Some("a".into()),
            locked: false,
        }
    }
    #[test]
    fn flex_split_only_target_region() {
        let input = fixture();
        for (side, opposite) in [
            (DockTarget::Left, DockTarget::Right),
            (DockTarget::Right, DockTarget::Left),
            (DockTarget::Top, DockTarget::Bottom),
            (DockTarget::Bottom, DockTarget::Top),
        ] {
            let proposed = split_adjacent(&input, "a", "b", side, B).unwrap();
            assert_eq!(
                proposed.panels[0].rect,
                dock_rect(side, input.panels[1].rect)
            );
            assert_eq!(
                proposed.panels[1].rect,
                dock_rect(opposite, input.panels[1].rect)
            );
            assert_eq!(proposed.panels[2], input.panels[2]);
            assert_eq!(proposed.panels[0].tabs, input.panels[0].tabs);
            assert_eq!(proposed.active_panel, input.active_panel);
            validate_layout(&proposed, B).unwrap();
        }
        assert_eq!(input, fixture());
    }
    #[test]
    fn flex_split_group_and_separate_member() {
        let grouped = apply_layout_edit(
            &fixture(),
            WorkspaceEdit::Group {
                panel: "a".into(),
                target: Some("b".into()),
            },
            B,
        )
        .unwrap();
        let split = split_adjacent(&grouped, "a", "c", DockTarget::Left, B).unwrap();
        assert_eq!(split.panels[0].rect, split.panels[1].rect);
        assert_eq!(split.panels[0].group, grouped.panels[0].group);
        assert_eq!(
            split_adjacent(&grouped, "a", "b", DockTarget::Left, B),
            Err(LayoutError::Id)
        );
        let separate = separate_group_member(&grouped, "a", B).unwrap();
        assert_eq!(separate.panels[0].group, None);
        assert_eq!(separate.panels[1].group, None);
        assert_eq!(
            separate.panels[0].rect,
            dock_rect(DockTarget::Left, grouped.panels[0].rect)
        );
        assert_eq!(
            separate.panels[1].rect,
            dock_rect(DockTarget::Right, grouped.panels[0].rect)
        );
        assert_eq!(separate.panels[2], grouped.panels[2]);
        validate_layout(&separate, B).unwrap();
        let default_edit = apply_layout_edit(
            &grouped,
            WorkspaceEdit::Group {
                panel: "a".into(),
                target: None,
            },
            B,
        )
        .unwrap();
        assert_eq!(default_edit.panels[0].rect, default_edit.panels[1].rect);
    }
    #[test]
    fn flex_separating_preserves_rest_of_larger_group_and_hidden_members() {
        let mut grouped = apply_layout_edit(
            &fixture(),
            WorkspaceEdit::Group {
                panel: "a".into(),
                target: Some("b".into()),
            },
            B,
        )
        .unwrap();
        grouped = apply_layout_edit(
            &grouped,
            WorkspaceEdit::Group {
                panel: "c".into(),
                target: Some("b".into()),
            },
            B,
        )
        .unwrap();
        grouped =
            apply_layout_edit(&grouped, WorkspaceEdit::Hide { panel: "c".into() }, B).unwrap();
        let separated = separate_group_member(&grouped, "a", B).unwrap();
        assert_eq!(separated.panels[0].group, None);
        assert_eq!(separated.panels[1].group, grouped.panels[1].group);
        assert_eq!(separated.panels[2].group, grouped.panels[2].group);
        assert!(separated.panels[2].hidden);
        assert_eq!(separated.panels[1].rect, separated.panels[2].rect);
        assert_ne!(separated.panels[0].rect, separated.panels[1].rect);
        assert_eq!(separated.active_panel, grouped.active_panel);
        for p in &mut grouped.panels {
            p.rect.w = 160.;
            p.rect.h = 100.;
        }
        assert_eq!(
            separate_group_member(&grouped, "a", B),
            Err(LayoutError::Geometry)
        );
        validate_layout(&grouped, B).unwrap();
    }
    #[test]
    fn flex_rejects_locked_hidden_maximized_and_insufficient_space() {
        let mut input = fixture();
        assert!(split_adjacent(&input, "a", "a", DockTarget::Left, B).is_err());
        assert!(split_adjacent(&input, "a", "missing", DockTarget::Left, B).is_err());
        assert!(split_adjacent(&input, "a", "b", DockTarget::Free, B).is_err());
        input.panels[1].hidden = true;
        assert!(split_adjacent(&input, "a", "b", DockTarget::Left, B).is_err());
        input.panels[1].hidden = false;
        input.panels[1].rect.w = 200.;
        assert!(split_adjacent(&input, "a", "b", DockTarget::Left, B).is_err());
        input.panels[1].rect.w = f32::NAN;
        assert!(split_adjacent(&input, "a", "b", DockTarget::Left, B).is_err());
        let mut input =
            apply_layout_edit(&fixture(), WorkspaceEdit::Maximize { panel: "a".into() }, B)
                .unwrap();
        assert!(split_adjacent(&input, "a", "b", DockTarget::Left, B).is_err());
        input.locked = true;
        assert_eq!(
            split_adjacent(&input, "b", "c", DockTarget::Left, B),
            Err(LayoutError::Locked)
        );
    }
}
