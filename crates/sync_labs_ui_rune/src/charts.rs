//! Candidate charts use a responsive view box plus visible, keyed textual observations.
use crate::button::{act, ring};
use crate::theme::{colour, text_style};
use crate::{Accent, Node, Theme, Tx};
use rune as r;
use std::rc::Rc;
pub use sync_labs_ui_core::chart::{ChartPoint, ChartSeries, ScatterPoint};
use sync_labs_ui_core::chart::{
    HeatDomain, Scale, Total, cell, fraction, line_position, line_runs, nonnegative_total, shares,
};
use sync_labs_ui_tokens as tok;

const W: f32 = 320.;
const H: f32 = 160.;
const PAD: f32 = 8.;
const BAR_LABEL_SPACE: f32 = 20.;
fn paint(t: &Theme, i: usize) -> r::Color {
    colour(
        t.with_accent(Accent::ALL[i % Accent::ALL.len()])
            .tone()
            .accent,
    )
}
fn say(value: Option<f64>) -> String {
    value
        .filter(|v| v.is_finite())
        .map(|v| {
            let plain = v.to_string();
            if plain.len() > 20 {
                format!("{v:e}")
            } else {
                plain
            }
        })
        .unwrap_or_else(|| "Sem dado".into())
}
fn percent(value: Option<f64>) -> String {
    value
        .filter(|v| v.is_finite() && (*v * 100.).is_finite())
        .map(|v| format!("{:.1}%", v * 100.).replace(".0%", "%"))
        .unwrap_or_else(|| "\u{2014}".into())
}
fn heading(label: &str, t: &Theme) -> r::El {
    r::text(label)
        .role("heading")
        .font(text_style(tok::TYPE.section))
        .color(colour(t.tone().text))
        .wrap_anywhere()
        .min_w(0.)
        .shrink()
}
fn frame(key: &str, label: &str, t: &Theme) -> r::El {
    r::col()
        .key(key.to_owned())
        .role("group")
        .label(label.to_owned())
        .w_full()
        .gap(tok::SPACE.s)
        .padding(tok::SPACE.m)
        .radius(tok::RADIUS.card)
        .border(1., colour(t.tone().sep))
        .fill(colour(t.tone().card))
        .child(heading(label, t))
}
fn compact_frame(key: &str, label: &str, t: &Theme) -> r::El {
    // .chart-wrap{border-radius:5px} (line-area-chart-2.html, funnel-chart-2.html, sparkline-2.html):
    // nearest token radius.check, 1 px off.
    frame(key, label, t).radius(tok::RADIUS.check)
}
fn empty(key: &str, t: &Theme) -> r::El {
    r::text("Sem dados v\u{e1}lidos")
        .key(format!("{key}-empty"))
        .role("status")
        .color(colour(t.tone().text2))
        .wrap_anywhere()
        .min_w(0.)
        .shrink()
}
fn plot(key: &str, shape: r::Shape, height: f32) -> r::El {
    r::canvas(shape.view_box(W, H))
        .key(format!("{key}-plot"))
        .w_full()
        .h(height)
        .a11y_hidden()
}
fn plot_with_mark(key: &str, shape: r::Shape, mark: Option<r::Shape>, height: f32) -> r::El {
    let mut root = r::el()
        .key(format!("{key}-plot-frame"))
        .w_full()
        .h(height)
        .shrink()
        .min_w(0.)
        .child(plot(key, shape, height));
    if let Some(mark) = mark {
        root = root.child(
            r::canvas(mark.view_box(W, H))
                .key(format!("{key}-selected-mark"))
                .pin(Some(0.), Some(0.), Some(0.), Some(0.))
                .a11y_hidden(),
        );
    }
    root
}
fn grid_shape(t: &Theme, vertical: bool) -> r::Shape {
    let mut shape = r::Shape::new();
    for p in [0., 0.5, 1.] {
        shape = if vertical {
            let y = xy([0., p])[1];
            shape.stroke([[PAD, y], [W - PAD, y]], 1., colour(t.tone().sep))
        } else {
            let x = xy([p, 0.])[0];
            shape.stroke([[x, PAD], [x, H - PAD]], 1., colour(t.tone().sep))
        };
    }
    shape
}
fn axis_text(label: impl Into<String>, t: &Theme) -> r::El {
    r::text(label)
        .font(text_style(tok::TYPE.caption))
        .color(colour(t.tone().text2))
        .wrap_anywhere()
        .min_w(0.)
        .shrink()
}
fn chart_legend(key: &str, series: &[ChartSeries], t: &Theme) -> r::El {
    r::row()
        .key(format!("{key}-legend"))
        .role("group")
        .label("Séries")
        .w_full()
        .flex_wrap()
        .gap(tok::SPACE.s)
        .children(series.iter().enumerate().map(|(i, s)| {
            r::row()
                .shrink()
                .min_w(0.)
                .gap(tok::SPACE.xs)
                .center_y()
                .child(
                    r::el()
                        .size(10., 10.)
                        .radius(3.)
                        .fill(paint(t, i))
                        .a11y_hidden(),
                )
                .child(axis_text(s.label.clone(), t))
        }))
}
type Pick<E> = Rc<dyn Fn(E, usize, usize) -> E>;

