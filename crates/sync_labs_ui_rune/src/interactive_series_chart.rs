use crate::button::{act, ring};
use crate::theme::{colour, text_style};
use crate::{Button, Freshness, Node, StatusPill, Theme, Tx};
use rune as r;
use std::{
    any::Any,
    collections::{HashMap, HashSet},
    rc::Rc,
};
pub use sync_labs_ui_core::chart::ValueScale;
use sync_labs_ui_core::chart::{Scale, line_runs};
pub use sync_labs_ui_core::series_view::{
    ChartData, ChartLayer, ChartWindow, LayerEdit, LayerKind, OhlcBar, SeriesPoint, SupportedView,
    sample_at_plot_x, valid_anchors, valid_layer_anchors, valid_volume, validate_ohlc,
};
use sync_labs_ui_tokens as tok;
const W: f32 = 400.;
const H: f32 = 180.;
const PAD: f32 = 8.;
fn xy_at(x: f32, y: f32, h: f32) -> [f32; 2] {
    [PAD + x * (W - 2. * PAD), PAD + y * (h - 2. * PAD)]
}
fn value(v: Option<f64>) -> String {
    v.filter(|v| v.is_finite())
        .map(|v| v.to_string())
        .unwrap_or_else(|| "Sem dado".into())
}
fn x_at(i: usize, n: usize) -> f32 {
    if n == 0 {
        0.5
    } else {
        (i as f32 + 0.5) / n as f32
    }
}
fn rectangle(s: r::Shape, a: [f32; 2], b: [f32; 2], c: r::Color) -> r::Shape {
    s.fill([a, [b[0], a[1]], b, [a[0], b[1]]], c)
}
fn y(s: Scale, v: f64) -> Option<f32> {
    s.position(v).map(|v| 1. - v as f32)
}
type HoverWire<E> = Rc<dyn Fn(E, Vec<Option<String>>, Option<String>) -> E>;

