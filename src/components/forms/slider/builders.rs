use std::rc::Rc;

use gpui_kit::*;

use super::{Slider, SliderState, SliderValue};
use crate::components::shared::ControlSize;

impl Slider {
    /// Creates a new [`Slider`] bound to `state` (defaults to `ControlSize::Md = 28px`).
    pub fn new(state: &Entity<SliderState>) -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            control_size: ControlSize::Md,
            state: state.clone(),
            label: None,
            default_value: None,
            format_value: None,
            disabled: false,
            focus_ring_enabled: true,
            accessibility_label: None,
            focus_handle: None,
        }
    }

    /// Overrides the auto-derived element ID.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets an embedded label rendered at the leading edge of the fader housing.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the value restored on `double-click`.
    pub fn default_value(mut self, value: impl Into<SliderValue>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Overrides the `[ value ]` readout formatter.
    pub fn format_value(mut self, f: impl Fn(&SliderValue) -> SharedString + 'static) -> Self {
        self.format_value = Some(Rc::new(f));
        self
    }

    /// Disables pointer and keyboard interaction and applies `disabled_*` palette roles.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets an explicit accessibility label (defaults to `label`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Binds a caller-owned [`FocusHandle`] instead of allocating keyed focus state.
    pub fn track_focus(mut self, focus_handle: &FocusHandle) -> Self {
        self.focus_handle = Some(focus_handle.clone());
        self
    }
}

pub(super) fn handle_modifier_step(
    state: &Entity<SliderState>,
    ev: &KeyDownEvent,
    rtl: bool,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let mult = if ev.keystroke.modifiers.shift {
        10.0
    } else if ev.keystroke.modifiers.alt {
        0.1
    } else {
        return false;
    };
    let dir = match ev.keystroke.key.as_str() {
        "left" | "down" => Some(if rtl && ev.keystroke.key == "left" {
            1.0
        } else {
            -1.0
        }),
        "right" | "up" => Some(if rtl && ev.keystroke.key == "right" {
            -1.0
        } else {
            1.0
        }),
        _ => None,
    };
    let Some(d) = dir else {
        return false;
    };
    state.update(cx, |s, cx| {
        let delta = s.accessibility_step() * mult * d;
        if mult < 1.0 {
            let (min, max) = (s.min_value(), s.max_value());
            let next = match s.value() {
                SliderValue::Single(v) => SliderValue::Single((v + delta).clamp(min, max)),
                SliderValue::Range(a, b) => SliderValue::Range(a, (b + delta).clamp(a, max)),
            };
            s.set_value(next, window, cx);
        } else {
            s.step_thumb(false, delta, window, cx);
        }
    });
    true
}