/// Line categories use the very same padded view-box fractions as their plotted points.
/// Endpoint labels wrap inward; interior labels are centered on their observation.
fn vertical_categories(key: &str, categories: Vec<String>, line: bool, t: &Theme) -> r::El {
    let slots = categories.len();
    let pad = PAD / W;
    let width = 1. - 2. * pad;
    let step = if line && slots > 1 {
        line_position(1, slots) * width
    } else {
        width / slots.max(1) as f32
    };
    r::row()
        .key(format!("{key}-categories"))
        .role("group")
        .label("Categorias")
        .w_full()
        .child(r::el().w_frac(pad).a11y_hidden())
        .children(categories.into_iter().enumerate().map(|(i, v)| {
            let (span, align) = if !line || slots <= 1 {
                (step, r::Align::Center)
            } else if i == 0 {
                (step / 2., r::Align::Start)
            } else if i == slots - 1 {
                (step / 2., r::Align::End)
            } else {
                (step, r::Align::Center)
            };
            axis_text(v, t)
                .key(format!("{key}-category-{i}"))
                .w_frac(span)
                .align(align)
        }))
        .child(r::el().w_frac(pad).a11y_hidden())
}
fn chart_axes(
    key: &str,
    series: &[ChartSeries],
    scale: Scale,
    plot: r::El,
    vertical: bool,
    line: bool,
    t: &Theme,
) -> r::El {
    let slots = series
        .iter()
        .map(|s| s.points.len())
        .max()
        .unwrap_or(0)
        .max(1);
    let categories: Vec<_> = (0..slots)
        .map(|i| {
            let mut labels = Vec::new();
            for s in series {
                if let Some(p) = s.points.get(i)
                    && !labels.contains(&p.label)
                {
                    labels.push(p.label.clone());
                }
            }
            labels.join(" / ")
        })
        .collect();
    let [min, mid, max] = scale.ticks();
    let mut root = r::col()
        .w_full()
        .gap(tok::SPACE.xs)
        .child(chart_legend(key, series, t));
    if vertical {
        let ticks = r::col()
            .key(format!("{key}-axis-values"))
            .label("Valores do eixo")
            .role("group")
            .w(72.)
            .mt(if line { 0. } else { BAR_LABEL_SPACE })
            .h(H)
            .justify_between()
            .children(
                [max, mid, min]
                    .into_iter()
                    .map(|v| axis_text(say(Some(v)), t)),
            );
        root = root.child(
            r::row().w_full().gap(tok::SPACE.xs).child(ticks).child(
                r::col()
                    .grow(1.)
                    .shrink()
                    .min_w(0.)
                    .gap(tok::SPACE.xs)
                    .child(plot)
                    .child(vertical_categories(key, categories, line, t)),
            ),
        );
    } else {
        let cats = r::col()
            .key(format!("{key}-categories"))
            .role("group")
            .label("Categorias")
            .w(72.)
            .h(H)
            .children(
                categories
                    .into_iter()
                    .map(|v| axis_text(v, t).h(H / slots as f32)),
            );
        root = root.child(
            r::row()
                .w_full()
                .gap(tok::SPACE.xs)
                .child(cats)
                .child(plot.grow(1.).shrink().min_w(0.)),
        );
        root = root.child(
            r::row()
                .key(format!("{key}-axis-values"))
                .role("group")
                .label("Valores do eixo")
                .w_full()
                .pl(76.)
                .justify_between()
                .children(
                    [min, mid, max]
                        .into_iter()
                        .map(|v| axis_text(say(Some(v)), t)),
                ),
        );
    }
    root
}
fn selected_bar(x0: f32, y0: f32, x1: f32, y1: f32, t: &Theme) -> r::Shape {
    let (x0, x1) = if (x1 - x0).abs() < 2. {
        (x0 - 1.5, x1 + 1.5)
    } else {
        (x0, x1)
    };
    let (y0, y1) = if (y1 - y0).abs() < 2. {
        (y0 - 1.5, y1 + 1.5)
    } else {
        (y0, y1)
    };
    r::Shape::new().stroke_with(
        vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]],
        true,
        2.5,
        r::LineCap::Round,
        colour(t.tone().text),
    )
}
fn line_mark(
    series: &[ChartSeries],
    scale: Scale,
    selected: Option<(usize, usize)>,
    t: &Theme,
) -> Option<r::Shape> {
    let (s, i) = selected?;
    let value = series.get(s)?.points.get(i)?.value?;
    let y = scale.position(value)?;
    let len = series.iter().map(|s| s.points.len()).max().unwrap_or(0);
    let x = line_position(i, len);
    let [x, y] = xy([x, 1. - y as f32]);
    let points = (0..24)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / 24.;
            [x + 6. * a.cos(), y + 6. * a.sin()]
        })
        .collect::<Vec<_>>();
    Some(r::Shape::new().stroke_with(points, true, 2.5, r::LineCap::Round, colour(t.tone().text)))
}
#[derive(Default)]
struct PointActions {
    selected: Option<(usize, usize)>,
    pick: Option<Pick<r::El>>,
}
impl PointActions {
    fn bind<S: 'static>(&mut self, f: impl Fn(&mut S, usize, usize, &mut Tx<'_>) + 'static) {
        let f = Rc::new(f);
        self.pick = Some(Rc::new(move |el, s, i| {
            let f = f.clone();
            act(move |state: &mut S, tx| f(state, s, i, tx)).apply(el)
        }));
    }
    fn apply(&self, el: r::El, s: usize, i: usize, t: &Theme) -> r::El {
        let selected = self.selected == Some((s, i));
        let el = if selected {
            el.description("Selecionado")
                .border(1., colour(t.tone().accent_text))
        } else {
            el
        };
        if let Some(f) = &self.pick {
            let el = el
                .role("button")
                .checked(selected)
                .focus_selected(selected)
                .min_h(28.)
                .padding(tok::SPACE.xs)
                .radius(tok::RADIUS.control);
            f(ring(el, t, 1.), s, i)
        } else {
            el
        }
    }
}
fn observation(
    key: &str,
    point: (usize, usize),
    name: String,
    value: String,
    t: &Theme,
    palette: usize,
    actions: &PointActions,
) -> r::El {
    let (s, i) = point;
    let el = r::row()
        .key(format!("{key}-point-{s}-{i}"))
        .role("listitem")
        .label(format!("{name}, {value}"))
        .a11y_value(value.clone())
        .w_full()
        .gap(tok::SPACE.s)
        .center_y()
        .child(
            r::el()
                .size(8., 8.)
                .radius(4.)
                .fill(paint(t, palette))
                .a11y_hidden(),
        )
        .child(
            r::text(name)
                .font(text_style(tok::TYPE.callout))
                .color(colour(t.tone().text))
                .grow(1.)
                .wrap_anywhere()
                .min_w(0.)
                .shrink()
                .a11y_hidden(),
        )
        .child(
            r::text(value)
                .w_frac(0.42)
                .font(text_style(tok::TYPE.callout_strong))
                .color(colour(t.tone().text))
                .wrap_anywhere()
                .min_w(0.)
                .shrink()
                .a11y_hidden(),
        );
    actions.apply(el, s, i, t)
}
fn observations(key: &str, series: &[ChartSeries], t: &Theme, actions: &PointActions) -> r::El {
    let mut list = r::col()
        .role("list")
        .label("Valores")
        .w_full()
        .gap(tok::SPACE.xs);
    if actions.pick.is_some() {
        list = list.focus_group();
    }
    for (s, series) in series.iter().enumerate() {
        for (i, p) in series.points.iter().enumerate() {
            list = list.child(observation(
                key,
                (s, i),
                format!("{}: {}", series.label, p.label),
                say(p.value),
                t,
                s,
                actions,
            ))
        }
    }
    list
}
fn scale(series: &[ChartSeries]) -> Option<Scale> {
    Scale::new(
        series.iter().flat_map(|s| s.points.iter().map(|p| p.value)),
        true,
    )
}
fn rect(shape: r::Shape, x0: f32, y0: f32, x1: f32, y1: f32, ink: r::Color) -> r::Shape {
    shape.fill([[x0, y0], [x1, y0], [x1, y1], [x0, y1]], ink)
}
fn xy(point: [f32; 2]) -> [f32; 2] {
    [
        PAD + point[0] * (W - 2. * PAD),
        PAD + point[1] * (H - 2. * PAD),
    ]
}
/// Normalized area baseline facing zero, including constant axes.
pub(crate) fn baseline(scale: Scale) -> f32 {
    let [min, _, max] = scale.ticks();
    if min == max && min != 0. {
        return if min > 0. { 1. } else { 0. };
    }
    1. - scale.position(0.).unwrap_or(0.5) as f32
}
/// Host chooses the axis direction; series are grouped in their original order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarOrientation {
    Vertical,
    Horizontal,
}
/// A signed grouped bar chart with a zero axis, no inferred data, and textual values.
/// ```
/// use sync_labs_ui_rune::{BarChart,ChartPoint,ChartSeries,Theme,Accent};
/// let s=[ChartSeries::new("a","A",vec![ChartPoint::new("One",3.)])];
/// let _=BarChart::new("bars","Sample",&s).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct BarChart<'a> {
    key: String,
    label: String,
    series: &'a [ChartSeries],
    orientation: BarOrientation,
    actions: PointActions,
}
impl<'a> BarChart<'a> {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        series: &'a [ChartSeries],
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            series,
            orientation: BarOrientation::Vertical,
            actions: PointActions::default(),
        }
    }
    pub fn orientation(mut self, o: BarOrientation) -> Self {
        self.orientation = o;
        self
    }
    /// Selected observation (series, point; heatmap row, column). Flat charts use series 0.
    pub fn selected(mut self, selected: Option<(usize, usize)>) -> Self {
        self.actions.selected = selected;
        self
    }
    /// Pointer/Return/Space requests a host selection; never changes the dataset.
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, usize, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.actions.bind(f);
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let mut frame = frame(&self.key, &self.label, t);
        let q = t.tone();
        if let Some(scale) = scale(self.series) {
            let mut mark = None;
            let slots = self
                .series
                .iter()
                .map(|s| s.points.len())
                .max()
                .unwrap_or(0)
                .max(1);
            let groups = self.series.len().max(1);
            let baseline = baseline(scale);
            let vertical = self.orientation == BarOrientation::Vertical;
            let mut shape = grid_shape(t, vertical);
            let mut labels = Vec::new();
            let zero = if vertical {
                xy([0., baseline])[1]
            } else {
                xy([1. - baseline, 0.])[0]
            };
            shape = if vertical {
                shape.stroke([[PAD, zero], [W - PAD, zero]], 1., colour(q.text2))
            } else {
                shape.stroke([[zero, PAD], [zero, H - PAD]], 1., colour(q.text2))
            };
            for (s, series) in self.series.iter().enumerate() {
                for (i, p) in series.points.iter().enumerate() {
                    let Some(value) = p.value.and_then(|v| scale.position(v)) else {
                        continue;
                    };
                    let band = (1. / slots as f32) / groups as f32;
                    let left = i as f32 / slots as f32 + (s as f32 + 0.12) * band;
                    let right = left + 0.76 * band;
                    let ink = paint(t, s);
                    if vertical {
                        let x0 = xy([left, 0.])[0];
                        let x1 = xy([right, 0.])[0];
                        let y = xy([0., 1. - value as f32])[1];
                        if self.actions.selected == Some((s, i)) {
                            mark = Some(selected_bar(x0, y.min(zero), x1, y.max(zero), t));
                        }
                        if (y - zero).abs() < 0.01 {
                            shape = shape.stroke([[x0, zero], [x1, zero]], 2., ink)
                        } else {
                            let radius =
                                tok::RADIUS.check.min((x1 - x0) / 2.).min((y - zero).abs());
                            let corners = if y < zero {
                                [radius, radius, 0., 0.]
                            } else {
                                [0., 0., radius, radius]
                            };
                            shape = shape.rounded_rect_corners(
                                [x0, y.min(zero), x1 - x0, (y - zero).abs()],
                                corners,
                                ink,
                            );
                        }
                        let center = (x0 + x1) / 2. / W;
                        let width = band * (W - 2. * PAD) / W;
                        let top = BAR_LABEL_SPACE + y + if y > zero { 2. } else { -18. };
                        labels.push(
                            r::row()
                                .pin(Some(0.), Some(top), Some(0.), None)
                                .child(r::el().w_frac(center - width / 2.).a11y_hidden())
                                .child(
                                    r::text(say(p.value))
                                        .key(format!("{}-value-{s}-{i}", self.key))
                                        .font(text_style(tok::TYPE.caption))
                                        .color(colour(q.text))
                                        .w_frac(width)
                                        .min_w(0.)
                                        .align(r::Align::Center)
                                        .truncate()
                                        .a11y_hidden(),
                                )
                                .a11y_hidden(),
                        );
                    } else {
                        let y0 = xy([0., left])[1];
                        let y1 = xy([0., right])[1];
                        let x = xy([value as f32, 0.])[0];
                        if self.actions.selected == Some((s, i)) {
                            mark = Some(selected_bar(x.min(zero), y0, x.max(zero), y1, t));
                        }
                        if (x - zero).abs() < 0.01 {
                            shape = shape.stroke([[zero, y0], [zero, y1]], 2., ink)
                        } else {
                            shape = rect(shape, x.min(zero), y0, x.max(zero), y1, ink)
                        }
                    }
                }
            }
            let plot = plot_with_mark(&self.key, shape, mark, H);
            let plot = if vertical {
                r::el()
                    .w_full()
                    .h(H + 2. * BAR_LABEL_SPACE)
                    .min_w(0.)
                    .shrink()
                    .child(plot.pin(Some(0.), Some(BAR_LABEL_SPACE), Some(0.), None))
                    .children(labels)
            } else {
                plot
            };
            frame = frame.child(chart_axes(
                &self.key,
                self.series,
                scale,
                plot,
                vertical,
                false,
                t,
            ));
        } else {
            frame = frame.child(empty(&self.key, t))
        }
        Node::from_el(frame.child(observations(&self.key, self.series, t, &self.actions)))
    }
}
fn line_shape(series: &[ChartSeries], scale: Scale, t: &Theme, area: bool) -> r::Shape {
    let base = baseline(scale);
    let zero = xy([0., base])[1];
    let mut shape =
        grid_shape(t, true).stroke([[PAD, zero], [W - PAD, zero]], 1., colour(t.tone().text2));
    let len = series.iter().map(|s| s.points.len()).max().unwrap_or(0);
    for (s, series) in series.iter().enumerate() {
        let mut values: Vec<_> = series.points.iter().map(|p| p.value).collect();
        values.resize(len, None);
        let ink = paint(t, s);
        for run in line_runs(&values, scale) {
            let points: Vec<_> = run.into_iter().map(xy).collect();
            if area {
                for seg in points.windows(2) {
                    let a = seg[0];
                    let b = seg[1];
                    if (a[1] - zero) * (b[1] - zero) < 0. {
                        let cross = a[0] + (b[0] - a[0]) * (zero - a[1]) / (b[1] - a[1]);
                        shape = shape
                            .fill([a, [cross, zero], [a[0], zero]], ink.alpha(0.20))
                            .fill([[cross, zero], b, [b[0], zero]], ink.alpha(0.20));
                    } else {
                        shape = shape.fill([a, b, [b[0], zero], [a[0], zero]], ink.alpha(0.20));
                    }
                }
            }
            if points.len() > 1 {
                shape = shape.stroke(points.clone(), 2., ink)
            }
            for p in points {
                shape = rect(shape, p[0] - 2., p[1] - 2., p[0] + 2., p[1] + 2., ink)
            }
        }
    }
    shape
}
/// Ordered line or area chart. Missing samples split the stroke and area instead of connecting them.
/// ```
/// use sync_labs_ui_rune::{LineChart,ChartSeries,ChartPoint,Theme,Accent};
/// let s=[ChartSeries::new("a","A",vec![ChartPoint::new("One",3.)])];
/// let _=LineChart::new("line","Sample",&s).area(true).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct LineChart<'a> {
    key: String,
    label: String,
    series: &'a [ChartSeries],
    area: bool,
    actions: PointActions,
}
impl<'a> LineChart<'a> {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        series: &'a [ChartSeries],
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            series,
            area: false,
            actions: PointActions::default(),
        }
    }
    pub fn area(mut self, on: bool) -> Self {
        self.area = on;
        self
    }
    /// Selected observation (series, point; heatmap row, column). Flat charts use series 0.
    pub fn selected(mut self, selected: Option<(usize, usize)>) -> Self {
        self.actions.selected = selected;
        self
    }
    /// Pointer/Return/Space requests a host selection; never changes the dataset.
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, usize, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.actions.bind(f);
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let mut frame = compact_frame(&self.key, &self.label, t);
        if let Some(scale) = scale(self.series) {
            frame = frame.child(chart_axes(
                &self.key,
                self.series,
                scale,
                plot_with_mark(
                    &self.key,
                    line_shape(self.series, scale, t, self.area),
                    line_mark(self.series, scale, self.actions.selected, t),
                    H,
                ),
                true,
                true,
                t,
            ));
        } else {
            frame = frame.child(empty(&self.key, t))
        }
        Node::from_el(frame.child(observations(&self.key, self.series, t, &self.actions)))
    }
}
/// Ordered funnel stages. The host may supply a denominator; default is the first stage only.
/// ```
/// use sync_labs_ui_rune::{FunnelChart,ChartPoint,Theme,Accent};
/// let s=[ChartPoint::new("Start",100.),ChartPoint::new("Finish",40.)];
/// let _=FunnelChart::new("funnel","Stages",&s).denominator(100.).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct FunnelChart<'a> {
    key: String,
    label: String,
    stages: &'a [ChartPoint],
    denominator: Option<f64>,
    align_start: bool,
    actions: PointActions,
}
impl<'a> FunnelChart<'a> {
    pub fn new(key: impl Into<String>, label: impl Into<String>, stages: &'a [ChartPoint]) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            stages,
            denominator: None,
            align_start: false,
            actions: PointActions::default(),
        }
    }
    /// Align stages to the content start instead of centring them.
    pub fn align_start(mut self, on: bool) -> Self {
        self.align_start = on;
        self
    }
    /// Explicit positive, finite base. An invalid value is disclosed and never replaced by a stage.
    pub fn denominator(mut self, d: f64) -> Self {
        self.denominator = Some(d);
        self
    }
    /// Selected observation (series, point; heatmap row, column). Flat charts use series 0.
    pub fn selected(mut self, selected: Option<(usize, usize)>) -> Self {
        self.actions.selected = selected;
        self
    }
    /// Pointer/Return/Space requests a host selection; never changes the dataset.
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, usize, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.actions.bind(f);
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let mut root = compact_frame(&self.key, &self.label, t);
        let q = t.tone();
        let candidate = self
            .denominator
            .or_else(|| self.stages.first().and_then(|p| p.value));
        let d = candidate.filter(|v| v.is_finite() && *v > 0.);
        let base = if candidate.is_some() && d.is_none() {
            "Inv\u{e1}lida".into()
        } else {
            say(d)
        };
        root = root.child(
            r::text(format!("Base: {base}"))
                .color(colour(q.text2))
                .wrap_anywhere()
                .min_w(0.)
                .shrink(),
        );
        if self.stages.is_empty()
            || !self
                .stages
                .iter()
                .any(|p| p.value.is_some_and(|v| v.is_finite() && v >= 0.))
        {
            root = root.child(empty(&self.key, t))
        }
        for (i, p) in self.stages.iter().enumerate() {
            let value = p.value.filter(|v| v.is_finite() && *v >= 0.);
            let share = d.and_then(|d| fraction(value, d));
            let row = r::row().w_full();
            let row = if self.align_start { row } else { row.center() };
            let bar = row
                .child(
                    r::el()
                        .key(format!("{}-stage-{i}", self.key))
                        .w_frac(share.unwrap_or(0.).clamp(0., 1.) as f32)
                        .h(18.)
                        .radius(tok::RADIUS.control)
                        .fill(paint(t, 0)),
                )
                .a11y_hidden();
            root = root
                .child(observation(
                    &self.key,
                    (0, i),
                    p.label.clone(),
                    format!("{} ({})", say(value), percent(share)),
                    t,
                    0,
                    &self.actions,
                ))
                .child(bar)
        }
        Node::from_el(root)
    }
}
/// Mini trend with explicit min, max and final observation, even if the final one is missing.
/// ```
/// use sync_labs_ui_rune::{Sparkline,ChartPoint,Theme,Accent};
/// let p=[ChartPoint::new("A",1.),ChartPoint::missing("B")];let _=Sparkline::new("spark","Trend",&p).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Sparkline<'a> {
    key: String,
    label: String,
    points: &'a [ChartPoint],
    area: bool,
    actions: PointActions,
}
impl<'a> Sparkline<'a> {
    pub fn new(key: impl Into<String>, label: impl Into<String>, points: &'a [ChartPoint]) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            points,
            area: false,
            actions: PointActions::default(),
        }
    }
    /// Draw a translucent area from the trend line to zero, or to the edge if zero is outside the values.
    pub fn area(mut self, on: bool) -> Self {
        self.area = on;
        self
    }
    /// Selected observation (series, point; heatmap row, column). Flat charts use series 0.
    pub fn selected(mut self, selected: Option<(usize, usize)>) -> Self {
        self.actions.selected = selected;
        self
    }
    /// Pointer/Return/Space requests a host selection; never changes the dataset.
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, usize, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.actions.bind(f);
        self
    }
    pub(crate) fn plot_shape(&self, t: &Theme) -> Option<r::Shape> {
        let series = [ChartSeries::new(
            "sample",
            self.label.clone(),
            self.points.to_vec(),
        )];
        let scale = Scale::new(self.points.iter().map(|p| p.value), false)?;
        Some(line_shape(&series, scale, t, self.area))
    }
    pub fn build(self, t: &Theme) -> Node {
        let series = [ChartSeries::new(
            "sample",
            self.label.clone(),
            self.points.to_vec(),
        )];
        let mut root = compact_frame(&self.key, &self.label, t);
        let values = self
            .points
            .iter()
            .filter_map(|p| p.value.filter(|v| v.is_finite()));
        let min = values.clone().reduce(f64::min);
        let max = values.reduce(f64::max);
        let final_value = self.points.last().and_then(|p| p.value);
        if let Some(s) = Scale::new(self.points.iter().map(|p| p.value), false) {
            root = root.child(plot_with_mark(
                &self.key,
                self.plot_shape(t).expect("valid sparkline scale"),
                line_mark(&series, s, self.actions.selected, t),
                64.,
            ));
        } else {
            root = root.child(empty(&self.key, t));
        }
        root = root.child(
            r::text(format!(
                "Min: {} | Max: {} | Final: {}",
                say(min),
                say(max),
                say(final_value)
            ))
            .key(format!("{}-summary", self.key))
            .color(colour(t.tone().text2))
            .wrap_anywhere()
            .min_w(0.)
            .shrink(),
        );
        Node::from_el(root.child(observations(&self.key, &series, t, &self.actions)))
    }
}
/// Nonnegative composition ring. Missing, negative or empty totals never produce a segment.
/// ```
/// use sync_labs_ui_rune::{DonutChart,ChartPoint,Theme,Accent};
/// let p=[ChartPoint::new("A",3.),ChartPoint::new("B",2.)];let _=DonutChart::new("d","Parts",&p).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct DonutChart<'a> {
    key: String,
    label: String,
    segments: &'a [ChartPoint],
    solid: bool,
    actions: PointActions,
}
impl<'a> DonutChart<'a> {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        segments: &'a [ChartPoint],
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            segments,
            solid: false,
            actions: PointActions::default(),
        }
    }
    /// Draw a solid pie instead of a ring, placing the total below the plot.
    /// Labels, values, shares and host selection keep their existing semantics.
    /// ```
    /// use sync_labs_ui_rune::{DonutChart, ChartPoint, Theme, Accent};
    /// let points = [ChartPoint::new("A", 3.), ChartPoint::new("B", 2.)];
    /// let _ = DonutChart::new("pie", "Parts", &points).solid(true)
    ///     .build(&Theme::new(false, Accent::Blue));
    /// ```
    pub fn solid(mut self, on: bool) -> Self {
        self.solid = on;
        self
    }
    /// Selected observation (series, point; heatmap row, column). Flat charts use series 0.
    pub fn selected(mut self, selected: Option<(usize, usize)>) -> Self {
        self.actions.selected = selected;
        self
    }
    /// Pointer/Return/Space requests a host selection; never changes the dataset.
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, usize, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.actions.bind(f);
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let mut root = frame(&self.key, &self.label, t);
        let q = t.tone();
        let values: Vec<_> = self
            .segments
            .iter()
            .map(|p| p.value.filter(|v| v.is_finite() && *v >= 0.))
            .collect();
        let shares = shares(&values);
        let total = nonnegative_total(values.iter().copied());
        let tau = std::f32::consts::TAU;
        let radius = if self.solid { 61. } else { 52. };
        let arc = |start: f32, sweep: f32| {
            let count = ((sweep / tau * 128.).ceil() as usize).max(1);
            (0..=count)
                .map(|n| {
                    let a = start + sweep * n as f32 / count as f32;
                    [72. + radius * a.sin(), 72. - radius * a.cos()]
                })
                .collect::<Vec<_>>()
        };
        let mut shape = if self.solid {
            r::Shape::new().fill(arc(0., tau)[..128].to_vec(), colour(q.fill2))
        } else {
            r::Shape::new().stroke_with(arc(0., tau), true, 18., r::LineCap::Butt, colour(q.fill2))
        };
        let mut triangles = Vec::new();
        let mut inks = Vec::new();
        let mut start = 0.;
        for (i, share) in shares.iter().enumerate() {
            if let Some(v) = share.filter(|v| *v > 0.) {
                let sweep = (v as f32 * tau).min(tau - start);
                if sweep > 0. {
                    if self.solid {
                        for pair in arc(start, sweep).windows(2) {
                            triangles.extend([[72., 72.], pair[0], pair[1]]);
                            inks.push(paint(t, i));
                        }
                    } else {
                        shape = shape.stroke_with(
                            arc(start, sweep),
                            false,
                            18.,
                            r::LineCap::Butt,
                            paint(t, i),
                        );
                    }
                    start += sweep;
                }
            }
        }
        if self.solid {
            shape = shape.triangles(triangles, inks);
        }
        let center = match total {
            Total::Missing => "Sem dado".to_owned(),
            Total::Finite(v) => say(Some(v)),
            Total::Overflow => "Acima do limite".into(),
        };
        let plot = r::el()
            .w_full()
            .max_w(144.)
            .h(144.)
            .shrink()
            .min_w(0.)
            .child(
                r::canvas(shape.view_box(144., 144.))
                    .key(format!("{}-plot", self.key))
                    .w_full()
                    .h(144.)
                    .a11y_hidden(),
            );
        let total_label = r::col()
            .center()
            .child(axis_text("Total", t).a11y_hidden())
            .child(
                r::text(center.clone())
                    .key(format!("{}-total", self.key))
                    .font(text_style(tok::TYPE.caption_strong))
                    .color(colour(q.text))
                    .w(92.)
                    .wrap_anywhere()
                    .min_w(0.)
                    .shrink()
                    .align(r::Align::Center),
            );
        if self.solid {
            root = root
                .child(r::row().w_full().center().child(plot))
                .child(r::row().w_full().center().child(total_label));
        } else {
            root = root.child(r::row().w_full().center().child(plot.child(total_label.pin(
                Some(0.),
                Some(0.),
                Some(0.),
                Some(0.),
            ))));
        }
        if total == Total::Missing {
            root = root.child(empty(&self.key, t));
        } else if matches!(total,Total::Finite(v) if v==0.) {
            root = root.child(
                r::text("Total zero")
                    .key(format!("{}-total-zero", self.key))
                    .role("status")
                    .color(colour(q.text2))
                    .wrap_anywhere(),
            );
        } else if total == Total::Overflow {
            root = root.child(
                r::text("Total acima do limite de representação")
                    .role("status")
                    .color(colour(q.text2))
                    .wrap_anywhere(),
            );
        }
        for (i, p) in self.segments.iter().enumerate() {
            root = root.child(observation(
                &self.key,
                (0, i),
                p.label.clone(),
                format!("{} ({})", say(values[i]), percent(shares[i])),
                t,
                i,
                &self.actions,
            ))
        }
        Node::from_el(root)
    }
}
/// Row-major heatmap. The default scale is nonnegative and zero-inclusive; negatives are missing.
/// Opt into a symmetric, signed scale with `signed(true)` for arbitrary finite observations.
/// Short and nonfinite inputs are missing in either mode.
/// ```
/// use sync_labs_ui_rune::{Heatmap,Theme,Accent};
/// let _=Heatmap::new("heat","Sensor deviations",&["R"],&["A","B"],&[Some(-2.),Some(1.)])
///     .signed(true).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Heatmap<'a> {
    key: String,
    label: String,
    rows: Vec<String>,
    columns: Vec<String>,
    cells: &'a [Option<f64>],
    signed: bool,
    actions: PointActions,
}
impl<'a> Heatmap<'a> {
    pub fn new<R: AsRef<str>, C: AsRef<str>>(
        key: impl Into<String>,
        label: impl Into<String>,
        rows: &[R],
        columns: &[C],
        cells: &'a [Option<f64>],
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            rows: rows.iter().map(|x| x.as_ref().into()).collect(),
            columns: columns.iter().map(|x| x.as_ref().into()).collect(),
            cells,
            signed: false,
            actions: PointActions::default(),
        }
    }
    /// Use a symmetric domain -max(abs(values))..+max(abs(values)), with fixed blue negative
    /// and orange positive intensity. Zero is neutral (including -0); invalid values are missing.
    /// The original finite value remains visible and accessible; the host owns all data and selection.
    pub fn signed(mut self, signed: bool) -> Self {
        self.signed = signed;
        self
    }
    /// Selected observation (series, point; heatmap row, column). Flat charts use series 0.
    pub fn selected(mut self, selected: Option<(usize, usize)>) -> Self {
        self.actions.selected = selected;
        self
    }
    /// Pointer/Return/Space requests a host selection; never changes the dataset.
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, usize, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.actions.bind(f);
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let mut root = frame(&self.key, &self.label, t);
        let q = t.tone();
        let length = self.rows.len().saturating_mul(self.columns.len());
        let magnitude = |v: f64| if self.signed { v.abs() } else { v };
        let domain = HeatDomain::new(self.cells.iter().take(length).map(|v| v.map(magnitude)));
        if let Some(domain) = domain {
            let legend = if self.signed {
                let lower = if domain.max() == 0. {
                    0.
                } else {
                    -domain.max()
                };
                format!(
                    "Escala: {} a 0 a {} | Azul (-), laranja (+) | Sem dado",
                    say(Some(lower)),
                    say(Some(domain.max()))
                )
            } else {
                format!("Escala: 0 a {} | Sem dado", say(Some(domain.max())))
            };
            root = root.child(
                r::text(legend)
                    .key(format!("{}-legend", self.key))
                    .color(colour(q.text2))
                    .wrap_anywhere()
                    .min_w(0.)
                    .shrink(),
            );
        } else {
            root = root.child(empty(&self.key, t));
        }
        for (r, row) in self.rows.into_iter().enumerate() {
            let mut line = r::row().w_full().flex_wrap().gap(tok::SPACE.xs);
            for (c, col) in self.columns.iter().enumerate() {
                let v = cell(self.cells, self.columns.len(), r, c)
                    .filter(|v| self.signed || *v >= 0.)
                    .map(|v| if self.signed && v == 0. { 0. } else { v });
                let name = format!("{row} / {col}");
                let value = say(v);
                let fraction = domain
                    .and_then(|d| d.position(v.map(magnitude)))
                    .unwrap_or(0.);
                let swatch = r::el()
                    .key(format!("{}-swatch-{r}-{c}", self.key))
                    .w_full()
                    .h(tok::SPACE.l)
                    .radius(tok::RADIUS.check)
                    .fill(match v {
                        Some(v) if self.signed => {
                            let color = if v < 0. {
                                t.with_accent(Accent::Blue).tone().accent
                            } else {
                                q.orange
                            };
                            colour(color).alpha(fraction as f32)
                        }
                        // The voted heatmap keeps a pale band for a known zero.
                        Some(_) => colour(q.accent_text).alpha(0.12 + 0.75 * fraction as f32),
                        None => colour(q.card),
                    })
                    .a11y_hidden();
                let mut cell = r::col()
                    .key(format!("{}-cell-{r}-{c}", self.key))
                    .role("group")
                    .label(format!("{name}, {value}"))
                    .a11y_value(value.clone())
                    .w(96.)
                    .min_w(0.)
                    .shrink()
                    .grow(1.)
                    .padding(tok::SPACE.xs)
                    .gap(tok::SPACE.xs)
                    .radius(tok::RADIUS.control)
                    .border(1., colour(q.text2))
                    .fill(colour(q.card))
                    .child(swatch)
                    .child(
                        r::text(name)
                            .key(format!("{}-label-{r}-{c}", self.key))
                            .align(r::Align::Center)
                            .w_full()
                            .font(text_style(tok::TYPE.caption))
                            .color(colour(q.text2))
                            .wrap_anywhere()
                            .min_w(0.)
                            .shrink()
                            .a11y_hidden(),
                    )
                    .child(
                        r::text(if v.is_some() { value } else { "—".into() })
                            .key(format!("{}-value-{r}-{c}", self.key))
                            .align(r::Align::Center)
                            .font(text_style(tok::TYPE.callout_strong))
                            .color(colour(q.text))
                            .w_full()
                            .wrap_anywhere()
                            .min_w(0.)
                            .shrink()
                            .a11y_hidden(),
                    );
                if v.is_none() {
                    cell = cell.border_dash(3., 3.);
                }
                line = line.child(self.actions.apply(cell, r, c, t))
            }
            root = root.child(line)
        }
        Node::from_el(root)
    }
}

