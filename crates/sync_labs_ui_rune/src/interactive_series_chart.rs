use crate::button::{act, ring};
use crate::theme::{colour, text_style};
use crate::{Button, Freshness, Node, StatusPill, Theme, Tx};
use rune as r;
use std::{collections::HashSet, rc::Rc};
use sync_labs_ui_core::chart::{Scale, line_runs};
pub use sync_labs_ui_core::series_view::{
    ChartData, ChartLayer, ChartWindow, LayerEdit, LayerKind, OhlcBar, SeriesPoint, SupportedView,
    sample_at_plot_x, valid_anchors, valid_layer_anchors, valid_volume, validate_ohlc,
};
use sync_labs_ui_tokens as tok;
const W: f32 = 400.;
const H: f32 = 180.;
const PAD: f32 = 8.;
fn xy(x: f32, y: f32) -> [f32; 2] {
    [PAD + x * (W - 2. * PAD), PAD + y * (H - 2. * PAD)]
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
struct ViewWire {
    button: Rc<dyn Fn(r::El, ChartWindow) -> r::El>,
    plot: Rc<dyn Fn(r::El, ChartWindow, usize) -> r::El>,
}
struct CrossWire {
    row: Rc<dyn Fn(r::El, String) -> r::El>,
    hover: HoverWire<r::El>,
}
/// Visual OHLC/series and optional volume. Every observation, interval, viewport and layer is
/// app-owned; invalid observations leave gaps. This component performs no market analysis.
/// ```
/// use sync_labs_ui_rune::{InteractiveSeriesChart,ChartData,Theme,Accent};
/// let _=InteractiveSeriesChart::new("chart","Series",&ChartData::default()).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct InteractiveSeriesChart<'a> {
    key: String,
    label: String,
    data: &'a ChartData,
    mode: SupportedView,
    window: Option<ChartWindow>,
    intervals: &'a [IntervalOption],
    interval: Option<String>,
    layers: &'a [ChartLayer],
    crosshair: Option<String>,
    volume: bool,
    freshness: Freshness,
    origin: (Option<String>, Option<String>),
    view: Option<ViewWire>,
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
            window: None,
            intervals: &[],
            interval: None,
            layers: &[],
            crosshair: None,
            volume: true,
            freshness: Freshness::Missing,
            origin: (None, None),
            view: None,
            cross: None,
            interval_pick: None,
            layer: None,
        }
    }
    pub fn mode(mut self, mode: SupportedView) -> Self {
        self.mode = mode;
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
            plot: Rc::new(move |el, w, len| {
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
                    if d.phase == r::Phase::Up && !d.cancelled() && d.w > 0. && d.dx.abs() > 4. {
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
        let values: Vec<Option<f64>> = if candle {
            bars.iter()
                .filter(|b| validate_ohlc(b))
                .flat_map(|b| [Some(b.low), Some(b.high)])
                .collect()
        } else {
            points.iter().map(|p| p.value).collect()
        };
        let scale = Scale::new(values.iter().copied(), false);
        let mut shape = r::Shape::new().stroke(
            [[PAD, PAD], [PAD, H - PAD], [W - PAD, H - PAD]],
            1.,
            colour(q.text2),
        );
        if let Some(scale) = scale {
            let min = values
                .iter()
                .flatten()
                .copied()
                .filter(|v| v.is_finite())
                .reduce(f64::min);
            let max = values
                .iter()
                .flatten()
                .copied()
                .filter(|v| v.is_finite())
                .reduce(f64::max);
            root = root.child(
                r::text(format!("Faixa: {} a {}", value(min), value(max)))
                    .key(format!("{key}-axis"))
                    .color(colour(q.text2))
                    .wrap(),
            );
            if candle {
                let half = (0.26 / n.max(1) as f32).min(0.08);
                for (i, b) in bars.iter().enumerate() {
                    if !validate_ohlc(b) {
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
                        z[1] = (a[1] + 2.).min(H - PAD);
                    }
                    shape = if z[1] - a[1] < 1. {
                        shape.stroke([a, [z[0], a[1]]], 2., ink)
                    } else {
                        rectangle(shape, a, z, ink)
                    }
                }
            } else {
                let values: Vec<_> = points.iter().map(|p| p.value).collect();
                let baseline = crate::charts::baseline(scale);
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
                r::text("Sem dados validos")
                    .key(format!("{key}-empty"))
                    .role("status")
                    .color(colour(q.text2)),
            )
        }
        let mut used = HashSet::new();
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
            shape = shape.stroke([[x, PAD], [x, H - PAD]], 1., colour(q.accent_text));
            let selected = if candle {
                bars.get(i).filter(|b| validate_ohlc(b)).map(|b| b.close)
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
                        shape = shape.stroke([[x, PAD], [x, H - PAD]], 2., ink)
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
                        .child(r::el().h_frac((y / H).min(0.85)))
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
        let mut plot = r::canvas(shape.view_box(W, H))
            .key(format!("{key}-plot"))
            .role("group")
            .label("Grafico interativo; setas movem a janela, mais e menos ajustam escala")
            .w_full()
            .h(H);
        if let Some(f) = &self.view {
            plot = (f.plot)(ring(plot, t, 1.), w, len)
        }
        if let Some(f) = &self.cross {
            plot = (f.hover)(plot, identities.clone(), self.crosshair.clone())
        }
        root = root.child(r::col().w_full().h(H).child(plot).children(annotations));
        if candle && self.volume {
            let vol: Vec<_> = bars.iter().map(|b| valid_volume(b.volume)).collect();
            let max = vol.iter().flatten().copied().fold(0., f64::max);
            let mut volume =
                r::Shape::new().stroke([[PAD, H - PAD], [W - PAD, H - PAD]], 1., colour(q.text2));
            for (i, v) in vol.iter().enumerate() {
                if let Some(v) = v {
                    let share = if max > 0. { (*v / max) as f32 } else { 0. };
                    let x = x_at(i, n);
                    let half = (0.25 / n.max(1) as f32).min(0.09);
                    let a = xy(x - half, 1. - share);
                    let b = xy(x + half, 1.);
                    volume = if *v == 0. {
                        volume.stroke([a, b], 2., colour(q.accent_text))
                    } else {
                        rectangle(volume, a, b, colour(q.accent))
                    }
                }
            }
            root = root
                .child(r::text("Volume fornecido pelo host").color(colour(q.text2)))
                .child(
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
            let (time, description) = if candle {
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
                (p.time_label.clone(), value(p.value))
            };
            let id = identities[i].as_deref();
            let selected = id.is_some() && id == self.crosshair.as_deref();
            let stable = id
                .map(str::to_owned)
                .unwrap_or_else(|| format!("invalid-{i}"));
            let mut row = r::col()
                .key(format!("{key}-point-{stable}"))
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
