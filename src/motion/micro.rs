//! Calibrated micro-motion helpers: `reduce_motion`-aware springs, transitions,
//! hue-safe color blending, and keyed click-detent flash state.

use std::time::{Duration, Instant};

use gpui_kit::base::{Spring, Transition, spring, transition};
use gpui_kit::{App, ElementId, Entity, Hsla, Window};

use super::pulse::DecayPulse;

/// Drives a critically damped [`Spring`] toward `target` (`0.0..=1.0`), snapping
/// immediately when `cx.reduce_motion()` is enabled.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::motion::chrono_spring;
/// # fn demo(window: &mut gpui_kit::Window, cx: &mut gpui_kit::App) {
/// let progress = chrono_spring("btn-bar", 1.0, 160, window, cx);
/// let _ = progress;
/// # }
/// ```
pub fn chrono_spring(
    id: impl Into<ElementId>,
    target: f32,
    duration_ms: u64,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let clamped = target.clamp(0.0, 1.0);
    if cx.reduce_motion() {
        return clamped;
    }
    spring(
        id.into(),
        clamped,
        Spring::new(Duration::from_millis(duration_ms)),
        window,
        cx,
    )
    .clamp(0.0, 1.0)
}

/// Drives a [`Transition`] toward `target` (`0.0..=1.0`), snapping immediately
/// when `cx.reduce_motion()` is enabled.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::motion::chrono_transition;
/// # fn demo(window: &mut gpui_kit::Window, cx: &mut gpui_kit::App) {
/// let t = chrono_transition("focus-lock", 1.0, 100, window, cx);
/// let _ = t;
/// # }
/// ```
pub fn chrono_transition(
    id: impl Into<ElementId>,
    target: f32,
    duration_ms: u64,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let clamped = target.clamp(0.0, 1.0);
    if cx.reduce_motion() {
        return clamped;
    }
    transition(
        id.into(),
        clamped,
        Transition::new(Duration::from_millis(duration_ms)),
        window,
        cx,
    )
    .clamp(0.0, 1.0)
}

/// Interpolates between `from` and `to` in HSLA space using shortest-arc hue
/// blending and neutral-hue preservation for achromatic endpoints.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::gpui_kit::hsla;
/// use chronophoto_ui::motion::blend_hsla;
///
/// let a = hsla(0.0, 0.0, 0.1, 1.0);
/// let b = hsla(0.08, 0.8, 0.55, 1.0);
/// let mid = blend_hsla(a, b, 0.5);
/// assert!((mid.l - 0.325).abs() < 1e-4);
/// ```
pub fn blend_hsla(from: Hsla, to: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 {
        return from;
    }
    if t >= 1.0 {
        return to;
    }
    let h = if from.s < 0.01 {
        to.h
    } else if to.s < 0.01 {
        from.h
    } else {
        let mut delta = to.h - from.h;
        if delta > 0.5 {
            delta -= 1.0;
        } else if delta < -0.5 {
            delta += 1.0;
        }
        (from.h + delta * t).rem_euclid(1.0)
    };
    Hsla {
        h,
        s: from.s + (to.s - from.s) * t,
        l: from.l + (to.l - from.l) * t,
        a: from.a + (to.a - from.a) * t,
    }
}

/// Keyed state backing one-shot click/state-change detent flashes.
#[derive(Debug)]
pub struct DetentState {
    pulse: DecayPulse,
    pending: bool,
}

impl DetentState {
    fn new(duration_ms: f32) -> Self {
        Self {
            pulse: DecayPulse::new(duration_ms),
            pending: false,
        }
    }

    /// Triggers a detent flash and schedules a ~60fps wakeup loop only while active.
    pub fn trigger(&mut self, entity: &Entity<Self>, window: &mut Window, cx: &mut App) {
        if cx.reduce_motion() {
            self.pulse.clear();
            return;
        }
        let now = Instant::now();
        self.pulse.trigger(now);
        if !self.pending {
            self.pending = true;
            schedule_detent_tick(entity.downgrade(), window, cx);
        }
    }

    /// Returns the current detent flash intensity (`0.0..=1.0`), or `0.0` under `reduce_motion`.
    pub fn intensity(&self, cx: &App) -> f32 {
        self.pulse.intensity_for_app(Instant::now(), cx)
    }
}

fn schedule_detent_tick(
    weak: gpui_kit::WeakEntity<DetentState>,
    window: &mut Window,
    cx: &mut App,
) {
    window
        .spawn(cx, async move |cx| {
            cx.background_executor()
                .timer(Duration::from_millis(16))
                .await;
            let _ = cx.update(|window, cx| {
                let mut keep_going = false;
                let _ = weak.update(cx, |st, cx| {
                    let active = st.pulse.step_for_app(Instant::now(), cx);
                    st.pending = active;
                    keep_going = active;
                });
                window.refresh();
                if keep_going {
                    schedule_detent_tick(weak, window, cx);
                }
            });
        })
        .detach();
}

/// Returns a keyed [`Entity<DetentState>`] for one-shot border/accent detent flashes.
pub fn use_detent_state(
    id: &ElementId,
    key: &'static str,
    duration_ms: f32,
    window: &mut Window,
    cx: &mut App,
) -> Entity<DetentState> {
    window.use_keyed_state((id.clone(), key), cx, |_, _| DetentState::new(duration_ms))
}

struct EnterState {
    mounted_at: Instant,
    pending: bool,
}

/// Returns a cubic ease-out mount-entrance progress (`0.0..=1.0`) over `duration_ms`,
/// snapping immediately to `1.0` when `cx.reduce_motion()` is enabled.
pub fn enter_progress(id: &ElementId, duration_ms: u64, window: &mut Window, cx: &mut App) -> f32 {
    if cx.reduce_motion() || duration_ms == 0 {
        return 1.0;
    }
    let state = window.use_keyed_state((id.clone(), "enter"), cx, |_, _| EnterState {
        mounted_at: Instant::now(),
        pending: false,
    });
    let (elapsed_ms, pending) = {
        let st = state.read(cx);
        (st.mounted_at.elapsed().as_secs_f32() * 1000.0, st.pending)
    };
    let dur = duration_ms as f32;
    if elapsed_ms >= dur {
        return 1.0;
    }
    if !pending {
        state.update(cx, |st, _| st.pending = true);
        let weak = state.downgrade();
        window
            .spawn(cx, async move |cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                let _ = cx.update(|window, cx| {
                    let _ = weak.update(cx, |st, _| st.pending = false);
                    window.refresh();
                });
            })
            .detach();
    }
    let t = (elapsed_ms / dur).clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

#[cfg(test)]
mod tests {
    use gpui_kit::hsla;

    use super::*;

    #[test]
    fn blend_hsla_preserves_chromatic_hue_from_neutral() {
        let neutral = hsla(0.0, 0.0, 0.1, 1.0);
        let amber = hsla(0.08, 0.85, 0.55, 1.0);
        let mid = blend_hsla(neutral, amber, 0.5);
        assert!((mid.h - 0.08).abs() < 1e-5);
        assert!((mid.s - 0.425).abs() < 1e-5);
    }

    #[test]
    fn blend_hsla_wraps_shortest_hue_arc() {
        let red_low = hsla(0.02, 0.8, 0.5, 1.0);
        let red_high = hsla(0.98, 0.8, 0.5, 1.0);
        let mid = blend_hsla(red_low, red_high, 0.5);
        assert!(mid.h < 0.01 || mid.h > 0.99);
    }
}