/// Scatter chart of host-provided paired X/Y observations. Only finite pairs set the axes and
/// appear in the plot; every observation retains its original index and textual coordinate values.
/// No line, trend or correlation is inferred. Selection stays with the host.
/// ```
/// use sync_labs_ui_rune::{ScatterChart, ScatterPoint, Theme, Accent};
/// let points = [ScatterPoint::new("A", 2., 4.), ScatterPoint::new("B", 5., 3.)];
/// let _ = ScatterChart::new("scatter", "Observations", "X", "Y", &points)
///     .build(&Theme::new(false, Accent::Blue));
/// ```
pub struct ScatterChart<'a> {
    key: String,
    label: String,
    x_label: String,
    y_label: String,
    points: &'a [ScatterPoint],
    actions: PointActions,
}

/// The grid's view box scales horizontally, but dots stay circular in screen pixels.
fn scatter_marker(point: [f32; 2], size: f32, dot: r::El) -> r::El {
    r::row()
        .pin(Some(0.), Some(point[1] - size / 2.), Some(0.), None)
        .h(size)
        .a11y_hidden()
        .child(
            r::el()
                .w_frac(point[0] / W)
                .h(size)
                .child(
                    dot.size(size, size)
                        .pin(None, Some(0.), Some(-size / 2.), None),
                ),
        )
}
fn scatter_ticks(scale: Scale) -> [String; 3] {
    let [min, mid, max] = scale.ticks();
    if min == max {
        [String::new(), say(Some(mid)), String::new()]
    } else {
        [say(Some(min)), say(Some(mid)), say(Some(max))]
    }
}

