use crate::button::ring;
use crate::theme::colour;
use crate::{Divider, DividerOrientation, Node, Theme, Tx};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_core::fit::nonnegative;
use sync_labs_ui_tokens as tok;

/// The axis along which the two panes resize.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitAxis {
    /// Side-by-side panes, resized left/right.
    Horizontal,
    /// Stacked panes, resized up/down.
    Vertical,
}

#[derive(Clone, Copy)]
struct ResizeRange {
    min: f32,
    max: f32,
    first: f32,
}

type ResizeWire<E> = Box<dyn FnOnce(E, ResizeRange, SplitAxis) -> E>;

/// A standalone, host-controlled split pane. The host supplies the total extent along the
/// chosen axis, first pane size in logical points, content, and minimum sizes. The handle
/// occupies a token button width (or the available extent, if smaller). Invalid or negative
/// sizes become zero; when both minimums cannot fit, they share the available space proportionally
/// and resizing is disabled. Content is clipped to each pane.
///
/// The handle requests size changes on drag, arrows, Home/End and accessibility set-value.
/// The application decides whether to accept them. The engine retains only the starting extent
/// in gesture scratch during a drag, restoring it on cancellation.
///
/// ```
/// use sync_labs_ui_rune::{Accent, SplitAxis, SplitPane, Theme, text};
/// let _ = SplitPane::new("split", "Resize panes", SplitAxis::Horizontal, 400., 180.,
///     [text("First"), text("Second")])
///     .minimums(100., 80.)
///     .on_resize(|size: &mut f32, requested, _| *size = requested)
///     .build(&Theme::new(false, Accent::Blue));
/// ```
pub struct SplitPane {
    key: String,
    label: String,
    axis: SplitAxis,
    extent: f32,
    first: f32,
    minimums: [f32; 2],
    panes: [Node; 2],
    resize: Option<ResizeWire<r::El>>,
}

impl SplitPane {
    /// Create a split with app-owned contents and geometry.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        axis: SplitAxis,
        extent: f32,
        first: f32,
        panes: [Node; 2],
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            axis,
            extent: nonnegative(extent),
            first: nonnegative(first),
            minimums: [0.; 2],
            panes,
            resize: None,
        }
    }

    /// Set the minimum size of the first and second panes.
    pub fn minimums(mut self, first: f32, second: f32) -> Self {
        self.minimums = [nonnegative(first), nonnegative(second)];
        self
    }

    /// Request a bounded first pane size. The host owns the resulting state.
    pub fn on_resize<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx<'_>) + 'static) -> Self {
        let f = Rc::new(f);
        self.resize = Some(Box::new(move |el, range, axis| {
            let request = Rc::new(move |s: &mut S, value: f32, tx: &mut r::Tx| {
                if value.is_finite() {
                    let value = value.clamp(range.min, range.max);
                    if value != range.first {
                        tx.instant();
                        f(s, value, &mut Tx::new(tx));
                    }
                }
            });
            let drag = request.clone();
            let key = request.clone();
            el.on_drag(move |s, d, tx| {
                if d.phase == r::Phase::Down {
                    d.data = range.first;
                    return;
                }
                let delta = if axis == SplitAxis::Horizontal {
                    d.dx
                } else {
                    d.dy
                };
                let value = if d.cancelled() {
                    d.data
                } else {
                    d.data + delta
                };
                drag(s, value, tx);
            })
            .on_key(move |s, ev, tx| {
                let value = match (&ev.key, axis) {
                    (r::Key::Home, _) => range.min,
                    (r::Key::End, _) => range.max,
                    (r::Key::Left, SplitAxis::Horizontal) | (r::Key::Up, SplitAxis::Vertical) => {
                        range.first - tok::SPACE.s
                    }
                    (r::Key::Right, SplitAxis::Horizontal)
                    | (r::Key::Down, SplitAxis::Vertical) => range.first + tok::SPACE.s,
                    _ => return false,
                };
                key(s, value, tx);
                true
            })
            .on_set_value(move |s, value, tx| request(s, value as f32, tx))
        }));
        self
    }

    /// Build the split and its named adjustable handle.
    pub fn build(self, theme: &Theme) -> Node {
        let handle_size = self.extent.min(tok::SIZE.round_button);
        let available = self.extent - handle_size;
        let [first_min, second_min] = self.minimums;
        let total_min = f64::from(first_min) + f64::from(second_min);
        let (min, max) = if total_min > f64::from(available) {
            let first = (f64::from(available) * f64::from(first_min) / total_min) as f32;
            (first, first)
        } else {
            (first_min, (available - second_min).max(first_min))
        };
        let first_size = self.first.clamp(min, max);
        let range = ResizeRange {
            min,
            max,
            first: first_size,
        };
        let horizontal = self.axis == SplitAxis::Horizontal;
        let size = |el: r::El, extent: f32| {
            if horizontal {
                el.w(extent).h_full()
            } else {
                el.w_full().h(extent)
            }
        };
        let pane = |suffix: &str, extent: f32, content: Node| {
            size(
                r::col()
                    .key(format!("{}-{suffix}", self.key))
                    .clip_rounded(0.),
                extent,
            )
            .child(content.el)
        };
        let line = Divider::new(
            format!("{}-line", self.key),
            if horizontal {
                DividerOrientation::Vertical
            } else {
                DividerOrientation::Horizontal
            },
        )
        .build(theme);
        // The pinned AX bridge exposes separator as Splitter only when pressable. A range
        // control with set-value and key actions accurately exposes this adjustable handle.
        let mut handle = size(
            r::row()
                .center()
                .key(format!("{}-handle", self.key))
                .role("slider")
                .role_description("splitter")
                .label(self.label.clone())
                .orientation(if horizontal {
                    r::Orientation::Horizontal
                } else {
                    r::Orientation::Vertical
                })
                .range_value(first_size.into(), min.into(), max.into())
                .range_step(tok::SPACE.s.into())
                .a11y_value(format!("{first_size:.0}"))
                .child(line.el),
            handle_size,
        );
        if max > min
            && let Some(resize) = self.resize
        {
            handle = resize(
                ring(
                    handle
                        .hover(colour(theme.tone().fill2))
                        .cursor(if horizontal {
                            r::Cursor::ResizeEw
                        } else {
                            r::Cursor::ResizeNs
                        }),
                    theme,
                    -2.,
                ),
                range,
                self.axis,
            );
        } else {
            handle = handle.disabled(true);
        }
        let root = if horizontal {
            r::row().w(self.extent).h_full()
        } else {
            r::col().w_full().h(self.extent)
        };
        let [first, second] = self.panes;
        Node::from_el(
            root.key(self.key.clone())
                .role("group")
                .label(self.label)
                .child(pane("first", first_size, first))
                .child(handle)
                .child(pane("second", (available - first_size).max(0.), second)),
        )
    }
}
