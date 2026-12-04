//! Numbers that travel to a target on the caller's clock, with the accepted ease-out curve.

/// Progress 0 to 1 after `elapsed` of `duration` seconds on the cubic ease-out `1 − (1 − t/d)³`
/// (the accepted count and ring curve). Reduced motion, or no duration, lands at once.
pub fn ease_out_cubic(elapsed: f64, duration: f64, reduced: bool) -> f64 {
    if reduced || duration <= 0.0 {
        return 1.0;
    }
    let p = (elapsed / duration).clamp(0.0, 1.0);
    1.0 - (1.0 - p).powi(3)
}

/// A number on its way to a target. The app keeps it in its state and reads it in `poll`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tween {
    from: f64,
    to: f64,
    start: f64,
    duration: f64,
}

impl Tween {
    /// At rest on `value`.
    pub fn new(value: f64) -> Tween {
        Tween {
            from: value,
            to: value,
            start: 0.0,
            duration: 0.0,
        }
    }

    /// Head for `to` from what is shown at `now`, over `duration` seconds: an interruption
    /// continues from the shown value, never back.
    pub fn retarget(&mut self, to: f64, now: f64, duration: f64) {
        self.from = self.value(now, false);
        self.to = to;
        self.start = now;
        self.duration = duration;
    }

    /// The value shown at `now`; reduced motion shows the target.
    pub fn value(&self, now: f64, reduced: bool) -> f64 {
        let p = ease_out_cubic(now - self.start, self.duration, reduced);
        if p <= 0.0 {
            self.from
        } else if p >= 1.0 {
            self.to
        } else if self.from.is_sign_negative() != self.to.is_sign_negative() {
            self.from * (1.0 - p) + self.to * p
        } else {
            self.from + (self.to - self.from) * p
        }
    }

    /// Where it is going.
    pub fn target(&self) -> f64 {
        self.to
    }

    /// True once it has arrived (keep asking for frames until then).
    pub fn settled(&self, now: f64) -> bool {
        now - self.start >= self.duration
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} != {b}");
    }

    #[test]
    fn extreme_signed_tween_is_finite_and_monotonic() {
        let mut t = Tween::new(-f64::MAX);
        t.retarget(f64::MAX, 0.0, 1.0);
        assert_eq!(t.value(0.0, false), -f64::MAX);
        let mut before = -f64::MAX;
        for i in 1..=100 {
            let value = t.value(i as f64 / 100.0, false);
            assert!(value.is_finite() && value >= before);
            before = value;
        }
        assert_eq!(before, f64::MAX);
        assert_eq!(t.value(0.0, true), f64::MAX);
    }

    #[test]
    fn ease_out_cubic_and_reduced() {
        near(ease_out_cubic(0.0, 1.0, false), 0.0);
        near(ease_out_cubic(0.5, 1.0, false), 0.875);
        near(ease_out_cubic(1.0, 1.0, false), 1.0);
        near(ease_out_cubic(3.0, 1.0, false), 1.0);
        near(ease_out_cubic(-1.0, 1.0, false), 0.0);
        near(ease_out_cubic(0.0, 1.0, true), 1.0);
        near(ease_out_cubic(0.0, 0.0, false), 1.0);
    }

    #[test]
    fn tween_retarget_continues_from_shown() {
        let mut t = Tween::new(0.0);
        assert!(t.settled(0.0));
        t.retarget(9.0, 10.0, 1.0);
        near(t.value(10.0, false), 0.0);
        near(t.value(10.5, false), 9.0 * 0.875);
        near(t.value(10.5, true), 9.0);
        assert!(!t.settled(10.5));
        // Interrupted at 10.5: the next leg starts from what is shown, never back.
        let shown = t.value(10.5, false);
        t.retarget(12.0, 10.5, 1.0);
        near(t.value(10.5, false), shown);
        near(t.value(11.5, false), 12.0);
        near(t.target(), 12.0);
        assert!(t.settled(11.5));
    }
}
