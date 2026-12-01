use gpui_kit::component::input::InputState;
use gpui_kit::*;

/// Persistent state for [`super::Combobox`] owning the embedded `InputState` search field,
/// open state, single/multi selection, highlight index, and `previous_focus` restoration.
///
/// # Examples
///
/// ```rust,no_run
/// use chronophoto_ui::components::forms::ComboboxState;
/// use gpui_kit::*;
///
/// fn init_combobox(window: &mut Window, cx: &mut App) -> Entity<ComboboxState<&'static str>> {
///     cx.new(|cx| ComboboxState::new(window, cx))
/// }
/// ```
pub struct ComboboxState<T: Clone + PartialEq + 'static> {
    pub(super) open: bool,
    pub(super) selected: Vec<T>,
    pub(super) highlighted: Option<usize>,
    pub(super) trigger_focus: FocusHandle,
    pub(super) previous_focus: Option<FocusHandle>,
    pub(super) search: Entity<InputState>,
}

impl<T: Clone + PartialEq + 'static> ComboboxState<T> {
    /// Creates a new closed [`ComboboxState`] with an embedded search `InputState`.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Filter..."));
        Self {
            open: false,
            selected: Vec::new(),
            highlighted: None,
            trigger_focus: cx.focus_handle(),
            previous_focus: None,
            search,
        }
    }

    /// Returns the embedded search `InputState`.
    pub fn search(&self) -> &Entity<InputState> {
        &self.search
    }

    /// Returns the current search query string.
    pub fn query(&self, cx: &App) -> SharedString {
        self.search.read(cx).value()
    }

    /// Returns all currently selected values.
    pub fn selected(&self) -> &[T] {
        &self.selected
    }

    /// Sets the selected values and notifies listeners.
    pub fn set_selected(&mut self, values: Vec<T>, cx: &mut Context<Self>) {
        self.selected = values;
        cx.notify();
    }

    /// Toggles `value` in multi-select mode or replaces selection in single-select mode.
    pub fn toggle(&mut self, value: T, multiple: bool, cx: &mut Context<Self>) {
        if multiple {
            if let Some(pos) = self.selected.iter().position(|v| v == &value) {
                self.selected.remove(pos);
            } else {
                self.selected.push(value);
            }
        } else {
            self.selected = vec![value];
        }
        cx.notify();
    }

    /// Returns whether the combobox popup is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens or closes the popup, focusing the search input on open and restoring `previous_focus`
    /// immediately on close.
    pub fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.open == open {
            return;
        }
        self.open = open;
        if open {
            self.previous_focus = window.focused(cx);
            self.search.read(cx).focus_handle(cx).focus(window, cx);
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
