use std::rc::Rc;

use gpui_kit::base::{Disableable, FocusableExt};
use gpui_kit::*;

use super::{Select, SelectState};
use crate::components::forms::select_option::SelectOption;
use crate::components::shared::{ControlSize, ControlSized};

impl<T: Clone + PartialEq + 'static> Select<T> {
    /// Creates a new [`Select`] bound to `state`.
    pub fn new(state: &Entity<SelectState<T>>) -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            control_size: ControlSize::Md,
            state: state.clone(),
            options: Vec::new(),
            placeholder: "Select...".into(),
            clearable: false,
            disabled: false,
            invalid: false,
            focus_ring_enabled: true,
            accessibility_label: None,
            aria_description: None,
            on_change: None,
        }
    }

    /// Overrides the auto-derived element ID.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Appends a single [`SelectOption`].
    pub fn option(mut self, option: SelectOption<T>) -> Self {
        self.options.push(option);
        self
    }

    /// Appends multiple [`SelectOption`] items.
    pub fn options(mut self, options: impl IntoIterator<Item = SelectOption<T>>) -> Self {
        self.options.extend(options);
        self
    }

    /// Sets the placeholder text shown when no option is selected.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// Enables an inline clear (`X`) button when a value is selected.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Disables the select trigger and popup.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Highlights the trigger border in `danger`.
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

    /// Registers a callback invoked when selection changes or is cleared.
    pub fn on_change(
        mut self,
        handler: impl Fn(Option<T>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl<T: Clone + PartialEq + 'static> Styled for Select<T> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl<T: Clone + PartialEq + 'static> Disableable for Select<T> {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl<T: Clone + PartialEq + 'static> FocusableExt for Select<T> {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl<T: Clone + PartialEq + 'static> ControlSized for Select<T> {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}