impl<'a> ScatterChart<'a> {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        x_label: impl Into<String>,
        y_label: impl Into<String>,
        points: &'a [ScatterPoint],
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            x_label: x_label.into(),
            y_label: y_label.into(),
            points,
            actions: PointActions::default(),
        }
    }
    /// Selected observation; the flat series index is always zero.
    pub fn selected(mut self, selected: Option<(usize, usize)>) -> Self {
        self.actions.selected = selected;
        self
    }
    /// Pointer/Return/Space requests a host selection using the original point index.
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, usize, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.actions.bind(f);
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let key = self.key;
        let pairs: Vec<_> = self
            .points
            .iter()
            .map(|p| {
                p.x.filter(|v| v.is_finite())
                    .zip(p.y.filter(|v| v.is_finite()))
            })
            .collect();
        let count = pairs.iter().flatten().count();
        let summary = format!("{count} de {} pontos válidos", self.points.len());
        let mut root = frame(&key, &self.label, t)
            .description(format!(
                "Eixo X: {}; Eixo Y: {}",
                self.x_label, self.y_label
            ))
            .a11y_value(summary.clone())
            .child(
                axis_text(summary, t)
                    .key(format!("{key}-summary"))
                    .a11y_hidden(),
            )
            .child(axis_text(self.y_label.clone(), t).key(format!("{key}-y-label")));
        let x_scale = Scale::new(pairs.iter().map(|p| p.map(|(x, _)| x)), false);
        let y_scale = Scale::new(pairs.iter().map(|p| p.map(|(_, y)| y)), false);
        if let (Some(xs), Some(ys)) = (x_scale, y_scale) {
            let mut shape = grid_shape(t, true);
            for fraction in [0., 0.5, 1.] {
                let x = xy([fraction, 0.])[0];
                shape = shape.stroke([[x, PAD], [x, H - PAD]], 1., colour(t.tone().sep));
            }
            let mut markers = Vec::new();
            let mut selected_mark = None;
            for (i, pair) in pairs.iter().enumerate() {
                if let Some((x, y)) = pair
                    && let (Some(px), Some(py)) = (xs.position(*x), ys.position(*y))
                {
                    let point = xy([px as f32, 1. - py as f32]);
                    markers.push(scatter_marker(
                        point,
                        9.,
                        r::el()
                            .key(format!("{key}-dot-{i}"))
                            .radius(4.5)
                            .fill(paint(t, i)),
                    ));
                    if self.actions.selected == Some((0, i)) {
                        selected_mark = Some(scatter_marker(
                            point,
                            13.,
                            r::el()
                                .key(format!("{key}-selected-mark"))
                                .radius(6.5)
                                .border(2., colour(t.tone().text)),
                        ));
                    }
                }
            }
            let mut plot_frame = r::el()
                .key(format!("{key}-plot-frame"))
                .w_full()
                .h(H)
                .min_w(0.)
                .shrink()
                .child(plot(&key, shape, H))
                .children(markers);
            if let Some(mark) = selected_mark {
                plot_frame = plot_frame.child(mark);
            }
            let [x_min, x_mid, x_max] = scatter_ticks(xs);
            let [y_min, y_mid, y_max] = scatter_ticks(ys);
            let y_ticks = r::col()
                .key(format!("{key}-y-axis"))
                .role("group")
                .label(self.y_label.clone())
                .w(72.)
                .h(H)
                .justify_between()
                .children(
                    [y_max, y_mid, y_min]
                        .into_iter()
                        .enumerate()
                        .map(|(i, label)| axis_text(label, t).key(format!("{key}-y-tick-{i}"))),
                );
            let x_ticks = r::row()
                .key(format!("{key}-x-axis"))
                .role("group")
                .label(self.x_label.clone())
                .w_full()
                .child(r::el().w_frac(PAD / W).a11y_hidden())
                .children(
                    [x_min, x_mid, x_max]
                        .into_iter()
                        .enumerate()
                        .map(|(i, label)| {
                            axis_text(label, t)
                                .key(format!("{key}-x-tick-{i}"))
                                .grow(1.)
                                .min_w(0.)
                                .shrink()
                                .align([r::Align::Start, r::Align::Center, r::Align::End][i])
                        }),
                )
                .child(r::el().w_frac(PAD / W).a11y_hidden());
            root = root.child(
                r::row().w_full().gap(tok::SPACE.xs).child(y_ticks).child(
                    r::col()
                        .grow(1.)
                        .min_w(0.)
                        .shrink()
                        .gap(tok::SPACE.xs)
                        .child(plot_frame)
                        .child(x_ticks),
                ),
            );
        } else {
            root = root.child(empty(&key, t));
        }
        root = root.child(
            axis_text(self.x_label.clone(), t)
                .key(format!("{key}-x-label"))
                .align(r::Align::Center),
        );
        for (i, point) in self.points.iter().enumerate() {
            root = root.child(observation(
                &key,
                (0, i),
                point.label.clone(),
                format!(
                    "{}: {}; {}: {}",
                    self.x_label,
                    say(point.x),
                    self.y_label,
                    say(point.y)
                ),
                t,
                i,
                &self.actions,
            ));
        }
        Node::from_el(root)
    }
}

