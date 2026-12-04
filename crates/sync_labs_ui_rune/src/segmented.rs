//! Segmented v2 candidate 02: raised selection on a track, with the historical underline available.
use crate::button::{act, ring};
use crate::layout::spring;
use crate::theme::{colour, shadow, text_style};
use crate::{Node, Theme, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_core::choice::Choice;
use sync_labs_ui_tokens as tok;

/// Exclusive app-owned selection. The group announces the effective selected label and individual
/// radio items expose checked/disabled state. A stale index is displayed as an enabled fallback;
/// rendering never calls `on_pick` to mutate the app's value.
///
/// ```
/// use sync_labs_ui_rune::{Accent, Segmented, Theme};
/// let _node = Segmented::new("view", &["Board", "List"], 0)
///     .label("View").on_pick(|selected: &mut usize, i, _| *selected = i)
///     .build(&Theme::new(false, Accent::Blue));
/// ```
pub struct Segmented {
    key: String,
    labels: Vec<String>,
    selected: usize,
    width: Option<f32>,
    label: Option<String>,
    disabled: Vec<usize>,
    underline: bool,
    tint: Option<(tok::Rgba, tok::Rgba)>,
    selected_ink: Option<tok::Rgba>,
    dots: Option<Vec<tok::Rgba>>,
    pick: Option<Rc<dyn Fn(r::El, usize) -> r::El>>,
}
impl Segmented {
    pub fn new<T: AsRef<str>>(key: impl Into<String>, labels: &[T], selected: usize) -> Segmented {
        Segmented {
            key: key.into(),
            labels: labels.iter().map(|l| l.as_ref().to_owned()).collect(),
            selected,
            width: None,
            label: None,
            disabled: Vec::new(),
            underline: false,
            tint: None,
            selected_ink: None,
            dots: None,
            pick: None,
        }
    }
    /// Total width; without it, the parent's.
    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }
    /// Accessible name of the `radiogroup`.
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    /// Disable option indices in both pointer and keyboard navigation; out-of-range indices are ignored.
    pub fn disabled_options(mut self, indices: &[usize]) -> Self {
        self.disabled = indices.to_vec();
        self
    }
    /// The historical R1 underlined view; the v2 candidate uses a flat track by default.
    pub fn underline(mut self) -> Self {
        self.underline = true;
        self
    }
    /// Status colour (D18): (state colour, `on_status`) or (accent, `on_accent`). The tinted
    /// control keeps the filled thumb of the accepted option.
    pub fn tint(mut self, fill: tok::Rgba, label: tok::Rgba) -> Self {
        self.tint = Some((fill, label));
        self
    }
    /// Label colour for the selected item on the flat track; ignored with tint or `.underline(true)`.
    pub fn selected_ink(mut self, c: tok::Rgba) -> Self {
        self.selected_ink = Some(c);
        self
    }
    /// One 8 dot per option in its colour instead of its text, which stays its accessible name;
    /// the picked dot takes the tint's label colour (the status row of the context menu).
    pub fn dots(mut self, colours: Vec<tok::Rgba>) -> Self {
        self.dots = Some(colours);
        self
    }
    /// Press and arrow keys (radio items follow focus).
    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, &mut Tx<'_>) + Clone + 'static,
    ) -> Self {
        self.pick = Some(Rc::new(move |el: r::El, i| {
            let f = f.clone();
            act(move |s: &mut S, tx| f(s, i, tx)).apply(el)
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        self.build_with_pad(t, tok::SPACE.xxs)
    }
    /// The track inset is an internal geometry knob (2 by default); tests also measure 3.
    /// Equal grid cells inside the inset are exactly `Choice::thumb(width, pad)`.
    pub(crate) fn build_with_pad(self, t: &Theme, pad: f32) -> Node {
        let q = t.tone();
        let n = self.labels.len();
        let sel = Choice {
            len: n,
            selected: self.selected,
        }
        .enabled_selection(&self.disabled);
        let flat = !self.underline && self.tint.is_none();
        let underline = self.underline && self.tint.is_none();
        let pad = if flat { 0. } else { pad };
        let key = self.key;
        let mut root = r::row()
            .key(key.clone())
            .role("radiogroup")
            .a11y_value(
                sel.map(|i| self.labels[i].clone())
                    .unwrap_or_else(|| "none".into()),
            )
            .focus_group()
            // R1: inherited body line (21) plus two 8 pt option insets, track inset and hairline.
            .h(match &self.dots {
                // Accepted `.xsg-seg button { min-height: round_button }` around an 8 dot.
                Some(_) => tok::SIZE.round_button + 2. * pad,
                None => {
                    tok::TYPE.body.line
                        + 2. * tok::SPACE.s
                        + 2. * pad
                        + if flat {
                            tok::SPACE.xxs
                        } else if underline {
                            1.
                        } else {
                            0.
                        }
                }
            })
            .equal_columns(n.max(1));
        root = match self.width {
            Some(w) => root.w(w),
            None => root.w_full(),
        };
        root = root.label(self.label.unwrap_or_else(|| key.clone()));
        let mut indicator = r::el()
            .key(format!("{key}-indicator"))
            .grid_cell(sel.unwrap_or(0))
            .motion(spring(tok::SPRING.slide))
            .a11y_hidden();
        let picked = if flat {
            root = root
                .gap(tok::SPACE.s)
                .border_sides([0., 0., tok::SPACE.xxs, 0.], colour(q.sep))
                .border_layout();
            indicator = indicator.self_end().h(3.).fill(colour(q.accent_text));
            self.selected_ink.unwrap_or(q.accent_text)
        } else if underline {
            // Underline: flat options, a 3 pt accent line over a hairline.
            root = root
                .padding(pad)
                .border_sides([0., 0., 1., 0.], colour(q.sep))
                .border_layout();
            // CSS `bottom:0` sits on the hairline, below the track inset.
            indicator = indicator.self_end().mb(-pad).h(3.).fill(colour(q.accent));
            q.accent_text
        } else {
            let (fill, ink) = self.tint.unwrap_or((q.card, q.text));
            root = root
                .padding(pad)
                .radius(tok::RADIUS.row)
                .fill(colour(q.fill2));
            indicator = indicator
                .radius(tok::RADIUS.control)
                .fill(colour(fill))
                .box_shadow(shadow(q, &tok::SHADOW.status_thumb));
            ink
        };
        if sel.is_some() {
            root = root.child(indicator);
        }
        for (i, l) in self.labels.into_iter().enumerate() {
            let on = sel == Some(i);
            let disabled = self.disabled.contains(&i);
            let mut option = r::row()
                .key(format!("{key}-option-{i}"))
                .grid_cell(i)
                .role("radio")
                .label(l.clone())
                .checked(on)
                .focus_selected(on)
                .position_in_set(i + 1, n)
                .center()
                .radius(tok::RADIUS.control)
                .child(match self.dots.as_ref().and_then(|d| d.get(i)) {
                    Some(&dot) => r::el()
                        .key(format!("{key}-dot-{i}"))
                        .size(tok::SPACE.s, tok::SPACE.s)
                        .radius(tok::SPACE.s / 2.)
                        .fill(colour(if on { picked } else { dot }))
                        .a11y_hidden(),
                    None => r::text(l)
                        .key(format!("{key}-label-{i}"))
                        .font(text_style(tok::TYPE.callout_strong))
                        .color(colour(if on {
                            picked
                        } else if underline && !disabled {
                            q.text2
                        } else {
                            // Primary ink preserves contrast over the filled track and disabled tint.
                            q.text
                        }))
                        .truncate()
                        .a11y_hidden(),
                });
            if flat {
                option = option
                    .corners([tok::RADIUS.check, tok::RADIUS.check, 0., 0.])
                    // Three points: between the two spacing tokens.
                    .border_sides([0., 0., 3., 0.], r::Color::TRANSPARENT)
                    .border_layout();
            }
            if disabled {
                option = option.disabled(true).layer_opacity(0.75);
            } else {
                option = ring(option, t, 2.);
                if let Some(p) = &self.pick {
                    option = p(option, i);
                }
            }
            root = root.child(option);
        }
        Node::from_el(root)
    }
}
