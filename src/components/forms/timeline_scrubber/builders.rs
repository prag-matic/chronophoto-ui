use std::rc::Rc;

use gpui_kit::*;

use super::TimelineScrubber;
use crate::components::shared::GridTone;

/// Cue or chapter tick marker rendered along a [`TimelineScrubber`] track.
#[derive(Clone, Debug, PartialEq)]
pub struct TimelineMarker {
    /// Normalized position along the timeline (`0.0..=1.0`).
    pub position: f64,
    /// Optional human-readable label (e.g., chapter title).
    pub label: Option<SharedString>,
    /// Semantic color tone for the tick mark.
    pub tone: GridTone,
}

impl TimelineMarker {
    /// Creates a new [`TimelineMarker`] at normalized `position` (`0.0..=1.0`).
    pub fn new(position: f64) -> Self {
        Self {
            position: position.clamp(0.0, 1.0),
            label: None,
            tone: GridTone::Chrome,
        }
    }

    /// Sets an optional marker label.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the marker color tone.
    pub fn tone(mut self, tone: GridTone) -> Self {
        self.tone = tone;
        self
    }
}

/// Hover coordinate reported by [`TimelineScrubber::on_hover`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimelineHoverPoint {
    /// Normalized timeline position (`0.0..=1.0`).
    pub ratio: f64,
    /// Horizontal offset in pixels relative to the scrubber's leading edge.
    pub local_x: Pixels,
}

impl TimelineScrubber {
    /// Creates a new [`TimelineScrubber`] with `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            progress: 0.0,
            buffered: None,
            loop_range: None,
            markers: Vec::new(),
            step: 0.02,
            disabled: false,
            focus_ring_enabled: true,
            accessibility_label: None,
            focus_handle: None,
            on_seek: None,
            on_hover: None,
        }
    }

    /// Sets the normalized playback/timeline progress (`0.0..=1.0`).
    pub fn progress(mut self, progress: f64) -> Self {
        self.progress = progress;
        self
    }

    /// Sets an optional normalized buffered range (`0.0..=1.0`).
    pub fn buffered(mut self, buffered: f64) -> Self {
        self.buffered = Some(buffered);
        self
    }

    /// Sets an optional highlighted A-B loop range (`0.0..=1.0`).
    pub fn loop_range(mut self, range: Option<(f64, f64)>) -> Self {
        self.loop_range = range;
        self
    }

    /// Sets cue/chapter markers rendered on the track.
    pub fn markers(mut self, markers: Vec<TimelineMarker>) -> Self {
        self.markers = markers;
        self
    }

    /// Sets the normalized keyboard step delta (defaults to `0.02`).
    pub fn step(mut self, step: f64) -> Self {
        self.step = step.clamp(0.001, 0.5);
        self
    }

    /// Sets an accessible label for screen readers.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Binds a caller-owned [`FocusHandle`].
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }

    /// Registers a callback invoked on pointer click/drag or keyboard seek (`0.0..=1.0`).
    pub fn on_seek(mut self, handler: impl Fn(f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_seek = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked on hover movement (`Some(point)`) or exit (`None`).
    pub fn on_hover(
        mut self,
        handler: impl Fn(Option<TimelineHoverPoint>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_hover = Some(Rc::new(handler));
        self
    }
}

pub(super) fn ratio_from_pos(bounds: Bounds<Pixels>, x: Pixels, rtl: bool) -> (f64, Pixels) {
    let w = f32::from(bounds.size.width).max(1.0);
    let rel_x = (f32::from(x) - f32::from(bounds.origin.x)).clamp(0.0, w);
    let raw = (rel_x / w) as f64;
    let ratio = if rtl { 1.0 - raw } else { raw };
    (ratio.clamp(0.0, 1.0), px(rel_x))
}

#[derive(Default)]
pub(super) struct ScrubberInteraction {
    pub(super) dragging: bool,
    pub(super) hovered: bool,
    pub(super) bounds: Bounds<Pixels>,
}