/// Radar chart on an explicit common range. Axes and series are in host order; the first
/// axis points up and the following axes proceed clockwise. Series points map by index.
/// Values outside the range or missing coordinates never draw a mark or close a polygon.
/// For invalid bounds or fewer than three axes, the textual observations remain available.
/// The host owns the selection; unmapped extra points and missing axis entries without a corresponding host point are passive.
///
/// ```
/// use sync_labs_ui_rune::{RadarChart, ChartSeries, ChartPoint, Theme, Accent};
/// let series = [ChartSeries::new("a", "A", vec![
///     ChartPoint::new("Speed", 4.), ChartPoint::new("Quality", 8.), ChartPoint::new("Cost", 6.)
/// ])];
/// let _ = RadarChart::new("radar", "Comparison", &["Speed", "Quality", "Cost"], [0., 10.], &series)
///     .build(&Theme::new(false, Accent::Blue));
/// ```
pub struct RadarChart<'a> {
    key: String,
    label: String,
    axes: Vec<String>,
    range: [f64; 2],
    series: &'a [ChartSeries],
    actions: PointActions,
}

const RADAR_SIDE: f32 = 240.;
const RADAR_RADIUS: f32 = 100.;

fn radar_xy(index: usize, count: usize, fraction: f32) -> [f32; 2] {
    let a = std::f32::consts::TAU * index as f32 / count as f32;
    [
        RADAR_SIDE / 2. + RADAR_RADIUS * fraction * a.sin(),
        RADAR_SIDE / 2. - RADAR_RADIUS * fraction * a.cos(),
    ]
}