/// Selectable interval label supplied by the host; selecting one never aggregates observations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntervalOption {
    pub id: String,
    pub label: String,
}
impl IntervalOption {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}
/// Host-owned annotation pointer events. Coordinates are normalized inside the plotted area,
/// with [0, 0] at its top left and [1, 1] at its bottom right. Leaving the plot cancels
/// the gesture once; returning does not resume it. The host maps coordinates to raw data.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlotGesture {
    Begin([f32; 2]),
    Update([f32; 2]),
    End([f32; 2]),
    Cancel,
}
#[derive(Clone, Copy)]
struct ActivePlotGesture {
    mode: u64,
    serial: u64,
    plot_height: f32,
    rect: Option<[f32; 4]>,
    released: Option<[f32; 2]>,
    ready: bool,
}
/// App-owned mode and transient gesture state; keep it stable across views. Changing mode
/// invalidates any outstanding pointer completion. No data or annotation is stored here.
#[derive(Default)]
pub struct PlotGestureState {
    enabled: bool,
    mode: u64,
    serial: u64,
    active: Option<ActivePlotGesture>,
}
impl PlotGestureState {
    pub fn enabled(&self) -> bool {
        self.enabled
    }
    pub fn set_enabled(&mut self, enabled: bool) {
        if self.enabled != enabled {
            self.enabled = enabled;
            self.invalidate();
        }
    }
    /// Invalidate a gesture when another host annotation tool or relevant data is selected.
    pub fn invalidate(&mut self) {
        self.mode = self.mode.wrapping_add(1);
    }
    pub fn active(&self) -> bool {
        self.active.is_some()
    }
}
fn valid_rect(rect: [f32; 4]) -> bool {
    rect.into_iter().all(f32::is_finite) && rect[2] > 0. && rect[3] > 0.
}
fn normalized(d: &r::Drag, h: f32) -> Option<[f32; 2]> {
    if ![d.x, d.y, d.w, d.h].into_iter().all(f32::is_finite) || d.w <= 0. || d.h <= 0. {
        return None;
    }
    let p = [
        (d.x / d.w - PAD / W) / (1. - 2. * PAD / W),
        (d.y / d.h - PAD / h) / (1. - 2. * PAD / h),
    ];
    p.iter().all(|v| (0. ..=1.).contains(v)).then_some(p)
}
type GestureGuard = Rc<dyn Fn(&mut dyn Any) -> bool>;
type GestureAttach<E> = Rc<dyn Fn(E, String, f32) -> E>;
type Completion<E> = Box<dyn FnOnce(f32) -> E>;
type GestureCallback<S> = Rc<dyn Fn(&mut S, PlotGesture, &mut Tx<'_>)>;
type GestureStateAccess<S> = Rc<dyn for<'s> Fn(&'s mut S) -> Option<&'s mut PlotGestureState>>;
struct GestureWire {
    enabled: bool,
    mode: u64,
    guard: GestureGuard,
    attach: GestureAttach<r::El>,
    completion: Option<Completion<r::El>>,
}
fn cancel_gesture<S>(
    state: &mut S,
    get: &GestureStateAccess<S>,
    callback: &GestureCallback<S>,
    tx: &mut r::Tx,
) {
    if get(state)
        .and_then(|gesture| gesture.active.take())
        .is_some()
    {
        callback(state, PlotGesture::Cancel, &mut Tx::new(tx));
    }
}
fn wire_gesture<S: 'static>(
    el: r::El,
    key: String,
    mode: u64,
    plot_height: f32,
    get: GestureStateAccess<S>,
    callback: GestureCallback<S>,
) -> r::El {
    let layout_callback = callback.clone();
    let layout_get = get.clone();
    el.on_layout_tx(move |s: &mut S, rect, tx| {
        let active = layout_get(s).and_then(|gesture| gesture.active);
        if let Some(a) = active
            && a.mode == mode
            && (a.plot_height != plot_height || a.rect.is_some_and(|old| old != rect))
        {
            cancel_gesture(s, &layout_get, &layout_callback, tx);
            if a.released.is_none() {
                tx.cancel_pointer();
            }
        }
    })
    .on_drag(move |s: &mut S, d, tx| {
        let Some(gesture) = get(s) else {
            return;
        };
        let current = gesture.mode == mode && gesture.enabled;
        if d.phase == r::Phase::Down {
            if !current {
                return;
            }
            let Some(p) = normalized(d, plot_height) else {
                return;
            };
            cancel_gesture(s, &get, &callback, tx);
            let Some(gesture) = get(s).filter(|gesture| gesture.mode == mode && gesture.enabled)
            else {
                return;
            };
            gesture.serial = gesture.serial.wrapping_add(1);
            let serial = gesture.serial;
            gesture.active = Some(ActivePlotGesture {
                mode,
                serial,
                plot_height,
                rect: None,
                released: None,
                ready: false,
            });
            callback(s, PlotGesture::Begin(p), &mut Tx::new(tx));
            let f = callback.clone();
            let get = get.clone();
            tx.read_layout(key.clone(), move |s: &mut S, rect, tx| {
                let Some(gesture) = get(s) else {
                    return;
                };
                if let Some(a) = &mut gesture.active
                    && a.serial == serial
                {
                    if let Some(rect) = rect.filter(|rect| valid_rect(*rect)) {
                        a.rect = Some(rect);
                    } else {
                        cancel_gesture(s, &get, &f, tx);
                    }
                }
            });
            return;
        }
        let Some(a) = gesture
            .active
            .filter(|a| a.mode == mode && a.released.is_none())
        else {
            return;
        };
        if !current || d.cancelled() || a.plot_height != plot_height {
            cancel_gesture(s, &get, &callback, tx);
            return;
        }
        let Some(point) = normalized(d, plot_height) else {
            cancel_gesture(s, &get, &callback, tx);
            if d.phase == r::Phase::Move {
                tx.cancel_pointer();
            }
            return;
        };
        if d.phase == r::Phase::Move {
            callback(s, PlotGesture::Update(point), &mut Tx::new(tx));
        } else {
            let Some(active) = gesture.active.as_mut() else {
                return;
            };
            active.released = Some(point);
            let f = callback.clone();
            let key = key.clone();
            let get = get.clone();
            // A nested read runs next frame, before its commit. Mark ready for the
            // keyed completion mount, which checks the newly committed geometry.
            tx.read_layout(key.clone(), move |_: &mut S, _, tx| {
                let cleanup_key = key.clone();
                tx.read_layout(key, move |s: &mut S, _, tx| {
                    let Some(gesture) = get(s) else {
                        return;
                    };
                    let Some(active) = &mut gesture.active else {
                        return;
                    };
                    if active.serial != a.serial {
                        return;
                    }
                    if gesture.mode != mode || !gesture.enabled {
                        cancel_gesture(s, &get, &f, tx);
                        return;
                    }
                    active.ready = true;
                    // If the plot disappears, no completion node mounts: cancel
                    // the still-pending serial on the following frame.
                    tx.read_layout(cleanup_key, move |s: &mut S, _, tx| {
                        if get(s)
                            .and_then(|gesture| gesture.active)
                            .is_some_and(|a2| a2.serial == a.serial)
                        {
                            cancel_gesture(s, &get, &f, tx);
                        }
                    });
                });
            });
        }
    })
}
type ViewPlot<E> = Rc<dyn Fn(E, ChartWindow, usize, Option<GestureGuard>) -> E>;
struct ViewWire {
    button: Rc<dyn Fn(r::El, ChartWindow) -> r::El>,
    plot: ViewPlot<r::El>,
}
struct CrossWire {
    row: Rc<dyn Fn(r::El, String) -> r::El>,
    hover: HoverWire<r::El>,
}
/// Visual OHLC/series and optional volume. Every observation, interval, viewport and layer is
/// app-owned; invalid observations leave gaps. The first occurrence of a nonempty ID
/// owns its action across the whole dataset; duplicate or missing IDs are passive rows.
/// This component performs no market analysis.
/// ```
/// use sync_labs_ui_rune::{InteractiveSeriesChart,ChartData,Theme,Accent,ValueScale};
/// let _=InteractiveSeriesChart::new("chart","Series",&ChartData::default()).value_scale(ValueScale::Logarithmic).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct InteractiveSeriesChart<'a> {
    key: String,
    label: String,
    data: &'a ChartData,
    mode: SupportedView,
    value_scale: ValueScale,
    plot_height: f32,
    window: Option<ChartWindow>,
    intervals: &'a [IntervalOption],
    interval: Option<String>,
    layers: &'a [ChartLayer],
    crosshair: Option<String>,
    volume: bool,
    series_volume: Option<&'a HashMap<String, Option<f64>>>,
    freshness: Freshness,
    origin: (Option<String>, Option<String>),
    view: Option<ViewWire>,
    gesture: Option<GestureWire>,
    cross: Option<CrossWire>,
    interval_pick: Option<Rc<dyn Fn(r::El, String) -> r::El>>,
    layer: Option<Rc<dyn Fn(r::El, LayerEdit) -> r::El>>,
}
impl<'a> InteractiveSeriesChart<'a> {
    pub fn new(key: impl Into<String>, label: impl Into<String>, data: &'a ChartData) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            data,
            mode: SupportedView::Candles,
            value_scale: ValueScale::Linear,
            plot_height: H,
            window: None,
            intervals: &[],
            interval: None,
            layers: &[],
            crosshair: None,
            volume: true,
            series_volume: None,
            freshness: Freshness::Missing,
            origin: (None, None),
            view: None,
            gesture: None,
            cross: None,
            interval_pick: None,
            layer: None,
        }
    }
    pub fn mode(mut self, mode: SupportedView) -> Self {
        self.mode = mode;
        self
    }
    /// Select vertical spacing. Logarithmic mode leaves nonpositive observations as gaps.
    pub fn value_scale(mut self, mode: ValueScale) -> Self {
        self.value_scale = mode;
        self
    }
    /// Set the plot height in logical points (96..=640, default 180). Non-finite input
    /// falls back to 180; the volume plot and other content keep their original dimensions.
    /// ```
    /// use sync_labs_ui_rune::{InteractiveSeriesChart, ChartData};
    /// let data = ChartData::default();
    /// let _ = InteractiveSeriesChart::new("sensor", "Temperature", &data).plot_height(250.);
    /// ```
    pub fn plot_height(mut self, height: f32) -> Self {
        self.plot_height = if height.is_finite() {
            height.clamp(96., 640.)
        } else {
            H
        };
        self
    }
    pub fn viewport(mut self, w: ChartWindow) -> Self {
        self.window = Some(w);
        self
    }
    pub fn intervals(mut self, options: &'a [IntervalOption]) -> Self {
        self.intervals = options;
        self
    }
    pub fn selected_interval(mut self, id: Option<&str>) -> Self {
        self.interval = id.map(str::to_owned);
        self
    }
    pub fn layers(mut self, layers: &'a [ChartLayer]) -> Self {
        self.layers = layers;
        self
    }
    pub fn crosshair(mut self, id: Option<&str>) -> Self {
        self.crosshair = id.map(str::to_owned);
        self
    }
    /// Explicit host observation metadata, never inferred from rows.
    pub fn origin(mut self, source: Option<&str>, observed: Option<&str>) -> Self {
        self.origin = (source.map(str::to_owned), observed.map(str::to_owned));
        self
    }
    pub fn freshness(mut self, v: Freshness) -> Self {
        self.freshness = v;
        self
    }
    /// Supply volume for scalar series points by their stable host IDs.
    /// Line and area modes use only this explicit map; OHLC bars remain independent.
    /// Missing, nonfinite or negative values are unavailable, and zero is a valid value.
    pub fn series_volume(mut self, values: &'a HashMap<String, Option<f64>>) -> Self {
        self.series_volume = Some(values);
        self
    }
    /// Show the optional volume panel. Provided observations keep their textual values.
    pub fn volume(mut self, on: bool) -> Self {
        self.volume = on;
        self
    }
    pub fn on_viewport<S: 'static>(
        mut self,
        f: impl Fn(&mut S, ChartWindow, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        let press = f.clone();
        let plot = f.clone();
        self.view = Some(ViewWire {
            button: Rc::new(move |el, w| {
                let f = press.clone();
                act(move |s: &mut S, tx| f(s, w, tx)).apply(el)
            }),
            plot: Rc::new(move |el, w, len, guard| {
                let f = plot.clone();
                let g = f.clone();
                el.on_key(move |s: &mut S, ev, tx| {
                    let next = match &ev.key {
                        r::Key::Left => w.pan(-1, len),
                        r::Key::Right => w.pan(1, len),
                        r::Key::Home => w.pan(isize::MIN, len),
                        r::Key::End => w.pan(isize::MAX, len),
                        r::Key::Text(k) if k == "+" || k == "=" => w.zoom(-1, len),
                        r::Key::Text(k) if k == "-" => w.zoom(1, len),
                        _ => return false,
                    };
                    if next != w {
                        f(s, next, &mut Tx::new(tx))
                    }
                    true
                })
                .on_drag(move |s: &mut S, d, tx| {
                    if d.phase == r::Phase::Up
                        && !d.cancelled()
                        && d.w > 0.
                        && d.dx.abs() > 4.
                        && guard.as_ref().is_none_or(|f| f(s))
                    {
                        let delta = (-(d.dx / d.w) * (w.end - w.start) as f32).round() as isize;
                        let next = w.pan(delta, len);
                        if next != w {
                            g(s, next, &mut Tx::new(tx));
                        }
                    }
                })
            }),
        });
        self
    }
    /// Opt in to annotation gestures while the host mode is enabled. Call on every view,
    /// including disabled views; this lets old pointer routes reject stale mode completions.
    /// End is deferred until the committed post-release plot rectangle is checked. Origin or
    /// size changes cancel instead of changing the coordinate frame. Keep keyboard/form annotation
    /// entry in the host; these pointer coordinates are not data values.
    /// ```
    /// use sync_labs_ui_rune::{InteractiveSeriesChart, ChartData, PlotGesture, PlotGestureState};
    /// struct Sensor { gesture: PlotGestureState, events: Vec<PlotGesture> }
    /// let mut sensor = Sensor { gesture: PlotGestureState::default(), events: vec![] };
    /// sensor.gesture.set_enabled(true);
    /// let data = ChartData::default();
    /// let _ = InteractiveSeriesChart::new("sensor", "Temperature", &data)
    ///     .on_plot_gesture(&sensor.gesture, |s: &mut Sensor| &mut s.gesture,
    ///         |s, event, _| s.events.push(event));
    /// ```
    pub fn on_plot_gesture<S: 'static>(
        self,
        state: &PlotGestureState,
        get: fn(&mut S) -> &mut PlotGestureState,
        callback: impl Fn(&mut S, PlotGesture, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.on_plot_gesture_for(state, move |s| Some(get(s)), callback)
    }
    /// Variant for a dynamic panel collection. Capture a stable panel instance ID in the accessor
    /// and return `None` once it is removed; no further gesture callbacks are delivered for that panel.
    /// Use a fresh ID/key and gesture state for a new instance, not the removed ID.
    /// The host owns removal of its transient draft along with the panel.
    /// ```
    /// use std::collections::HashMap;
    /// use sync_labs_ui_rune::{InteractiveSeriesChart, ChartData, PlotGestureState};
    /// let mut panels = HashMap::from([(1u32, PlotGestureState::default())]);
    /// panels.get_mut(&1).unwrap().set_enabled(true);
    /// let id = 1;
    /// let data = ChartData::default();
    /// let _ = InteractiveSeriesChart::new(format!("sensor-{id}"), "Temperature", &data)
    ///     .on_plot_gesture_for(&panels[&id], move |s: &mut HashMap<u32, PlotGestureState>| s.get_mut(&id),
    ///         |_, _, _| {});
    /// ```
    pub fn on_plot_gesture_for<S: 'static>(
        mut self,
        state: &PlotGestureState,
        get: impl for<'s> Fn(&'s mut S) -> Option<&'s mut PlotGestureState> + 'static,
        callback: impl Fn(&mut S, PlotGesture, &mut Tx<'_>) + 'static,
    ) -> Self {
        let get: GestureStateAccess<S> = Rc::new(get);
        let mode = state.mode;
        let enabled = state.enabled;
        let callback: GestureCallback<S> = Rc::new(callback);
        let completion = state
            .active
            .filter(|a| a.ready && a.released.is_some() && a.mode == mode)
            .map(|a| {
                let plot_key = format!("{}-plot-gesture", self.key);
                let f = callback.clone();
                let get = get.clone();
                let completion_key = format!("{}-gesture-completion-{}", self.key, a.serial);
                let completion: Completion<r::El> = Box::new(move |plot_height| {
                    r::el()
                        .key(completion_key)
                        .size(0., 0.)
                        .a11y_hidden()
                        .on_mount(move |_: &mut S, tx| {
                            let f = f.clone();
                            let get = get.clone();
                            tx.read_layout(plot_key.clone(), move |s: &mut S, rect, tx| {
                                let Some(gesture) = get(s) else {
                                    return;
                                };
                                let Some(active) =
                                    gesture.active.filter(|current| current.serial == a.serial)
                                else {
                                    return;
                                };
                                let Some(point) = active.released else {
                                    return;
                                };
                                let valid = gesture.mode == mode
                                    && gesture.enabled
                                    && active.rect.is_some()
                                    && active.rect == rect
                                    && active.plot_height == plot_height;
                                gesture.active = None;
                                f(
                                    s,
                                    if valid {
                                        PlotGesture::End(point)
                                    } else {
                                        PlotGesture::Cancel
                                    },
                                    &mut Tx::new(tx),
                                );
                            });
                        })
                });
                completion
            });
        let guard_get = get.clone();
        self.gesture = Some(GestureWire {
            enabled,
            mode,
            guard: Rc::new(move |s| {
                s.downcast_mut::<S>().is_some_and(|s| {
                    guard_get(s).is_some_and(|state| state.mode == mode && state.enabled == enabled)
                })
            }),
            attach: Rc::new(move |el, key, plot_height| {
                wire_gesture(el, key, mode, plot_height, get.clone(), callback.clone())
            }),
            completion,
        });
        self
    }
    pub fn on_crosshair<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        let row = f.clone();
        let hover = f.clone();
        self.cross = Some(CrossWire {
            row: Rc::new(move |el, id| {
                let f = row.clone();
                act(move |s: &mut S, tx| f(s, id.clone(), tx)).apply(el)
            }),
            hover: Rc::new(move |el, ids, current| {
                let f = hover.clone();
                el.on_pointer_move_local(move |s: &mut S, p, tx| {
                    if !p.pressing
                        && let Some(i) = sample_at_plot_x(
                            f64::from(p.x),
                            f64::from(p.w),
                            f64::from(PAD / W),
                            ids.len(),
                        )
                        && let Some(Some(id)) = ids.get(i)
                        && current.as_ref() != Some(id)
                    {
                        f(s, id.clone(), &mut Tx::new(tx));
                    }
                })
            }),
        });
        self
    }
    pub fn on_interval<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.interval_pick = Some(Rc::new(move |el, id| {
            let f = f.clone();
            act(move |s: &mut S, tx| f(s, id.clone(), tx)).apply(el)
        }));
        self
    }
    pub fn on_layer_edit<S: 'static>(
        mut self,
        f: impl Fn(&mut S, LayerEdit, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.layer = Some(Rc::new(move |el, edit| {
            let f = f.clone();
            act(move |s: &mut S, tx| f(s, edit.clone(), tx)).apply(el)
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key;
        let h = self.plot_height;
        let xy = |x, y| xy_at(x, y, h);
        let candle = self.mode == SupportedView::Candles;
        let len = if candle {
            self.data.bars.len()
        } else {
            self.data.series.len()
        };
        let w = self
            .window
            .unwrap_or(ChartWindow { start: 0, end: len })
            .clamp(len);
        let n = w.end - w.start;
        let mut root = r::col()
            .key(key.clone())
            .role("group")
            .label(self.label.clone())
            .a11y_value(format!("Janela {} a {} de {len}", w.start, w.end))
            .w_full()
            .gap(tok::SPACE.s)
            .padding(tok::SPACE.m)
            // .series-shell{border-radius:6px} (interactive-series-chart-2.html) is radius.check.
            .radius(tok::RADIUS.check)
            .fill(colour(q.card))
            .border(1., colour(q.sep))
            .child(
                r::text(self.label)
                    .font(text_style(tok::TYPE.section))
                    .color(colour(q.text)),
            );
        root = root.child(
            StatusPill::new(format!("{key}-freshness"), "Dados", self.freshness.kind())
                .freshness(self.freshness)
                .origin(
                    self.origin.0.as_deref().unwrap_or("Sem fonte"),
                    self.origin.1.as_deref().unwrap_or("Sem horario"),
                )
                .build(t)
                .el,
        );
        let mut controls = r::row().w_full().flex_wrap().gap(tok::SPACE.xs);
        let interval_label = self
            .interval
            .as_ref()
            .and_then(|id| self.intervals.iter().find(|v| &v.id == id))
            .map(|v| v.label.as_str())
            .unwrap_or("Sem intervalo");
        controls = controls.child(r::text(interval_label).color(colour(q.text2)));
        let mut seen = HashSet::new();
        for option in self.intervals {
            if option.id.is_empty() || !seen.insert(&option.id) {
                continue;
            }
            let mut el = Button::row(
                format!("{key}-interval-{}", option.id),
                option.label.clone(),
            )
            .build(t)
            .el
            .w(90.)
            .focus_selected(self.interval.as_ref() == Some(&option.id))
            .checked(self.interval.as_ref() == Some(&option.id));
            if let Some(f) = &self.interval_pick {
                el = f(ring(el, t, 1.), option.id.clone())
            } else {
                el = el.disabled(true)
            }
            controls = controls.child(el)
        }
        for (suffix, label, next) in [
            ("pan-left", "Earlier", w.pan(-1, len)),
            ("pan-right", "Later", w.pan(1, len)),
            ("zoom-in", "Zoom +", w.zoom(-1, len)),
            ("zoom-out", "Zoom -", w.zoom(1, len)),
            ("home", "First", w.pan(isize::MIN, len)),
            ("end", "Last", w.pan(isize::MAX, len)),
        ] {
            let mut el = Button::row(format!("{key}-{suffix}"), label)
                .build(t)
                .el
                .w(92.);
            if next != w
                && let Some(f) = &self.view
            {
                el = (f.button)(ring(el, t, 1.), next)
            } else {
                el = el.disabled(true)
            }
            controls = controls.child(el)
        }
        root = root.child(controls);
        let bars = if candle {
            &self.data.bars[w.start..w.end]
        } else {
            &[]
        };
        let points = if candle {
            &[]
        } else {
            &self.data.series[w.start..w.end]
        };
        let log = self.value_scale == ValueScale::Logarithmic;
        let valid_bar = |b: &OhlcBar| validate_ohlc(b) && (!log || b.low > 0.);
        let values: Vec<Option<f64>> = if candle {
            bars.iter()
                .filter(|b| valid_bar(b))
                .flat_map(|b| [Some(b.low), Some(b.high)])
                .collect()
        } else {
            points.iter().map(|p| p.value).collect()
        };
        let scale = if log {
            Scale::logarithmic(values.iter().copied())
        } else {
            Scale::new(values.iter().copied(), false)
        };
        let mut shape = r::Shape::new().stroke(
            [[PAD, PAD], [PAD, h - PAD], [W - PAD, h - PAD]],
            1.,
            colour(q.text2),
        );
        if let Some(scale) = scale {
            let min = values
                .iter()
                .flatten()
                .copied()
                .filter(|v| v.is_finite() && (!log || *v > 0.))
                .reduce(f64::min);
            let max = values
                .iter()
                .flatten()
                .copied()
                .filter(|v| v.is_finite() && (!log || *v > 0.))
                .reduce(f64::max);
            root = root.child(
                r::text(format!(
                    "{}Faixa: {} a {}",
                    if log { "Logaritmica - " } else { "" },
                    value(min),
                    value(max)
                ))
                .key(format!("{key}-axis"))
                .color(colour(q.text2))
                .wrap(),
            );
            if candle {
                let half = (0.26 / n.max(1) as f32).min(0.08);
                for (i, b) in bars.iter().enumerate() {
                    if !valid_bar(b) {
                        continue;
                    }
                    let x = x_at(i, n);
                    let high = y(scale, b.high).unwrap();
                    let low = y(scale, b.low).unwrap();
                    let open = y(scale, b.open).unwrap();
                    let close = y(scale, b.close).unwrap();
                    let ink = colour(if b.close >= b.open {
                        q.green_text
                    } else {
                        q.red_text
                    });
                    shape = shape.stroke([xy(x, high), xy(x, low)], 1., ink);
                    let a = xy(x - half, open.min(close));
                    let mut z = xy(x + half, open.max(close));
                    if z[1] - a[1] < 2. {
                        z[1] = (a[1] + 2.).min(h - PAD);
                    }
                    shape = if z[1] - a[1] < 1. {
                        shape.stroke([a, [z[0], a[1]]], 2., ink)
                    } else {
                        rectangle(shape, a, z, ink)
                    }
                }
            } else {
                let values: Vec<_> = points.iter().map(|p| p.value).collect();
                let baseline = if log {
                    1.
                } else {
                    crate::charts::baseline(scale)
                };
                for run in line_runs(&values, scale) {
                    let coords: Vec<_> = run
                        .into_iter()
                        .map(|[x, y]| {
                            xy(
                                if n <= 1 {
                                    0.5
                                } else {
                                    (x * (n - 1) as f32 + 0.5) / n as f32
                                },
                                y,
                            )
                        })
                        .collect();
                    if self.mode == SupportedView::Area {
                        let base = xy(0., baseline)[1];
                        for pair in coords.windows(2) {
                            let a = pair[0];
                            let b = pair[1];
                            if (a[1] - base) * (b[1] - base) < 0. {
                                let cross = a[0] + (b[0] - a[0]) * (base - a[1]) / (b[1] - a[1]);
                                shape = shape
                                    .fill(
                                        [a, [cross, base], [a[0], base]],
                                        colour(q.accent).alpha(0.2),
                                    )
                                    .fill(
                                        [[cross, base], b, [b[0], base]],
                                        colour(q.accent).alpha(0.2),
                                    );
                            } else {
                                shape = shape.fill(
                                    [a, b, [b[0], base], [a[0], base]],
                                    colour(q.accent).alpha(0.2),
                                );
                            }
                        }
                    }
                    if coords.len() > 1 {
                        shape = shape.stroke(coords.clone(), 2., colour(q.accent))
                    }
                    for p in coords {
                        shape = rectangle(
                            shape,
                            [p[0] - 2., p[1] - 2.],
                            [p[0] + 2., p[1] + 2.],
                            colour(q.accent),
                        );
                    }
                }
            }
        } else {
            root = root.child(
                r::text(if log {
                    "Sem dados positivos para escala logaritmica"
                } else {
                    "Sem dados validos"
                })
                .key(format!("{key}-empty"))
                .role("status")
                .color(colour(q.text2)),
            )
        }
        // A duplicate remains malformed when its original scrolls outside the active window.
        let mut used: HashSet<_> = if candle {
            self.data.bars[..w.start].iter().map(|b| &b.id).collect()
        } else {
            self.data.series[..w.start].iter().map(|p| &p.id).collect()
        };
        let identities: Vec<_> = if candle {
            bars.iter().map(|b| &b.id).collect::<Vec<_>>()
        } else {
            points.iter().map(|p| &p.id).collect::<Vec<_>>()
        }
        .into_iter()
        .map(|id| (!id.is_empty() && used.insert(id)).then(|| id.clone()))
        .collect();
        if let Some(id) = &self.crosshair
            && let Some(i) = identities.iter().position(|v| v.as_ref() == Some(id))
        {
            let x = xy(x_at(i, n), 0.)[0];
            shape = shape.stroke([[x, PAD], [x, h - PAD]], 1., colour(q.accent_text));
            let selected = if candle {
                bars.get(i).filter(|b| valid_bar(b)).map(|b| b.close)
            } else {
                points.get(i).and_then(|p| p.value)
            };
            if let Some(y) = scale.and_then(|s| selected.and_then(|v| y(s, v))) {
                let y = xy(0., y)[1];
                shape = shape.stroke([[PAD, y], [W - PAD, y]], 1., colour(q.accent_text));
            }
        }
        let mut layers = r::col().w_full().gap(tok::SPACE.xs);
        let mut annotations = Vec::new();
        let mut seen = HashSet::new();
        for layer in self.layers {
            if layer.id.is_empty() || !seen.insert(&layer.id) {
                continue;
            }
            let valid = valid_layer_anchors(layer.kind, &layer.anchors);
            if layer.visible && valid {
                let pts: Vec<_> = layer
                    .anchors
                    .iter()
                    .map(|[x, y]| xy(*x as f32, *y as f32))
                    .collect();
                let ink = colour(q.orange);
                match layer.kind {
                    LayerKind::Line => shape = shape.stroke(pts, 2., ink),
                    LayerKind::Area => {
                        shape = shape.fill_path_with(
                            &r::Path::new().polygon(pts),
                            r::FillRule::EvenOdd,
                            ink.alpha(0.16),
                        )
                    }
                    LayerKind::Horizontal => {
                        let y = pts[0][1];
                        shape = shape.stroke([[PAD, y], [W - PAD, y]], 2., ink)
                    }
                    LayerKind::Vertical => {
                        let x = pts[0][0];
                        shape = shape.stroke([[x, PAD], [x, h - PAD]], 2., ink)
                    }
                    LayerKind::Rect if pts.len() >= 2 => {
                        let a = pts[0];
                        let z = pts[1];
                        shape = shape.stroke_with(
                            vec![a, [z[0], a[1]], z, [a[0], z[1]]],
                            true,
                            2.,
                            r::LineCap::Butt,
                            ink,
                        )
                    }
                    LayerKind::Marker | LayerKind::Text => {
                        let p = pts[0];
                        shape =
                            rectangle(shape, [p[0] - 3., p[1] - 3.], [p[0] + 3., p[1] + 3.], ink)
                    }
                    _ => {}
                }
            }
            if layer.visible && valid && layer.kind == LayerKind::Text {
                let [x, y] = xy(layer.anchors[0][0] as f32, layer.anchors[0][1] as f32);
                // Fractional spacers mirror the view-box transform. Near an edge keep the label on-screen beside the marker.
                annotations.push(
                    r::col()
                        .absolute(0., 0.)
                        .w_full()
                        .h_full()
                        .a11y_hidden()
                        .child(r::el().h_frac((y / h).min(0.85)))
                        .child(
                            r::row()
                                .w_full()
                                .child(r::el().w_frac((x / W).min(0.78)))
                                .child(
                                    r::text(layer.label.clone())
                                        .key(format!("{key}-layer-text-{}", layer.id))
                                        .font(text_style(tok::TYPE.caption_strong))
                                        .color(colour(q.text))
                                        .max_w(140.)
                                        .shrink()
                                        .wrap(),
                                ),
                        ),
                );
            }
            let label = format!(
                "{} - {}{}",
                layer.label,
                if layer.visible { "Visivel" } else { "Oculta" },
                if valid { "" } else { " - Geometria invalida" }
            );
            let mut el = Button::row(format!("{key}-layer-{}", layer.id), label)
                .build(t)
                .el
                .checked(layer.visible);
            if let Some(f) = &self.layer {
                el = f(
                    ring(el, t, 1.),
                    LayerEdit::Visibility {
                        id: layer.id.clone(),
                        visible: !layer.visible,
                    },
                );
            } else {
                el = el.disabled(true)
            }
            let mut controls = r::row().w_full().flex_wrap().gap(tok::SPACE.xs).child(el);
            if valid && let Some(f) = &self.layer {
                for (suffix, label, dx, dy) in [
                    ("left", "Left", -0.025, 0.),
                    ("right", "Right", 0.025, 0.),
                    ("up", "Up", 0., -0.025),
                    ("down", "Down", 0., 0.025),
                ] {
                    let anchors = layer
                        .anchors
                        .iter()
                        .map(|p| [(p[0] + dx).clamp(0., 1.), (p[1] + dy).clamp(0., 1.)])
                        .collect();
                    let button = Button::row(format!("{key}-layer-{}-{suffix}", layer.id), label)
                        .build(t)
                        .el
                        .label(format!("Move {} {label}", layer.label))
                        .w(64.);
                    controls = controls.child(f(
                        ring(button, t, 1.),
                        LayerEdit::Anchors {
                            id: layer.id.clone(),
                            anchors,
                        },
                    ));
                }
            }
            layers = layers.child(controls);
        }
        let gesture_mode = self.gesture.as_ref().is_some_and(|g| g.enabled);
        let plot_key = if gesture_mode {
            format!("{key}-plot-gesture")
        } else {
            format!("{key}-plot")
        };
        let mut plot = r::canvas(shape.view_box(W, h))
            .key(plot_key.clone())
            .role("group")
            .label(if gesture_mode {
                "Anotacao por ponteiro; setas movem a janela, mais e menos ajustam escala"
            } else {
                "Grafico interativo; setas movem a janela, mais e menos ajustam escala"
            })
            .w_full()
            .h(h);
        if let Some(f) = &self.view {
            plot = (f.plot)(
                ring(plot, t, 1.),
                w,
                len,
                self.gesture.as_ref().map(|g| g.guard.clone()),
            )
        }
        if let Some(f) = &self.cross {
            plot = (f.hover)(plot, identities.clone(), self.crosshair.clone())
        }
        let mut plot_frame = r::col().w_full().h(h);
        if let Some(g) = &self.gesture {
            plot_frame = plot_frame.key(format!("{key}-plot-mode-{}", g.mode));
            if g.enabled {
                plot = (g.attach)(plot, plot_key, h);
            }
        }
        plot_frame = plot_frame.child(plot).children(annotations);
        if let Some(g) = self.gesture
            && let Some(completion) = g.completion
        {
            plot_frame = plot_frame.child(completion(h));
        }
        root = root.child(plot_frame);
        let volumes: Option<Vec<_>> = if candle {
            Some(bars.iter().map(|b| valid_volume(b.volume)).collect())
        } else {
            self.series_volume.map(|provided| {
                identities
                    .iter()
                    .map(|id| {
                        valid_volume(
                            id.as_deref()
                                .and_then(|id| provided.get(id).copied().flatten()),
                        )
                    })
                    .collect()
            })
        };
        if self.volume
            && let Some(vol) = &volumes
        {
            let max = vol.iter().flatten().copied().fold(0., f64::max);
            let mut volume =
                r::Shape::new().stroke([[PAD, H - PAD], [W - PAD, H - PAD]], 1., colour(q.text2));
            for (i, v) in vol.iter().enumerate() {
                if let Some(v) = v {
                    let share = if max > 0. { (*v / max) as f32 } else { 0. };
                    let x = x_at(i, n);
                    let half = (0.25 / n.max(1) as f32).min(0.09);
                    let a = xy_at(x - half, 1. - share, H);
                    let b = xy_at(x + half, 1., H);
                    volume = if *v == 0. {
                        volume.stroke([a, b], 2., colour(q.accent_text))
                    } else {
                        rectangle(volume, a, b, colour(q.accent))
                    }
                }
            }
            let caption = if !candle && vol.iter().all(Option::is_none) {
                r::text("Volume: Sem dados validos").role("status")
            } else {
                r::text("Volume fornecido pelo host")
            };
            root = root.child(caption.color(colour(q.text2))).child(
                r::canvas(volume.view_box(W, H))
                    .key(format!("{key}-volume"))
                    .w_full()
                    .h(64.)
                    .a11y_hidden(),
            );
        }
        root = root.child(layers);
        let mut observations = r::col()
            .role("list")
            .label("Valores")
            .focus_group()
            .w_full()
            .gap(tok::SPACE.xs);
        for i in 0..n {
            let (time, mut description) = if candle {
                let b = &bars[i];
                (
                    b.time_label.clone(),
                    if validate_ohlc(b) {
                        format!(
                            "O {} H {} L {} C {}; Volume {}",
                            b.open,
                            b.high,
                            b.low,
                            b.close,
                            value(valid_volume(b.volume))
                        )
                    } else {
                        format!("Sem dado; Volume {}", value(valid_volume(b.volume)))
                    },
                )
            } else {
                let p = &points[i];
                let mut description = value(p.value);
                if let Some(volumes) = &volumes {
                    description.push_str(&format!("; Volume {}", value(volumes[i])));
                }
                (p.time_label.clone(), description)
            };
            if log
                && (if candle {
                    validate_ohlc(&bars[i]) && bars[i].low <= 0.
                } else {
                    points[i].value.is_some_and(|v| v.is_finite() && v <= 0.)
                })
            {
                description.push_str(" - Fora do dominio logaritmico");
            }
            let id = identities[i].as_deref();
            let selected = id.is_some() && id == self.crosshair.as_deref();
            let author_key = match id {
                Some(id) => format!("{key}-point-{id}"),
                None => format!("{key}-invalid-point@{}", w.start + i),
            };
            let mut row = r::col()
                .key(author_key)
                .role("listitem")
                .label(format!("{time}: {description}"))
                .a11y_value(description.clone())
                .w_full()
                .padding(tok::SPACE.xs)
                .radius(tok::RADIUS.control)
                .fill(colour(if selected { q.fill2 } else { q.card }))
                .child(
                    r::text(time)
                        .font(text_style(tok::TYPE.callout_strong))
                        .color(colour(q.text))
                        .wrap(),
                )
                .child(r::text(description).color(colour(q.text2)).wrap());
            if let (Some(f), Some(id)) = (&self.cross, id) {
                row = (f.row)(
                    ring(
                        row.role("button")
                            .checked(selected)
                            .focus_selected(selected),
                        t,
                        1.,
                    ),
                    id.to_owned(),
                )
            }
            observations = observations.child(row)
        }
        Node::from_el(root.child(observations))
    }
}
