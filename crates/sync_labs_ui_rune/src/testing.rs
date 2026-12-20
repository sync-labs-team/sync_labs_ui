//! Headless, framework-neutral screen test harness.
use crate::{Ctx, FONTS, Node, Rect, Tx, bridge};
use rune as r;
use std::{any::Any, cell::RefCell, marker::PhantomData, rc::Rc};

type View<S> = fn(&S, &Ctx) -> Node;
type Poll<S> = fn(&mut S, f64, &mut Tx<'_>) -> bool;
#[derive(Clone, Copy)]
struct Adapters<S> {
    view: View<S>,
    poll: Option<Poll<S>>,
}
thread_local! {static ACTIVE:RefCell<Option<Box<dyn Any>>>=RefCell::new(None);}
struct Restore(Option<Box<dyn Any>>);
impl Drop for Restore {
    fn drop(&mut self) {
        ACTIVE.with(|a| {
            a.replace(self.0.take());
        });
    }
}
fn activate<S: 'static, T>(view: View<S>, poll: Option<Poll<S>>, f: impl FnOnce() -> T) -> T {
    let _restore = Restore(ACTIVE.with(|a| a.replace(Some(Box::new(Adapters { view, poll })))));
    f()
}
fn adapt_view<S: 'static>(s: &S, cx: &mut r::Cx<S>) -> r::El {
    let view = ACTIVE.with(|a| {
        a.borrow()
            .as_ref()
            .unwrap()
            .downcast_ref::<Adapters<S>>()
            .unwrap()
            .view
    });
    bridge::el(view(s, &bridge::ctx(cx)))
}
fn adapt_poll<S: 'static>(s: &mut S, clock: f64, tx: &mut r::Tx) -> bool {
    let poll = ACTIVE.with(|a| {
        a.borrow()
            .as_ref()
            .unwrap()
            .downcast_ref::<Adapters<S>>()
            .unwrap()
            .poll
            .unwrap()
    });
    poll(s, clock, &mut bridge::tx(tx))
}