fn radar_edges(points: &[Option<[f32; 2]>]) -> Vec<[[f32; 2]; 2]> {
    let mut edges: Vec<_> = points
        .windows(2)
        .filter_map(|pair| Some([pair[0]?, pair[1]?]))
        .collect();
    if points.len() >= 3 && points.iter().all(Option::is_some) {
        edges.push([points[points.len() - 1].unwrap(), points[0].unwrap()]);
    }
    edges
}

impl<'a> RadarChart<'a> {
    /// Supply clockwise axis labels, a finite increasing common range, and host series.
    pub fn new<A: AsRef<str>>(
        key: impl Into<String>,
        label: impl Into<String>,
        axes: &[A],
        range: [f64; 2],
        series: &'a [ChartSeries],
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            axes: axes.iter().map(|axis| axis.as_ref().into()).collect(),
            range,
            series,
            actions: PointActions::default(),
        }
    }
    /// Selected (series index, original point index), controlled by the host.
    pub fn selected(mut self, selected: Option<(usize, usize)>) -> Self {
        self.actions.selected = selected;
        self
    }
    /// Request selection of an existing host point by pointer or keyboard.
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, usize, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.actions.bind(f);
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let key = self.key;
        let [min, max] = self.range;
        let range_valid = crate::gauge::valid_range(min, max);
        let count = self.axes.len();
        let positions: Vec<Vec<_>> = self
            .series
            .iter()
            .map(|series| {
                (0..count)
                    .map(|i| {
                        let value = series.points.get(i)?.value?;
                        let fraction = crate::gauge::bounded_position(min, max, value)?;
                        Some(radar_xy(i, count, fraction as f32))
                    })
                    .collect()
            })
            .collect();
        let valid = positions.iter().flatten().filter(|p| p.is_some()).count();
        let expected = count.saturating_mul(self.series.len());
        let summary = format!("{valid} de {expected} valores v\u{e1}lidos");
        let domain = if range_valid {
            format!("Faixa: {} a {}", say(Some(min)), say(Some(max)))
        } else {
            "Intervalo inv\u{e1}lido".into()
        };
        let mut root = frame(&key, &self.label, t)
            .description(domain.clone())
            .a11y_value(summary.clone())
            .child(axis_text(domain, t).key(format!("{key}-range")))
            .child(
                axis_text(summary, t)
                    .key(format!("{key}-summary"))
                    .a11y_hidden(),
            );
        let mut axes = r::row()
            .key(format!("{key}-axes"))
            .role("group")
            .label("Eixos")
            .w_full()
            .flex_wrap()
            .gap(tok::SPACE.s);
        for (i, axis) in self.axes.iter().enumerate() {
            axes = axes.child(
                r::row()
                    .gap(tok::SPACE.xs)
                    .min_w(0.)
                    .shrink()
                    .child(axis_text(format!("{}.", i + 1), t))
                    .child(axis_text(axis.clone(), t).key(format!("{key}-axis-{i}"))),
            );
        }
        root = root
            .child(axis_text(
                "Eixos em sentido hor\u{e1}rio, a partir de cima",
                t,
            ))
            .child(axes)
            .child(chart_legend(&key, self.series, t));
        let status = if !range_valid {
            Some("Intervalo inv\u{e1}lido")
        } else if count < 3 {
            Some("S\u{e3}o necess\u{e1}rios pelo menos tr\u{ea}s eixos")
        } else if valid == 0 {
            Some("Sem dados v\u{e1}lidos")
        } else {
            None
        };
        if let Some(status) = status {
            root = root.child(
                axis_text(status, t)
                    .key(format!("{key}-status"))
                    .role("status"),
            );
        } else {
            let mut shape = r::Shape::new();
            for fraction in [0.25, 0.5, 0.75, 1.] {
                shape = shape.stroke_with(
                    (0..count)
                        .map(|i| radar_xy(i, count, fraction))
                        .collect::<Vec<_>>(),
                    true,
                    1.,
                    r::LineCap::Round,
                    colour(t.tone().sep),
                );
            }
            for i in 0..count {
                shape = shape.stroke(
                    [radar_xy(i, count, 0.), radar_xy(i, count, 1.)],
                    1.,
                    colour(t.tone().sep),
                );
            }
            let mut selected_mark = None;
            for (s, points) in positions.iter().enumerate() {
                for edge in radar_edges(points) {
                    shape = shape.stroke(edge, 2., paint(t, s));
                }
                for (i, point) in points.iter().enumerate() {
                    if let Some([x, y]) = point {
                        let dot = |radius: f32| {
                            (0..24)
                                .map(|n| {
                                    let angle = std::f32::consts::TAU * n as f32 / 24.;
                                    [x + radius * angle.cos(), y + radius * angle.sin()]
                                })
                                .collect::<Vec<_>>()
                        };
                        shape = shape.fill(dot(3.), paint(t, s));
                        if self.actions.selected == Some((s, i)) {
                            selected_mark = Some(r::Shape::new().stroke_with(
                                dot(6.),
                                true,
                                2.,
                                r::LineCap::Round,
                                colour(t.tone().text),
                            ));
                        }
                    }
                }
            }
            let mut plot = r::el().w_full().max_w(RADAR_SIDE).aspect_ratio(1.).child(
                r::canvas(shape.view_box(RADAR_SIDE, RADAR_SIDE))
                    .key(format!("{key}-plot"))
                    .pin(Some(0.), Some(0.), Some(0.), Some(0.))
                    .a11y_hidden(),
            );
            if let Some(mark) = selected_mark {
                plot = plot.child(
                    r::canvas(mark.view_box(RADAR_SIDE, RADAR_SIDE))
                        .key(format!("{key}-selected-mark"))
                        .pin(Some(0.), Some(0.), Some(0.), Some(0.))
                        .a11y_hidden(),
                );
            }
            root = root.child(
                r::row()
                    .key(format!("{key}-plot-holder"))
                    .w_full()
                    .justify_center()
                    .child(plot),
            );
        }
        let mut list = r::col()
            .key(format!("{key}-observations"))
            .role("list")
            .label("Valores")
            .w_full()
            .gap(tok::SPACE.xs);
        if self.actions.pick.is_some() {
            list = list.focus_group();
        }
        let passive = PointActions::default();
        for (s, series) in self.series.iter().enumerate() {
            for i in 0..count.max(series.points.len()) {
                let point = series.points.get(i);
                let axis = self
                    .axes
                    .get(i)
                    .map(|name| format!("{}: {}", i + 1, name))
                    .unwrap_or_else(|| {
                        point
                            .map(|p| format!("Sem eixo: {}", p.label))
                            .unwrap_or_else(|| "Sem eixo".into())
                    });
                let value = point.and_then(|p| p.value);
                let mut display = say(value);
                if count <= i {
                    display = format!("{display} (Sem eixo)");
                } else if range_valid
                    && value.is_some_and(|v| v.is_finite() && (v < min || v > max))
                {
                    display = format!("{display} (Fora da faixa)");
                }
                list = list.child(observation(
                    &key,
                    (s, i),
                    format!("{}: {}", series.label, axis),
                    display,
                    t,
                    s,
                    if i < count && point.is_some() {
                        &self.actions
                    } else {
                        &passive
                    },
                ));
            }
        }
        Node::from_el(root.child(list))
    }
}

#[cfg(test)]
mod baseline_tests {
    use super::*;

    #[test]
    fn radar_geometry_preserves_extreme_endpoints_and_leaves_missing_edges_open() {
        let position =
            |value| crate::gauge::bounded_position(-f64::MAX, f64::MAX, value).unwrap() as f32;
        assert_eq!(radar_xy(0, 4, position(-f64::MAX)), [120., 120.]);
        assert_eq!(radar_xy(0, 4, position(f64::MAX)), [120., 20.]);
        assert_eq!(radar_xy(0, 4, position(0.)), [120., 70.]);
        let a = radar_xy(0, 4, 0.5);
        let b = radar_xy(1, 4, 0.5);
        let c = radar_xy(2, 4, 0.5);
        let d = radar_xy(3, 4, 0.5);
        assert_eq!(
            radar_edges(&[Some(a), Some(b), Some(c), Some(d)]),
            vec![[a, b], [b, c], [c, d], [d, a]]
        );
        assert_eq!(
            radar_edges(&[Some(a), None, Some(c), Some(d)]),
            vec![[c, d]]
        );
        assert!(radar_edges(&[Some(a), None, Some(c), None]).is_empty());
    }

