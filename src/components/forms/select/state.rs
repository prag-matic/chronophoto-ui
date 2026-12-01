use std::time::Instant;

use gpui_kit::*;

/// Persistent state for [`super::Select`] managing open state, selection, highlight, and focus
/// restore.
///
/// # Examples
///
/// ```rust,no_run
/// use chronophoto_ui::components::forms::SelectState;
/// use gpui_kit::*;
///
/// fn init_select(cx: &mut App) -> Entity<SelectState<&'static str>> {
///     cx.new(|cx| {
///         let mut state = SelectState::new(cx);
///         state.set_selected(Some("raw"), cx);
///         state
///     })
/// }
/// ```
pub struct SelectState<T: Clone + PartialEq + 'static> {
    pub(super) open: bool,
    pub(super) selected: Option<T>,
    pub(super) highlighted: Option<usize>,
    pub(super) trigger_focus: FocusHandle,
    pub(super) content_focus: FocusHandle,
    pub(super) previous_focus: Option<FocusHandle>,
    pub(super) typeahead: String,
    pub(super) typeahead_at: Option<Instant>,
}

impl<T: Clone + PartialEq + 'static> SelectState<T> {
    /// Creates a new closed [`SelectState`] with dedicated trigger and popup focus handles.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            open: false,
            selected: None,
            highlighted: None,
            trigger_focus: cx.focus_handle(),
            content_focus: cx.focus_handle(),
            previous_focus: None,
            typeahead: String::new(),
            typeahead_at: None,
        }
    }

    /// Returns the currently selected value, if any.
    pub fn selected(&self) -> Option<&T> {
        self.selected.as_ref()
    }

    /// Sets the selected value and notifies listeners.
    pub fn set_selected(&mut self, value: Option<T>, cx: &mut Context<Self>) {
        self.selected = value;
        cx.notify();
    }

    /// Returns whether the dropdown popup is currently open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens or closes the popup, capturing and immediately restoring `previous_focus`.
    pub fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.open == open {
            return;
        }
        self.open = open;
        if open {
            self.previous_focus = window.focused(cx);
            self.content_focus.focus(window, cx);
        } else {
            let prev = self.previous_focus.take();
            prev.as_ref()
                .unwrap_or(&self.trigger_focus)
                .focus(window, cx);
        }
        window.refresh();
        cx.notify();
    }
}
