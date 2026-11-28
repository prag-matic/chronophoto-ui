//! Transient exponential ease-out decay pulses.

use std::time::Instant;

use gpui_kit::App;

/// Computes an exponential ease-out decay from `1.0` at `0ms` to `0.0` at `duration_ms`.
pub fn decay_ease_out(elapsed_ms: f32, duration_ms: f32) -> f32 {
    if elapsed_ms <= 0.0 {
        return 1.0;
    }
    if elapsed_ms >= duration_ms || duration_ms <= 0.0 {
        return 0.0;
    }
    let t = (elapsed_ms / duration_ms).clamp(0.0, 1.0);
    (1.0 - t).powi(3)
}

/// A transient ease-out pulse over a fixed duration in milliseconds.
///
/// # Examples
///
/// ```
/// use std::time::Instant;
/// use chronophoto_ui::motion::DecayPulse;
///
/// let mut pulse = DecayPulse::new(240.0);
/// let now = Instant::now();
/// pulse.trigger(now);
/// assert_eq!(pulse.intensity_with_motion(now, false), 1.0);
///
/// // Reduced motion suppresses flash intensity and clears the active pulse.
/// assert_eq!(pulse.intensity_with_motion(now, true), 0.0);
/// assert!(!pulse.step_with_motion(now, true));
/// assert_eq!(pulse.intensity(now), 0.0);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct DecayPulse {
    duration_ms: f32,
    started_at: Option<Instant>,
}

impl DecayPulse {
    /// Creates a new [`DecayPulse`] with the given `duration_ms`.
    pub const fn new(duration_ms: f32) -> Self {
        Self {
            duration_ms,
            started_at: None,
        }
    }

    /// Starts (or restarts) the pulse at `now`.
    pub fn trigger(&mut self, now: Instant) {
        self.started_at = Some(now);
    }

    /// Clears any active pulse immediately.
    pub fn clear(&mut self) {
        self.started_at = None;
    }

    /// Returns the current pulse intensity in `0.0..=1.0` at `now`.
    pub fn intensity(&self, now: Instant) -> f32 {
        self.started_at
            .map(|started| {
                let elapsed_ms = now.saturating_duration_since(started).as_secs_f32() * 1000.0;
                decay_ease_out(elapsed_ms, self.duration_ms)
            })
            .unwrap_or(0.0)
    }

    /// Returns the pulse intensity at `now`, or `0.0` when `reduce_motion` is `true`.
    pub fn intensity_with_motion(&self, now: Instant, reduce_motion: bool) -> f32 {
        if reduce_motion {
            0.0
        } else {
            self.intensity(now)
        }
    }

    /// Returns the pulse intensity at `now` while honoring `cx.reduce_motion()`.
    pub fn intensity_for_app(&self, now: Instant, cx: &App) -> f32 {
        self.intensity_with_motion(now, cx.reduce_motion())
    }

    /// Advances the pulse at `now`, clearing it once expired.
    ///
    /// Returns `true` while the pulse remains active.
    pub fn step(&mut self, now: Instant) -> bool {
        let Some(started) = self.started_at else {
            return false;
        };
        let elapsed_ms = now.saturating_duration_since(started).as_secs_f32() * 1000.0;
        if elapsed_ms < self.duration_ms {
            true
        } else {
            self.started_at = None;
            false
        }
    }

    /// Advances the pulse at `now`, clearing it immediately when `reduce_motion` is `true`.
    pub fn step_with_motion(&mut self, now: Instant, reduce_motion: bool) -> bool {
        if reduce_motion {
            self.clear();
            false
        } else {
            self.step(now)
        }
    }

    /// Advances the pulse at `now` while honoring `cx.reduce_motion()`.
    pub fn step_for_app(&mut self, now: Instant, cx: &App) -> bool {
        self.step_with_motion(now, cx.reduce_motion())
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn decay_ease_out_is_monotonic_and_bounded() {
        assert_eq!(decay_ease_out(0.0, 400.0), 1.0);
        let mid = decay_ease_out(200.0, 400.0);
        assert!(mid > 0.0 && mid < 0.2);
        assert_eq!(decay_ease_out(400.0, 400.0), 0.0);
        assert_eq!(decay_ease_out(500.0, 400.0), 0.0);
    }

    #[test]
    fn decay_pulse_triggers_decays_and_expires() {
        let mut pulse = DecayPulse::new(200.0);
        let t0 = Instant::now();
        assert_eq!(pulse.intensity(t0), 0.0);
        assert!(!pulse.step(t0));

        pulse.trigger(t0);
        assert_eq!(pulse.intensity(t0), 1.0);
        assert!(pulse.step(t0 + Duration::from_millis(50)));
        assert!(pulse.intensity(t0 + Duration::from_millis(50)) > 0.4);

        assert!(!pulse.step(t0 + Duration::from_millis(250)));
        assert_eq!(pulse.intensity(t0 + Duration::from_millis(250)), 0.0);
    }

    #[test]
    fn decay_pulse_suppresses_flash_under_reduced_motion() {
        let mut pulse = DecayPulse::new(240.0);
        let t0 = Instant::now();
        pulse.trigger(t0);

        assert_eq!(pulse.intensity_with_motion(t0, true), 0.0);
        assert!(!pulse.step_with_motion(t0, true));
        assert_eq!(pulse.intensity(t0), 0.0);
    }

    #[cfg(feature = "test-support")]
    #[gpui_kit::test]
    fn decay_pulse_step_for_app_honors_reduce_motion(cx: &mut gpui_kit::TestAppContext) {
        cx.update(|cx| {
            let mut pulse = DecayPulse::new(240.0);
            let t0 = Instant::now();
            pulse.trigger(t0);

            cx.set_reduce_motion(false);
            assert!(pulse.step_for_app(t0, cx));
            assert_eq!(pulse.intensity_for_app(t0, cx), 1.0);

            cx.set_reduce_motion(true);
            assert_eq!(pulse.intensity_for_app(t0, cx), 0.0);
            assert!(!pulse.step_for_app(t0, cx));
            assert_eq!(pulse.intensity(t0), 0.0);
        });
    }
}
