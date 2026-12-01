use gpui_kit::component::input::InputState;
use gpui_kit::*;

use super::NumberInput;
use crate::components::shared::ControlSize;

impl NumberInput {
    /// Creates a new [`NumberInput`] bound to `state` (defaults to `step = 1.0`, `ControlSize::Md`).
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            control_size: ControlSize::Md,
            state: state.clone(),
            step: 1.0,
            min: None,
            max: None,
            unit: None,
            disabled: false,
            invalid: false,
            focus_ring_enabled: true,
            accessibility_label: None,
            aria_description: None,
        }
    }

    /// Overrides the auto-derived element ID.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the base step increment (default `1.0`, `10x` with `Shift`, `0.1x` with `Alt`).
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// Sets an optional inclusive minimum bound.
    pub fn min(mut self, min: f64) -> Self {
        self.min = Some(min);
        self
    }

    /// Sets an optional inclusive maximum bound.
    pub fn max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self
    }

    /// Sets an optional unit suffix rendered beside the numeric input (e.g. `"ms"`, `"px"`).
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Disables editing and stepping and applies `disabled_*` palette roles.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Highlights the outer border in `danger`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Sets an accessible name (`aria_label`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets an accessible description (`aria_description`).
    pub fn aria_description(mut self, description: impl Into<SharedString>) -> Self {
        self.aria_description = Some(description.into());
        self
    }
}
