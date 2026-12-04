use crate::theme::{colour, kit, text_style};
use crate::{Node, Theme, Tx};
use rune as r;
use rune_kit as rk;
use std::rc::Rc;
use sync_labs_ui_core::fields::SliderTicks;
use sync_labs_ui_tokens as tok;
/// Slider with explicit finite range and step. Invalid geometry disables interaction.
/// ```
/// use sync_labs_ui_rune::{Slider,Theme,Accent};
/// let _=Slider::new("range","Value",0.,100.,5.,50.).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Slider {
    key: String,
    label: String,
    min: f64,
    max: f64,
    step: f64,
    value: f64,
    disabled: bool,
    track_width: f32,
    bind: Option<Box<dyn FnOnce(rk::Slider, SliderTicks) -> rk::Slider>>,
    a11y: Option<Box<dyn FnOnce(r::El, SliderTicks) -> r::El>>,
}
impl Slider {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        min: f64,
        max: f64,
        step: f64,
        value: f64,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            min,
            max,
            step,
            value,
            disabled: false,
            track_width: 180.,
            bind: None,
            a11y: None,
        }
    }
    /// Explicit painted track width in points (default: 180 in the pinned Rune kit).
    /// To fill a row, pass the measured shell width minus 32 points (two 16-point insets).
    pub fn track_width(mut self, width: f32) -> Self {
        self.track_width = width;
        self
    }
    pub fn disabled(mut self, b: bool) -> Self {
        self.disabled = b;
        self
    }
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, f64, &mut Tx<'_>) + 'static) -> Self {
        let f = Rc::new(f);
        let g = f.clone();
        self.bind = Some(Box::new(move |slider, ticks| {
            slider.on_change_tx(move |s: &mut S, v, _, tx| {
                if let Some(value) = ticks.value(v.round() as u32) {
                    f(s, value, &mut Tx::new(tx));
                }
            })
        }));
        self.a11y = Some(Box::new(move |el, ticks| {
            el.on_set_value(move |s: &mut S, v, tx| {
                if let Some(value) = ticks.index(v).and_then(|i| ticks.value(i)) {
                    g(s, value, &mut Tx::new(tx));
                }
            })
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let ticks = SliderTicks::new(self.min, self.max, self.step);
        let index = ticks.and_then(|t| t.index(self.value));
        let valid = ticks.zip(index).and_then(|(t, i)| t.value(i));
        let disabled = self.disabled || valid.is_none() || self.bind.is_none();
        let mut slider = rk::Slider::new(self.key.clone(), index.unwrap_or(0) as f32)
            .width(self.track_width)
            .step(1.)
            .range(0.0..=ticks.map_or(1., |t| t.count() as f32))
            .label(self.label.clone())
            .hide_label()
            .disabled(disabled);
        if !disabled && let (Some(bind), Some(ticks)) = (self.bind, ticks) {
            slider = bind(slider, ticks)
        }
        let mut el = slider.build(kit(t));
        if let Some(value) = valid {
            el = el
                .range_value(value, self.min, self.max)
                .range_step(self.step)
                .a11y_value(value.to_string());
        }
        if !disabled && let (Some(a11y), Some(ticks)) = (self.a11y, ticks) {
            el = a11y(el, ticks)
        }
        let value = valid
            .map(|x| x.to_string())
            .unwrap_or_else(|| "Invalid range".into());
        Node::from_el(
            r::col()
                .w_full()
                .fill(colour(q.tile))
                .radius(tok::RADIUS.group)
                .padding(16.)
                .gap(tok::SPACE.xs)
                .child(
                    r::row()
                        .w_full()
                        .child(
                            r::text(self.label)
                                .font(text_style(tok::TYPE.callout_strong))
                                .color(colour(q.text))
                                .grow(1.),
                        )
                        .child(r::text(value).color(colour(q.text2))),
                )
                .child(el.w_full())
                .child(
                    r::row()
                        .w_full()
                        .justify_between()
                        .child(
                            r::text(self.min.to_string())
                                .font(text_style(tok::TYPE.caption))
                                .color(colour(q.text2)),
                        )
                        .child(
                            r::text(self.max.to_string())
                                .font(text_style(tok::TYPE.caption))
                                .color(colour(q.text2)),
                        ),
                ),
        )
    }
}
