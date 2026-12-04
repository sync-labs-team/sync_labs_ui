//! Discrete selection and indicator geometry shared by segmented controls.

/// An optional app-owned selection stays absent when its item was removed.
pub fn valid_index(len: usize, current: Option<usize>) -> Option<usize> {
    current.filter(|&i| i < len)
}

/// A selection among equally wide choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    /// Number of choices available.
    pub len: usize,
    /// Zero-based selected choice.
    pub selected: usize,
}

impl Choice {
    /// Display a valid enabled selection without changing the caller's value. A stale index is
    /// clamped; if it is disabled, fall back to the first enabled item. No enabled items means none.
    pub fn enabled_selection(&self, disabled: &[usize]) -> Option<usize> {
        let selected = self.selected.min(self.len.checked_sub(1)?);
        if !disabled.contains(&selected) {
            Some(selected)
        } else {
            (0..self.len).find(|i| !disabled.contains(i))
        }
    }

    /// Move by `delta` choices, wrapping at either end. An empty choice stays at zero.
    pub fn step(&mut self, delta: isize) {
        if self.len == 0 {
            self.selected = 0;
            return;
        }
        let selected = self.selected % self.len;
        let offset = delta.unsigned_abs() % self.len;
        self.selected = if delta < 0 {
            if offset <= selected {
                selected - offset
            } else {
                self.len - (offset - selected)
            }
        } else if offset >= self.len - selected {
            offset - (self.len - selected)
        } else {
            selected + offset
        };
    }

    /// Return the indicator's horizontal position and width in points, inside the outer padding.
    /// Empty choices have no indicator (zero width at the padding).
    pub fn thumb(&self, width: f32, pad: f32) -> (f32, f32) {
        if self.len == 0 {
            return (pad, 0.0);
        }
        let w = (width - 2.0 * pad) / self.len as f32;
        (pad + self.selected as f32 * w, w)
    }
}

#[cfg(test)]
mod tests {
    use super::Choice;

    #[test]
    fn v2_02_selection_is_valid_for_empty_disabled_and_stale_indices() {
        let mut c = Choice {
            len: 0,
            selected: usize::MAX,
        };
        assert_eq!(c.enabled_selection(&[]), None);
        c.len = 3;
        assert_eq!(c.enabled_selection(&[99]), Some(2));
        assert_eq!(c.enabled_selection(&[2]), Some(0));
        c.selected = 1;
        assert_eq!(c.enabled_selection(&[0, 2]), Some(1));
        assert_eq!(c.enabled_selection(&[0, 1, 2]), None);
        assert_eq!(
            c.selected, 1,
            "resolving a stale value must not mutate the host state"
        );
    }

    #[test]
    fn choice_steps_and_thumb_geometry() {
        for len in 2..=5 {
            let mut choice = Choice { len, selected: 0 };
            choice.step(-1);
            assert_eq!(choice.selected, len - 1);
            choice.step(1);
            assert_eq!(choice.selected, 0);
            for width in [220.0, 340.0] {
                for pad in [2.0, 3.0] {
                    for i in 0..len {
                        choice.selected = i;
                        let w = (width - 2.0 * pad) / len as f32;
                        let (x, actual_w) = choice.thumb(width, pad);
                        assert!((actual_w - w).abs() < 0.001);
                        assert!((x - (pad + i as f32 * w)).abs() < 0.001);
                    }
                }
            }
        }
    }

    #[test]
    fn choice_handles_empty_and_large_deltas() {
        let mut choice = Choice {
            len: 0,
            selected: 0,
        };
        choice.step(1);
        assert_eq!(
            choice,
            Choice {
                len: 0,
                selected: 0
            }
        );
        assert_eq!(choice.thumb(220.0, 3.0), (3.0, 0.0));
        choice.len = 5;
        choice.step(12);
        assert_eq!(choice.selected, 2);
        choice.step(-13);
        assert_eq!(choice.selected, 4);
        choice.step(isize::MIN);
        assert_eq!(
            choice.selected,
            (4usize + 5 - isize::MIN.unsigned_abs() % 5) % 5
        );
    }

    #[test]
    fn v2_optional_choice_never_selects_missing_item() {
        assert_eq!(super::valid_index(0, Some(0)), None);
        assert_eq!(super::valid_index(2, Some(2)), None);
        assert_eq!(super::valid_index(2, None), None);
        assert_eq!(super::valid_index(2, Some(1)), Some(1));
    }
}