pub struct Harness<S: 'static> {
    runtime: r::Runtime<S>,
    view: View<S>,
    poll: Option<Poll<S>>,
    _local: PhantomData<Rc<()>>,
}
/// Keys the Harness can send. New keys may be added: match with a wildcard arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Key {
    Enter,
    /// Return with Shift held: a line break in a multi-line field.
    ShiftEnter,
    Escape,
    Tab,
    Space,
    Up,
    Down,
    Left,
    Right,
    Char(char),
    Ctrl(char),
    /// The Menu key.
    ContextMenu,
    /// Shift+F10, the other keyboard route to a context menu.
    ShiftF10,
    Home,
    End,
    PageUp,
    PageDown,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub key: String,
    pub path: String,
    pub role: String,
    pub label: String,
    pub text: String,
    pub rect: Rect,
    pub opacity: f32,
    pub focused: bool,
    pub focus_visible: bool,
    pub moving: bool,
}
fn found(e: r::ElementInfo) -> Found {
    Found {
        key: e.key.unwrap_or_default(),
        path: e.path,
        role: e.role.to_owned(),
        label: e.label.unwrap_or_default(),
        text: e.text.unwrap_or_default(),
        rect: Rect::from_array(e.rect),
        opacity: e.opacity,
        focused: e.focused,
        focus_visible: e.focus_visible,
        moving: e.moving,
    }
}
impl<S: 'static> Harness<S> {
    pub fn new(state: S, view: View<S>, size: (f32, f32), dark: bool) -> Self {
        let runtime = activate(view, None, || {
            r::Runtime::with_text(
                state,
                adapt_view::<S>,
                size,
                r::Env::new(dark, 1.),
                r::text::TextSystem::new(&FONTS, ("Inter", "JetBrains Mono")),
            )
        });
        let mut h = Self {
            runtime,
            view,
            poll: None,
            _local: PhantomData,
        };
        h.frame(0.);
        h
    }
    /// Crate tests only: the runtime an app window runs (`App::headless_runtime`), where a
    /// commit no input caused, such as an `on_layout` report, lands at once.
    #[cfg(test)]
    pub(crate) fn app(state: S, view: View<S>, size: (f32, f32), dark: bool) -> Self {
        let runtime = activate(view, None, || {
            let spec = r::AppSpec {
                fonts: &FONTS,
                families: ("Inter", "JetBrains Mono"),
                ..r::AppSpec::new("harness", size, || unreachable!(), adapt_view::<S>)
            };
            r::App::new(spec)
                .init(move || state)
                .headless_runtime(size, r::Env::new(dark, 1.))
        });
        let mut h = Self {
            runtime,
            view,
            poll: None,
            _local: PhantomData,
        };
        h.frame(0.);
        h
    }
    pub fn with_poll(mut self, poll: Poll<S>) -> Self {
        self.poll = Some(poll);
        self.runtime.poll = Some(adapt_poll::<S>);
        self
    }
    fn call<T>(&mut self, f: impl FnOnce(&mut r::Runtime<S>) -> T) -> T {
        activate(self.view, self.poll, || f(&mut self.runtime))
    }
    pub fn frame(&mut self, dt: f64) {
        self.call(|rt| {
            rt.frame(dt);
        });
    }
    pub fn poll(&mut self) {
        self.frame(0.)
    }
    pub fn reduced_motion(&mut self, on: bool) {
        self.call(|rt| rt.set_system_reduced_motion(on));
    }
    /// The system's "reduce transparency" (Windows transparency effects off).
    pub fn reduced_transparency(&mut self, on: bool) {
        self.call(|rt| {
            rt.set_system_reduced_transparency(on);
        });
    }
    /// The system asks for more contrast (`Ctx::increased_contrast`).
    pub fn increased_contrast(&mut self, on: bool) {
        self.call(|rt| rt.set_system_increased_contrast(on));
    }
    pub fn find(&self, key: &str) -> Option<Found> {
        self.runtime
            .elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
            .map(found)
    }
    /// Crate tests only: the raw element (scale, radius, fill, text colour), never public API.
    #[cfg(test)]
    pub(crate) fn inspect(&self, key: &str) -> Option<r::ElementInfo> {
        self.runtime
            .elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
    }
    /// Crate tests only: copy (Ctrl+C) writes to the returned in-memory clipboard.
    #[cfg(test)]
    pub(crate) fn memory_clipboard(&mut self) -> r::clipboard::MemoryClipboard {
        let board = r::clipboard::memory();
        self.runtime.use_clipboard(&board);
        board
    }
    /// Crate tests only: find an unkeyed text element by its visible content.
    #[cfg(test)]
    pub(crate) fn inspect_text(&self, text: &str) -> Option<r::ElementInfo> {
        self.runtime
            .elements()
            .into_iter()
            .find(|e| !e.exiting && e.text.as_deref() == Some(text))
    }
    /// Crate tests only: inspect the parent even when the wrapper has no author key.
    #[cfg(test)]
    pub(crate) fn inspect_parent(&self, key: &str) -> Option<r::ElementInfo> {
        let elements = self.runtime.elements();
        let child = elements
            .iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))?;
        elements.get(child.parent?).cloned()
    }
    /// Solid border widths from the actual paint stream, in top/right/bottom/left order.
    /// The headless Harness uses unit device scale.
    #[cfg(test)]
    pub(crate) fn solid_border_widths(&self, key: &str) -> [f32; 4] {
        let rect = self.inspect(key).expect("border owner").rect;
        self.runtime
            .instances
            .iter()
            .find(|i| {
                i.params[1] == r::render::KIND_RECT
                    && i.params[0] > 0.
                    && i.border[3] > 0.
                    && i.rect.iter().zip(rect).all(|(a, b)| (a - b).abs() <= 1.)
            })
            .map_or([0.; 4], |i| {
                if i.uv == [0.; 4] {
                    [i.params[0]; 4]
                } else {
                    i.uv
                }
            })
    }
    /// Outline rings in the paint stream (no fill, a border, `width` wide) around `key`'s box,
    /// `gap` points outside it. The headless Harness uses unit device scale.
    #[cfg(test)]
    pub(crate) fn rings_around(&self, key: &str, width: f32, gap: f32) -> usize {
        let r = self.inspect(key).expect("ring owner").rect;
        let want = [r[0] - gap, r[1] - gap, r[2] + 2. * gap, r[3] + 2. * gap];
        self.runtime
            .instances
            .iter()
            .filter(|i| {
                i.params[1] == r::render::KIND_RECT
                    && i.fill == [0.; 4]
                    && i.border[3] > 0.
                    && (i.params[0] - width).abs() <= 0.5
                    && i.rect.iter().zip(want).all(|(a, b)| (a - b).abs() <= 1.)
            })
            .count()
    }
    /// Round-cap stroke endpoints from the actual Rune paint stream at unit scale.
    #[cfg(test)]
    pub(crate) fn round_stroke_segments(&self) -> Vec<[f32; 4]> {
        self.runtime
            .instances
            .iter()
            .filter(|i| i.params[1] == r::render::KIND_SEGMENT && i.params[2] == 1.)
            .map(|i| i.radii)
            .collect()
    }
    /// Crate tests only: send a numeric screen-reader value action through the Rune runtime.
    #[cfg(test)]
    pub(crate) fn set_a11y_value(&mut self, key: &str, value: f64) -> bool {
        self.call(|rt| {
            rt.accessibility_action(
                key,
                r::accesskit::Action::SetValue,
                Some(r::accesskit::ActionData::NumericValue(value)),
            )
        })
    }

    /// Crate tests only: send a key with Shift held, for text selection.
    #[cfg(test)]
    pub(crate) fn shifted_key(&mut self, key: r::Key) {
        let mut ev = r::KeyEvent::from(key);
        ev.mods.shift = true;
        self.call(|rt| rt.key(ev));
    }

    /// Crate tests only: feed a native input-method composition event.
    #[cfg(test)]
    pub(crate) fn ime(&mut self, event: r::Ime) {
        self.call(|rt| rt.ime(event));
    }
    /// Crate tests only: send a text replacement from the accessibility runtime.
    #[cfg(test)]
    pub(crate) fn set_a11y_text(&mut self, key: &str, value: &str) -> bool {
        self.call(|rt| {
            rt.accessibility_action(
                key,
                r::accesskit::Action::SetValue,
                Some(r::accesskit::ActionData::Value(value.into())),
            )
        })
    }

    /// Crate tests only: the accessibility node with this author key (hasPopup, controls, states).
    #[cfg(test)]
    pub(crate) fn a11y(&self, key: &str) -> Option<serde_json::Value> {
        fn walk(v: &serde_json::Value, key: &str) -> Option<serde_json::Value> {
            if v["key"] == key {
                return Some(v.clone());
            }
            v["children"].as_array()?.iter().find_map(|c| walk(c, key))
        }
        walk(&self.runtime.accessibility_json(), key)
    }
    /// Crate tests only: the busy flag of the AccessKit node the OS receives for `key` (the JSON
    /// dump carries it too since the a498c07e pin, gap 35 in docs/rune.md).
    #[cfg(test)]
    pub(crate) fn os_busy(&self, key: &str) -> Option<bool> {
        self.runtime
            .accessibility_tree()
            .nodes
            .iter()
            .find(|(_, n)| n.author_id() == Some(key))
            .map(|(_, n)| n.is_busy())
    }
    #[cfg(test)]
    pub(crate) fn rotation(&self, key: &str) -> f32 {
        self.runtime.presented_pose(key).unwrap().rotation()
    }
    #[cfg(test)]
    pub(crate) fn shadows(&self, key: &str) -> Vec<r::Shadow> {
        self.runtime.presented_pose(key).unwrap().shadows().to_vec()
    }
    pub fn all(&self) -> Vec<Found> {
        self.runtime.elements().into_iter().map(found).collect()
    }
    fn point(&self, key: &str) -> (f32, f32) {
        let q = self
            .find(key)
            .unwrap_or_else(|| panic!("missing key {key}"))
            .rect;
        (q.x + q.w / 2., q.y + q.h / 2.)
    }
    pub fn press(&mut self, key: &str) {
        let (x, y) = self.point(key);
        self.press_at(x, y)
    }
    /// Synthetic native file-drop event; no reads or filesystem actions.
    #[cfg(test)]
    pub(crate) fn drop_files(&mut self, key: &str, paths: Vec<std::path::PathBuf>) {
        let at = self.point(key);
        self.call(|rt| rt.drop_files(paths, Some(at)));
        self.frame(0.);
    }
    pub fn press_at(&mut self, x: f32, y: f32) {
        self.pointer_move(x, y);
        self.pointer_down(x, y);
        self.frame(0.);
        self.pointer_up(x, y);
        self.frame(0.);
    }
    /// Right click at the centre of `key`.
    pub fn secondary_press(&mut self, key: &str) {
        let (x, y) = self.point(key);
        self.pointer_move(x, y);
        self.call(|rt| rt.secondary_down(x, y));
        self.frame(0.);
        self.call(|rt| rt.secondary_up(x, y));
        self.frame(0.);
    }
    pub fn hover(&mut self, key: &str) {
        let (x, y) = self.point(key);
        self.pointer_move(x, y);
        self.frame(0.)
    }
    pub fn pointer_down(&mut self, x: f32, y: f32) {
        self.call(|rt| rt.pointer_down(x, y));
    }
    pub fn pointer_move(&mut self, x: f32, y: f32) {
        self.call(|rt| rt.pointer_move(x, y));
    }
    pub fn pointer_up(&mut self, x: f32, y: f32) {
        self.call(|rt| rt.pointer_up(x, y));
    }
    pub fn window_focus(&mut self, focused: bool) {
        self.call(|rt| rt.window_focus(focused));
    }
    pub fn key(&mut self, k: Key) {
        let key = match k {
            Key::Enter | Key::ShiftEnter => r::Key::Enter,
            Key::Escape => r::Key::Escape,
            Key::Tab => r::Key::Tab,
            Key::Space => r::Key::Text(" ".to_owned()),
            Key::Up => r::Key::Up,
            Key::Down => r::Key::Down,
            Key::Left => r::Key::Left,
            Key::Right => r::Key::Right,
            Key::Char(c) => r::Key::Text(c.to_string()),
            Key::Ctrl(c) => r::Key::Command(c),
            Key::ContextMenu => r::Key::ContextMenu,
            Key::ShiftF10 => r::Key::Function(10),
            Key::Home => r::Key::Home,
            Key::End => r::Key::End,
            Key::PageUp => r::Key::PageUp,
            Key::PageDown => r::Key::PageDown,
        };
        let mut ev = r::KeyEvent::from(key);
        if matches!(k, Key::Ctrl(_)) {
            ev.mods.cmd = true;
            ev.mods.ctrl = true;
        }
        ev.mods.shift = matches!(k, Key::ShiftEnter | Key::ShiftF10);
        self.call(|rt| rt.key(ev));
    }
    #[cfg(test)]
    pub(crate) fn key_raw(&mut self, key: r::Key) {
        self.call(|rt| rt.key(r::KeyEvent::from(key)));
    }
    pub fn paste(&mut self, s: &str) {
        self.call(|rt| rt.paste(s));
    }
    pub fn wheel(&mut self, key: &str, dy: f32) {
        let (x, y) = self.point(key);
        self.wheel_at(x, y, 0., dy)
    }
    pub fn wheel_at(&mut self, x: f32, y: f32, dx: f32, dy: f32) {
        self.call(|rt| rt.wheel_xy(x, y, dx, dy));
    }
    pub fn state(&self) -> &S {
        &self.runtime.state
    }
    pub fn update(&mut self, f: impl FnOnce(&mut S, &mut Tx<'_>)) {
        self.call(|rt| rt.update(|s, tx| f(s, &mut bridge::tx(tx))));
    }
}