    #[test]
    fn constant_axis_area_baseline_faces_zero() {
        let s = |v: f64| Scale::new([Some(v), Some(v)], false).unwrap();
        assert_eq!(baseline(s(5.)), 1., "zero below the values: bottom edge");
        assert_eq!(baseline(s(-5.)), 0., "zero above the values: top edge");
        assert_eq!(baseline(s(0.)), 0.5, "the line lies on zero");
    }
}

pub use sync_labs_ui_core::sankey::{SankeyEdge, SankeyNode};

/// A weighted flow diagram using explicit host columns and input order.
/// Positive forward edges draw a shared-thickness ribbon; every original
/// edge has a passive textual row. No callbacks or internal application state.
/// ```
/// use sync_labs_ui_rune::{SankeyChart, SankeyNode, SankeyEdge, Theme, Accent};
/// let nodes = [SankeyNode::new("a", "Input", 0), SankeyNode::new("b", "Output", 1)];
/// let edges = [SankeyEdge::new("flow", "a", "b", Some(10.))];
/// let _ = SankeyChart::new("flow", "Transfers", &nodes, &edges).build(&Theme::new(false, Accent::Blue));
/// ```
pub struct SankeyChart<'a> {
    key: &'a str,
    label: &'a str,
    nodes: &'a [SankeyNode],
    edges: &'a [SankeyEdge],
}
impl<'a> SankeyChart<'a> {
    pub fn new(
        key: &'a str,
        label: &'a str,
        nodes: &'a [SankeyNode],
        edges: &'a [SankeyEdge],
    ) -> Self {
        Self {
            key,
            label,
            nodes,
            edges,
        }
    }
    pub fn build(self, t: &Theme) -> Node {
        use sync_labs_ui_core::sankey::{EdgeStatus, layout};
        let g = layout(self.nodes, self.edges);
        let labels: std::collections::HashMap<_, _> = g
            .nodes
            .iter()
            .map(|n| {
                let item = &self.nodes[n.index];
                (
                    item.id.as_str(),
                    if item.label.trim().is_empty() {
                        item.id.as_str()
                    } else {
                        item.label.as_str()
                    },
                )
            })
            .collect();
        let key = self.key;
        let mut root = frame(key, self.label, t);
        if !g.nodes.is_empty() {
            let step = 168.;
            let width = step * g.columns as f32;
            let x = |column: usize| step * column as f32 + step / 2.;
            let mut shape = r::Shape::new();
            for ribbon in &g.ribbons {
                let a = x(g.nodes[ribbon.from].column) + 6.;
                let b = x(g.nodes[ribbon.to].column) - 6.;
                let point = |i: usize, offset: f32| {
                    let f = i as f32 / 20.;
                    let smooth = f * f * (3. - 2. * f);
                    [
                        a + (b - a) * f,
                        ribbon.from_y + (ribbon.to_y - ribbon.from_y) * smooth + offset,
                    ]
                };
                let points = (0..=20)
                    .map(|i| point(i, 0.))
                    .chain((0..=20).rev().map(|i| point(i, ribbon.thickness)))
                    .collect::<Vec<_>>();
                if ribbon.from_y + ribbon.thickness > ribbon.from_y
                    && ribbon.to_y + ribbon.thickness > ribbon.to_y
                {
                    shape = shape.fill(points, paint(t, ribbon.from).alpha(0.45));
                }
            }
            for (i, n) in g.nodes.iter().enumerate() {
                shape = rect(
                    shape,
                    x(n.column) - 6.,
                    n.y,
                    x(n.column) + 6.,
                    n.y + n.height,
                    paint(t, i),
                );
            }
            let mut diagram = r::el()
                .key(format!("{key}-diagram"))
                .size(width, g.height)
                .min_w(width)
                .child(
                    r::canvas(shape.view_box(width, g.height))
                        .key(format!("{key}-plot"))
                        .pin(Some(0.), Some(0.), Some(0.), Some(0.))
                        .a11y_hidden(),
                );
            for n in &g.nodes {
                diagram = diagram.child(
                    r::row()
                        .key(format!("{key}-diagram-label-{}", n.index))
                        .absolute(x(n.column) - 75., n.y - 24.)
                        .size(150., 22.)
                        .center()
                        .child(
                            r::text(labels[self.nodes[n.index].id.as_str()])
                                .font(text_style(tok::TYPE.caption))
                                .color(colour(t.tone().text))
                                .truncate()
                                .a11y_hidden(),
                        )
                        .a11y_hidden(),
                );
            }
            root = root.child(
                r::row()
                    .key(format!("{key}-scroll"))
                    .w_full()
                    .min_w(0.)
                    .scroll_x()
                    .child(diagram),
            );
        }
        if g.ribbons.is_empty() {
            root = root.child(
                r::text("Sem fluxos positivos válidos")
                    .key(format!("{key}-status"))
                    .role("status")
                    .color(colour(t.tone().text2))
                    .wrap_anywhere()
                    .min_w(0.),
            );
        }
        let mut node_list = r::col()
            .key(format!("{key}-nodes"))
            .role("list")
            .label("Nós")
            .w_full()
            .gap(tok::SPACE.xs);
        for (slot, n) in g.nodes.iter().enumerate() {
            let item = &self.nodes[n.index];
            let value = format!("{} · Coluna {}", item.id, item.column);
            node_list = node_list.child(
                r::row()
                    .key(format!("{key}-node-{}", n.index))
                    .role("listitem")
                    .label(labels[item.id.as_str()])
                    .a11y_value(value.clone())
                    .w_full()
                    .gap(tok::SPACE.s)
                    .child(
                        r::el()
                            .size(8., 8.)
                            .fill(paint(t, slot))
                            .radius(4.)
                            .a11y_hidden(),
                    )
                    .child(
                        r::text(labels[item.id.as_str()])
                            .color(colour(t.tone().text))
                            .grow(1.)
                            .wrap_anywhere()
                            .min_w(0.)
                            .a11y_hidden(),
                    )
                    .child(axis_text(value, t).w_frac(0.42).a11y_hidden()),
            );
        }
        let endpoint = |id: &str| {
            labels
                .get(id)
                .map_or_else(|| id.to_owned(), |label| format!("{label} ({id})"))
        };
        let unrenderable: std::collections::HashSet<_> = g
            .ribbons
            .iter()
            .filter(|r| r.from_y + r.thickness == r.from_y || r.to_y + r.thickness == r.to_y)
            .map(|r| r.index)
            .collect();
        let mut edge_list = r::col()
            .key(format!("{key}-edges"))
            .role("list")
            .label("Fluxos")
            .w_full()
            .gap(tok::SPACE.xs);
        for (i, e) in self.edges.iter().enumerate() {
            let name = format!("{} → {} ({})", endpoint(&e.from), endpoint(&e.to), e.id);
            let raw = say(e.weight);
            let value = if g.status[i] == EdgeStatus::Invalid {
                format!("{raw} (inválido)")
            } else if unrenderable.contains(&i) {
                format!("{raw} (abaixo da precisão gráfica)")
            } else {
                raw
            };
            edge_list = edge_list.child(
                r::row()
                    .key(format!("{key}-edge-{i}"))
                    .role("listitem")
                    .label(name.clone())
                    .a11y_value(value.clone())
                    .w_full()
                    .gap(tok::SPACE.s)
                    .child(
                        r::text(name)
                            .color(colour(t.tone().text))
                            .grow(1.)
                            .wrap_anywhere()
                            .min_w(0.)
                            .a11y_hidden(),
                    )
                    .child(
                        r::text(value)
                            .w_frac(0.42)
                            .font(text_style(tok::TYPE.callout_strong))
                            .color(colour(t.tone().text))
                            .wrap_anywhere()
                            .min_w(0.)
                            .a11y_hidden(),
                    ),
            );
        }
        Node::from_el(root.child(node_list).child(edge_list))
    }
}

#[cfg(test)]
mod radial_geometry_tests {
    use super::*;
    #[test]
    fn radial_lines_leave_gaps_and_never_implicitly_close() {
        let a = Some([1., 2.]);
        let b = Some([2., 3.]);
        let c = Some([3., 4.]);
        assert_eq!(
            radial_line_segments(&[a, b, c]),
            vec![[a.unwrap(), b.unwrap()], [b.unwrap(), c.unwrap()]]
        );
        assert!(radial_line_segments(&[a, None, c]).is_empty());
    }
    #[test]
    fn radial_bars_group_series_without_overlap_and_preserve_signed_baseline() {
        let (a0, a1) = radial_bar_angles(0, 4, 0, 2);
        let (b0, b1) = radial_bar_angles(0, 4, 1, 2);
        let (c0, _) = radial_bar_angles(1, 4, 0, 2);
        assert!(a0 < a1 && a1 <= b0 && b0 < b1 && b1 < c0);
        assert_eq!(radial_baseline([-f64::MAX, f64::MAX]), Some(0.5));
        assert_eq!(radial_baseline([2., 10.]), Some(0.));
        assert_eq!(radial_baseline([-10., -2.]), Some(0.));
        assert_eq!(radial_baseline([1., 1.]), None);
    }
}

/// Polar chart encoding for host observations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RadialMode {
    /// Open line sequence, with missing observations interrupting it.
    #[default]
    Line,
    /// Grouped angular bars extending from the radial baseline.
    Bar,
}

