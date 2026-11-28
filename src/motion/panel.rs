//! Panel dimension smoothing, named motion tracks, scroll smoothing, and magnetic sash detent flash state.

use std::time::Instant;

use super::pulse::DecayPulse;
use super::scalar::InterpolatedScalar;
use crate::tokens::DETENT_FLASH_MS;

#[derive(Debug, Clone, Copy)]
struct PanelAnim {
    scalar: InterpolatedScalar,
}

impl PanelAnim {
    fn new(current: f32, target: f32) -> Self {
        let mut scalar = InterpolatedScalar::new(f64::from(current), 18.0, 0.5);
        scalar.set_target(f64::from(target));
        Self { scalar }
    }

    fn current(&self) -> f32 {
        self.scalar.current() as f32
    }

    fn target(&self) -> f32 {
        self.scalar.target() as f32
    }

    fn step(&mut self, dt_secs: f64) -> bool {
        self.scalar.step(dt_secs)
    }
}

/// Domain-free panel dimension, extensible named panel tracks, scroll smoothing,
/// and magnetic sash detent flash state.
#[derive(Debug)]
pub struct PanelMotion {
    last_step_at: Option<Instant>,
    sidebar_anim: Option<PanelAnim>,
    inspector_anim: Option<PanelAnim>,
    custom_tracks: Vec<(&'static str, PanelAnim)>,
    table_scroll_anim: Option<PanelAnim>,
    table_scroll_pending_y: Option<f32>,
    sash_detent_flash: DecayPulse,
}

impl Default for PanelMotion {
    fn default() -> Self {
        Self::new()
    }
}

impl PanelMotion {
    /// Creates a new idle [`PanelMotion`] state.
    pub const fn new() -> Self {
        Self {
            last_step_at: None,
            sidebar_anim: None,
            inspector_anim: None,
            custom_tracks: Vec::new(),
            table_scroll_anim: None,
            table_scroll_pending_y: None,
            sash_detent_flash: DecayPulse::new(DETENT_FLASH_MS),
        }
    }

    /// Starts or updates a smooth panel width transition for the left sidebar.
    pub fn animate_sidebar(&mut self, from: f32, to: f32) {
        let current = self.sidebar_anim.map(|a| a.current()).unwrap_or(from);
        if (to - current).abs() <= 0.5 {
            self.sidebar_anim = None;
        } else {
            self.sidebar_anim = Some(PanelAnim::new(current, to));
        }
    }

    /// Starts or updates a smooth panel height transition for the bottom inspector.
    pub fn animate_inspector(&mut self, from: f32, to: f32) {
        let current = self.inspector_anim.map(|a| a.current()).unwrap_or(from);
        if (to - current).abs() <= 0.5 {
            self.inspector_anim = None;
        } else {
            self.inspector_anim = Some(PanelAnim::new(current, to));
        }
    }

