use std::rc::Rc;

use gpui_kit::*;

use super::{RadioGroup, RadioOption};

impl<T> RadioOption<T> {
    /// Creates a new [`RadioOption`] with `value` and `label`.
    pub fn new(value: T, label: impl Into<SharedString>) -> Self {
        Self {
            value,
            label: label.into(),
            description: None,
            disabled: false,
        }
    }

    /// Sets an optional muted helper description below the label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Disables this individual radio option.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl<T: Clone + PartialEq + 'static> RadioGroup<T> {
    /// Creates a new [`RadioGroup`] with `id` (defaults to `Axis::Vertical`, `wrap = true`).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            axis: Axis::Vertical,
            selected: None,
            options: Vec::new(),
            disabled: false,
            wrap: true,
            focus_ring_enabled: true,
            accessibility_label: None,
            on_change: None,
        }
    }

    /// Sets the layout axis (`Axis::Vertical` or `Axis::Horizontal`).
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// Sets the currently selected option value.
    pub fn value(mut self, value: T) -> Self {
        self.selected = Some(value);
        self
    }

    /// Sets an optional selected option value.
    pub fn selected(mut self, value: Option<T>) -> Self {
        self.selected = value;
        self
    }

    /// Appends a single [`RadioOption`] to the group.
    pub fn option(mut self, option: RadioOption<T>) -> Self {
        self.options.push(option);
        self
    }

    /// Appends multiple [`RadioOption`] items to the group.
    pub fn options(mut self, options: impl IntoIterator<Item = RadioOption<T>>) -> Self {
        self.options.extend(options);
        self
    }

    /// Disables all options in the group.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Controls whether arrow navigation wraps past the first/last enabled option (default `true`).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Sets an accessible label for the radio group container.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Registers a callback invoked when selection changes via click or arrow navigation.
    pub fn on_change(mut self, handler: impl Fn(T, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}