/// Ordered polar observations with a shared finite radial domain.
/// Missing and out-of-range observations remain in the passive text list.
/// Bars extend from zero when the domain contains zero, otherwise from its
/// explicit minimum. No hidden application state, inferred categories or topology.
/// ```
/// use sync_labs_ui_rune::{RadialChart, RadialMode, ChartSeries, ChartPoint, Theme, Accent};
/// let series = [ChartSeries::new("a", "A", vec![ChartPoint::new("first", 3.)])];
/// let _ = RadialChart::new("radial", "Readings", &["First"], [0., 10.], &series)
///     .mode(RadialMode::Bar).build(&Theme::new(false, Accent::Blue));
/// ```
pub struct RadialChart<'a> {
    key: String,
    label: String,
    axes: Vec<String>,
    range: [f64; 2],
    series: &'a [ChartSeries],
    mode: RadialMode,
}

fn radial_line_segments(points: &[Option<[f32; 2]>]) -> Vec<[[f32; 2]; 2]> {
    points
        .windows(2)
        .filter_map(|pair| Some([pair[0]?, pair[1]?]))
        .collect()
}

fn radial_bar_angles(axis: usize, axes: usize, series: usize, count: usize) -> (f32, f32) {
    let step = std::f32::consts::TAU / axes as f32;
    let group = step * 0.8 / count as f32;
    let start = axis as f32 * step - step * 0.4 + series as f32 * group;
    (start + group * 0.05, start + group * 0.95)
}

fn radial_baseline([min, max]: [f64; 2]) -> Option<f64> {
    let raw = if min <= 0. && max >= 0. { 0. } else { min };
    crate::gauge::bounded_position(min, max, raw)
}

fn polar_xy(angle: f32, fraction: f32) -> [f32; 2] {
    [
        RADAR_SIDE / 2. + RADAR_RADIUS * fraction * angle.sin(),
        RADAR_SIDE / 2. - RADAR_RADIUS * fraction * angle.cos(),
    ]
}

fn radial_arc(start: f32, end: f32, radius: f32) -> Vec<[f32; 2]> {
    (0..=24)
        .map(|i| polar_xy(start + (end - start) * i as f32 / 24., radius))
        .collect()
}

impl<'a> RadialChart<'a> {
    /// Provide clockwise axis labels, an explicit increasing domain and host observations.
    pub fn new<A: AsRef<str>>(
        key: impl Into<String>,
        label: impl Into<String>,
        axes: &[A],
        range: [f64; 2],
        series: &'a [ChartSeries],
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            axes: axes
                .iter()
                .enumerate()
                .map(|(i, a)| {
                    if a.as_ref().trim().is_empty() {
                        format!("Eixo {}", i + 1)
                    } else {
                        a.as_ref().into()
                    }
                })
                .collect(),
            range,
            series,
            mode: RadialMode::Line,
        }
    }
    /// Choose the geometry while keeping the same host values and order.
    pub fn mode(mut self, mode: RadialMode) -> Self {
        self.mode = mode;
        self
    }
    /// Build the passive accessible chart.
    pub fn build(self, t: &Theme) -> Node {
        let key = self.key;
        let [min, max] = self.range;
        let range_valid = crate::gauge::valid_range(min, max);
        let count = self.axes.len();
        let positions: Vec<Vec<_>> = self
            .series
            .iter()
            .map(|series| {
                (0..count)
                    .map(|i| {
                        let value = series.points.get(i)?.value?;
                        crate::gauge::bounded_position(min, max, value).map(|p| p as f32)
                    })
                    .collect()
            })
            .collect();
        let valid = positions.iter().flatten().filter(|p| p.is_some()).count();
        let expected = count.saturating_mul(self.series.len());
        let summary = format!("{valid} de {expected} valores válidos");
        let domain = if range_valid {
            format!("Faixa radial: {} a {}", say(Some(min)), say(Some(max)))
        } else {
            "Intervalo inválido".into()
        };
        let mode_label = match self.mode {
            RadialMode::Line => "Linha radial",
            RadialMode::Bar => "Barras radiais",
        };
        let mut root = frame(&key, &self.label, t)
            .description(format!("{mode_label}. {domain}"))
            .a11y_value(summary.clone())
            .child(axis_text(mode_label, t).key(format!("{key}-mode-label")))
            .child(axis_text(domain, t).key(format!("{key}-range")))
            .child(
                axis_text(summary, t)
                    .key(format!("{key}-summary"))
                    .a11y_hidden(),
            );
        if self.mode == RadialMode::Bar && range_valid {
            let raw = if min <= 0. && max >= 0. { 0. } else { min };
            root = root.child(
                axis_text(format!("Base das barras: {}", say(Some(raw))), t)
                    .key(format!("{key}-baseline")),
            );
        }
        let mut axes = r::row()
            .key(format!("{key}-axes"))
            .role("group")
            .label("Eixos")
            .w_full()
            .flex_wrap()
            .gap(tok::SPACE.s);
        for (i, axis) in self.axes.iter().enumerate() {
            axes = axes.child(
                r::row()
                    .gap(tok::SPACE.xs)
                    .min_w(0.)
                    .shrink()
                    .child(axis_text(format!("{}.", i + 1), t))
                    .child(axis_text(axis.clone(), t).key(format!("{key}-axis-{i}"))),
            );
        }
        root = root
            .child(axis_text("Eixos em sentido horário, a partir de cima", t))
            .child(axes)
            .child(chart_legend(&key, self.series, t));
        if !range_valid || valid == 0 {
            root = root.child(
                axis_text(
                    if range_valid {
                        "Sem dados válidos"
                    } else {
                        "Intervalo inválido"
                    },
                    t,
                )
                .key(format!("{key}-status"))
                .role("status"),
            );
        } else {
            let mut shape = r::Shape::new();
            for fraction in [0.25, 0.5, 0.75, 1.] {
                shape = shape.stroke(
                    radial_arc(0., std::f32::consts::TAU, fraction),
                    1.,
                    colour(t.tone().sep),
                );
            }
            for i in 0..count {
                shape = shape.stroke(
                    [radar_xy(i, count, 0.), radar_xy(i, count, 1.)],
                    1.,
                    colour(t.tone().sep),
                );
            }
            match self.mode {
                RadialMode::Line => {
                    for (s, values) in positions.iter().enumerate() {
                        let points: Vec<_> = values
                            .iter()
                            .enumerate()
                            .map(|(i, v)| v.map(|r| radar_xy(i, count, r)))
                            .collect();
                        for line in radial_line_segments(&points) {
                            shape = shape.stroke(line, 2., paint(t, s));
                        }
                        for [x, y] in points.into_iter().flatten() {
                            shape = shape.fill(
                                (0..24)
                                    .map(|i| {
                                        let a = std::f32::consts::TAU * i as f32 / 24.;
                                        [x + 3. * a.cos(), y + 3. * a.sin()]
                                    })
                                    .collect::<Vec<_>>(),
                                paint(t, s),
                            );
                        }
                    }
                }
                RadialMode::Bar => {
                    let baseline = radial_baseline(self.range).unwrap_or(0.) as f32;
                    if baseline > 0. {
                        shape = shape.stroke(
                            radial_arc(0., std::f32::consts::TAU, baseline),
                            1.,
                            colour(t.tone().text2),
                        );
                    }
                    for (s, values) in positions.iter().enumerate() {
                        for (i, value) in values.iter().enumerate() {
                            let Some(radius) = value else { continue };
                            let (start, end) = radial_bar_angles(i, count, s, self.series.len());
                            if *radius == baseline {
                                continue;
                            }
                            let mut sector = radial_arc(start, end, baseline.max(*radius));
                            sector.extend(
                                radial_arc(start, end, baseline.min(*radius))
                                    .into_iter()
                                    .rev(),
                            );
                            shape = shape.fill(sector, paint(t, s));
                        }
                    }
                }
            }
            root = root.child(
                r::row()
                    .key(format!("{key}-plot-holder"))
                    .w_full()
                    .justify_center()
                    .child(
                        r::el().w_full().max_w(RADAR_SIDE).aspect_ratio(1.).child(
                            r::canvas(shape.view_box(RADAR_SIDE, RADAR_SIDE))
                                .key(format!("{key}-plot"))
                                .pin(Some(0.), Some(0.), Some(0.), Some(0.))
                                .a11y_hidden(),
                        ),
                    ),
            );
        }
        let mut list = r::col()
            .key(format!("{key}-observations"))
            .role("list")
            .label("Valores")
            .w_full()
            .gap(tok::SPACE.xs);
        let passive = PointActions::default();
        for (s, series) in self.series.iter().enumerate() {
            for i in 0..count.max(series.points.len()) {
                let point = series.points.get(i);
                let axis = self
                    .axes
                    .get(i)
                    .map(|name| format!("{}: {}", i + 1, name))
                    .unwrap_or_else(|| {
                        point
                            .map(|p| format!("Sem eixo: {}", p.label))
                            .unwrap_or_else(|| "Sem eixo".into())
                    });
                let value = point.and_then(|p| p.value);
                let mut display = say(value);
                if count <= i {
                    display = format!("{display} (Sem eixo)");
                } else if range_valid
                    && value.is_some_and(|v| v.is_finite() && (v < min || v > max))
                {
                    display = format!("{display} (Fora da faixa)");
                }
                list = list.child(observation(
                    &key,
                    (s, i),
                    format!("{}: {}", series.label, axis),
                    display,
                    t,
                    s,
                    &passive,
                ));
            }
        }
        Node::from_el(root.child(list))
    }
}
