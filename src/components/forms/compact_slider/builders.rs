use std::rc::Rc;

use gpui_kit::*;

use super::CompactSlider;

impl CompactSlider {
    /// Creates a new [`CompactSlider`] with `id` and default `0.0..=1.0` range.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            min: 0.0,
            max: 1.0,
            value: 0.0,
            step: 0.05,
            default_value: None,
            threshold: None,
            disabled: false,
            focus_ring_enabled: true,
            accessibility_label: None,
            focus_handle: None,
            on_change: None,
        }
    }

    /// Sets the minimum bound (defaults to `0.0`).
    pub fn min(mut self, min: f64) -> Self {
        self.min = min;
        self
    }

    /// Sets the maximum bound (defaults to `1.0`).
    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    /// Sets the current value (clamped to `min..=max`).
    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    /// Sets the keyboard/wheel step size (defaults to `0.05`).
    pub fn step(mut self, step: f64) -> Self {
        self.step = step.max(0.001);
        self
    }

    /// Sets the value restored on double-click.
    pub fn default_value(mut self, value: f64) -> Self {
        self.default_value = Some(value);
        self
    }

    /// Highlights values above `threshold` (e.g., `> 100%` audio boost) with `warning` color.
    pub fn threshold(mut self, threshold: f64) -> Self {
        self.threshold = Some(threshold);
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

    /// Registers a callback invoked when the value changes via pointer, wheel, or keyboard.
    pub fn on_change(mut self, handler: impl Fn(f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}
