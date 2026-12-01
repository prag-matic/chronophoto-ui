use std::rc::Rc;

use gpui_kit::base::{Disableable, FocusableExt};
use gpui_kit::*;

use super::{Combobox, ComboboxChangeHandler, ComboboxState};
use crate::components::forms::select_option::{SelectOption, step_enabled_index};
use crate::components::shared::{ControlSize, ControlSized};

impl<T: Clone + PartialEq + 'static> Combobox<T> {
    /// Creates a new [`Combobox`] bound to `state`.
    pub fn new(state: &Entity<ComboboxState<T>>) -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            control_size: ControlSize::Md,
            state: state.clone(),
            options: Vec::new(),
            multiple: false,
            filter: None,
            placeholder: "Choose...".into(),
            empty_label: "No matching options".into(),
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

    /// Enables multi-selection (`multiple(true)`) with badge count and multi-checkmarks.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Sets a custom filter predicate (defaults to case-insensitive substring match).
    pub fn filter(mut self, f: impl Fn(&SelectOption<T>, &str) -> bool + 'static) -> Self {
        self.filter = Some(Rc::new(f));
        self
    }

    /// Sets placeholder text when nothing is selected.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// Sets the empty-state message shown when the search filter matches zero options.
    pub fn empty_label(mut self, text: impl Into<SharedString>) -> Self {
        self.empty_label = text.into();
        self
    }

    /// Disables the combobox trigger and popup.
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

    /// Registers a callback invoked with the updated slice of selected values.
    pub fn on_change(mut self, handler: impl Fn(&[T], &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl<T: Clone + PartialEq + 'static> Styled for Combobox<T> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl<T: Clone + PartialEq + 'static> Disableable for Combobox<T> {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl<T: Clone + PartialEq + 'static> FocusableExt for Combobox<T> {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl<T: Clone + PartialEq + 'static> ControlSized for Combobox<T> {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

pub(super) fn handle_combobox_key<T: Clone + PartialEq + 'static>(
    st: &Entity<ComboboxState<T>>,
    ev: &KeyDownEvent,
    (flags, vals): (&[bool], &[T]),
    mult: bool,
    cb: Option<&ComboboxChangeHandler<T>>,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    match ev.keystroke.key.as_str() {
        "down" | "up" => {
            let forward = ev.keystroke.key == "down";
            st.update(cx, |s, cx| {
                s.highlighted = step_enabled_index(flags, s.highlighted, forward);
                cx.notify();
            });
            true
        }
        "enter" => {
            let idx = st.read(cx).highlighted;
            if let Some(i) = idx.filter(|&i| i < flags.len() && !flags[i]) {
                let v = vals[i].clone();
                let next = st.update(cx, |s, cx| {
                    s.toggle(v, mult, cx);
                    if !mult {
                        s.set_open(false, window, cx);
                    }
                    s.selected.clone()
                });
                if let Some(f) = cb {
                    f(&next, window, cx);
                }
                true
            } else {
                false
            }
        }
        _ => false,
    }
}
