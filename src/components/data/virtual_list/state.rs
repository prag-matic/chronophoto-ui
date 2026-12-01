use gpui_kit::base::VirtualListScrollHandle;
use gpui_kit::*;

/// State entity backing [`super::VirtualList`].
///
/// # Examples
///
/// ```rust,no_run
/// use chronophoto_ui::components::data::VirtualListState;
/// use gpui_kit::*;
///
/// fn init_virtual_list(cx: &mut App) -> Entity<VirtualListState> {
///     cx.new(|cx| VirtualListState::new(10_000, cx))
/// }
/// ```
pub struct VirtualListState {
    pub(super) scroll_handle: VirtualListScrollHandle,
    pub(super) item_count: usize,
    pub(super) selected: Option<usize>,
    pub(super) focused_index: Option<usize>,
    pub(super) focus_handle: FocusHandle,
}

impl VirtualListState {
    /// Creates a new [`VirtualListState`] for `item_count` items.
    pub fn new(item_count: usize, cx: &mut Context<Self>) -> Self {
        Self {
            scroll_handle: VirtualListScrollHandle::new(),
            item_count,
            selected: None,
            focused_index: (item_count > 0).then_some(0),
            focus_handle: cx.focus_handle(),
        }
    }

    /// Updates the total item count and clamps selection/focus.
    pub fn set_item_count(&mut self, count: usize, cx: &mut Context<Self>) {
        self.item_count = count;
        if count == 0 {
            self.selected = None;
            self.focused_index = None;
        } else {
            self.selected = self.selected.map(|i| i.min(count - 1));
            self.focused_index = Some(self.focused_index.unwrap_or(0).min(count - 1));
        }
        cx.notify();
    }

    /// Selects `index` and updates the focused row.
    pub fn set_selected(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        self.selected = index.filter(|&i| i < self.item_count);
        if let Some(i) = self.selected {
            self.focused_index = Some(i);
            self.scroll_handle.scroll_to_item(i, ScrollStrategy::Top);
        }
        cx.notify();
    }

    /// Returns the currently selected index, if any.
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// Returns the currently focused index, if any.
    pub fn focused_index(&self) -> Option<usize> {
        self.focused_index
    }

    /// Returns the underlying [`VirtualListScrollHandle`].
    pub fn scroll_handle(&self) -> &VirtualListScrollHandle {
        &self.scroll_handle
    }

    pub(super) fn step_focus(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.item_count == 0 {
            return;
        }
        let cur = self.focused_index.unwrap_or(0) as isize;
        let next = (cur + delta).clamp(0, self.item_count as isize - 1) as usize;
        self.focused_index = Some(next);
        self.scroll_handle.scroll_to_item(next, ScrollStrategy::Top);
        cx.notify();
    }
}

impl Focusable for VirtualListState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for VirtualListState {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}