    /// Starts or updates a smooth transition for an arbitrary named panel/drawer track.
    pub fn animate_track(&mut self, key: &'static str, from: f32, to: f32) {
        let current = self
            .custom_tracks
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, a)| a.current())
            .unwrap_or(from);
        self.custom_tracks.retain(|(k, _)| *k != key);
        if (to - current).abs() > 0.5 {
            self.custom_tracks.push((key, PanelAnim::new(current, to)));
        }
    }

    /// Clears any active sidebar animation during direct pointer drag (zero lag).
    pub fn set_sidebar_immediate(&mut self) {
        self.sidebar_anim = None;
    }

    /// Clears any active inspector animation during direct pointer drag (zero lag).
    pub fn set_inspector_immediate(&mut self) {
        self.inspector_anim = None;
    }

    /// Clears an active custom track animation during direct pointer drag (zero lag).
    pub fn set_track_immediate(&mut self, key: &str) {
        self.custom_tracks.retain(|(k, _)| *k != key);
    }

    /// Starts or updates a smooth vertical scroll transition.
    pub fn animate_table_scroll(&mut self, from: f32, to: f32) {
        let current = self.table_scroll_anim.map(|a| a.current()).unwrap_or(from);
        if (to - current).abs() <= 0.5 {
            self.table_scroll_anim = None;
            self.table_scroll_pending_y = Some(to);
        } else {
            self.table_scroll_anim = Some(PanelAnim::new(current, to));
        }
    }

    /// Returns the active animated scroll offset, if any.
    pub fn current_table_scroll(&self) -> Option<f32> {
        self.table_scroll_anim.map(|a| a.current())
    }

    /// Returns the next scroll offset to apply to the scroll handle, if one was stepped.
    pub fn take_table_scroll_y(&mut self) -> Option<f32> {
        self.table_scroll_pending_y.take()
    }

    /// Cancels any active keyboard scroll animation when the user scrolls manually.
    pub fn clear_table_scroll(&mut self) {
        self.table_scroll_anim = None;
        self.table_scroll_pending_y = None;
    }

    /// Returns the active animated sidebar width, or `fallback` when settled.
    pub fn current_sidebar_width(&self, fallback: f32) -> f32 {
        self.sidebar_anim.map(|a| a.current()).unwrap_or(fallback)
    }

    /// Returns the active animated inspector height, or `fallback` when settled.
    pub fn current_inspector_height(&self, fallback: f32) -> f32 {
        self.inspector_anim.map(|a| a.current()).unwrap_or(fallback)
    }

    /// Returns the active animated value for a named track, or `fallback` when settled.
    pub fn current_track(&self, key: &str, fallback: f32) -> f32 {
        self.custom_tracks
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, a)| a.current())
            .unwrap_or(fallback)
    }

    /// Triggers a brief tactile flash along the active resize sash on magnetic detent.
    pub fn trigger_sash_detent(&mut self, now: Instant) {
        self.sash_detent_flash.trigger(now);
    }

    /// Returns the current detent flash intensity (`0.0..=1.0`).
    pub fn sash_detent_flash(&self, now: Instant) -> f32 {
        self.sash_detent_flash.intensity(now)
    }

    /// Advances all panel and scroll animations toward their targets for `now`.
    ///
    /// Returns `true` while any animation or detent flash remains active.
    pub fn step(&mut self, now: Instant) -> bool {
        let dt = self
            .last_step_at
            .map(|prev| now.saturating_duration_since(prev).as_secs_f64())
            .unwrap_or(1.0 / 60.0)
            .clamp(0.001, 0.1);
        self.last_step_at = Some(now);

        let mut any_active = false;

        if let Some(mut anim) = self.sidebar_anim {
            if anim.step(dt) {
                self.sidebar_anim = Some(anim);
                any_active = true;
            } else {
                self.sidebar_anim = None;
            }
        }
        if let Some(mut anim) = self.inspector_anim {
            if anim.step(dt) {
                self.inspector_anim = Some(anim);
                any_active = true;
            } else {
                self.inspector_anim = None;
            }
        }
        self.custom_tracks.retain_mut(|(_, anim)| {
            let active = anim.step(dt);
            if active {
                any_active = true;
            }
            active
        });
        if let Some(mut anim) = self.table_scroll_anim {
            if anim.step(dt) {
                self.table_scroll_anim = Some(anim);
                self.table_scroll_pending_y = Some(anim.current());
                any_active = true;
            } else {
                self.table_scroll_anim = None;
                self.table_scroll_pending_y = Some(anim.target());
            }
        }
        if self.sash_detent_flash.step(now) {
            any_active = true;
        }

        if !any_active {
            self.last_step_at = None;
        }
        any_active
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn panel_motion_interpolates_and_yields_to_immediate_drag() {
        let mut motion = PanelMotion::new();
        let t0 = Instant::now();
        motion.animate_sidebar(52.0, 220.0);
        motion.animate_track("right-inspector", 0.0, 300.0);
        assert!(motion.step(t0 + Duration::from_millis(16)));
        let mid = motion.current_sidebar_width(220.0);
        assert!(mid > 52.0 && mid < 220.0);
        let custom_mid = motion.current_track("right-inspector", 300.0);
        assert!(custom_mid > 0.0 && custom_mid < 300.0);

        // Pointer drag clears animation immediately with zero lag.
        motion.set_sidebar_immediate();
        motion.set_track_immediate("right-inspector");
        assert_eq!(motion.current_sidebar_width(245.0), 245.0);
        assert_eq!(motion.current_track("right-inspector", 280.0), 280.0);

        // Detent flash decays cleanly.
        motion.trigger_sash_detent(t0);
        assert!(motion.sash_detent_flash(t0 + Duration::from_millis(40)) > 0.5);
        assert_eq!(
            motion.sash_detent_flash(t0 + Duration::from_millis(300)),
            0.0
        );
    }

    #[test]
    fn panel_motion_table_scroll_steps_and_clears() {
        let mut motion = PanelMotion::new();
        let t0 = Instant::now();
        motion.animate_table_scroll(0.0, 300.0);
        assert!(motion.step(t0 + Duration::from_millis(16)));
        let y = motion.take_table_scroll_y().expect("pending scroll offset");
        assert!(y > 0.0 && y < 300.0);
        assert!(motion.take_table_scroll_y().is_none());

        motion.clear_table_scroll();
        assert!(motion.current_table_scroll().is_none());
    }
}
