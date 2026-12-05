//! Transient feedback primitives: [`ToastStack`], [`ToastCard`], [`Spinner`], and [`Skeleton`].

use std::time::{Duration, Instant};

use gpui_kit::{App, ElementId, Window};

pub mod osd_banner;
pub mod skeleton;
pub mod spinner;
pub mod toast;

pub use osd_banner::*;
pub use skeleton::*;
pub use spinner::*;
pub use toast::*;

pub(super) struct AnimationClock {
    start: Instant,
    pending: bool,
}

/// Tracks elapsed time for a keyed animation and schedules a single window refresh
/// after `next_delay(elapsed)`, avoiding per-frame `request_animation_frame()` redraws.
pub(super) fn elapsed_with_wakeup(
    id: &ElementId,
    key: &'static str,
    next_delay: impl FnOnce(Duration) -> Duration,
    window: &mut Window,
    cx: &mut App,
) -> Duration {
    let state = window.use_keyed_state((id.clone(), key), cx, |_, _| AnimationClock {
        start: Instant::now(),
        pending: false,
    });
    let (elapsed, should_schedule) = {
        let clock = state.read(cx);
        (clock.start.elapsed(), !clock.pending)
    };
    if should_schedule {
        let delay = next_delay(elapsed).max(Duration::from_millis(1));
        state.update(cx, |clock, _| clock.pending = true);
        let weak = state.downgrade();
        window
            .spawn(cx, async move |cx| {
                cx.background_executor().timer(delay).await;
                let _ = cx.update(|window, cx| {
                    let _ = weak.update(cx, |clock, _| clock.pending = false);
                    window.refresh();
                });
            })
            .detach();
    }
    elapsed
}
