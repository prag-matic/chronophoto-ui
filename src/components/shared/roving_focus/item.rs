use gpui_kit::base::StyledExt as _;
use gpui_kit::{
    AnyElement, App, Div, ElementId, FocusHandle, InteractiveElement, Interactivity, IntoElement,
    ParentElement, RenderOnce, SharedString, Stateful, StatefulInteractiveElement, StyleRefinement,
    Styled, Window, div,
};

use super::RovingFocusGroup;

/// Convenience wrapper for participating in a [`RovingFocusGroup`] with an arbitrary element.
///
/// # Examples
///
/// ```rust,no_run
/// use chronophoto_ui::components::shared::RovingFocusItem;
///
/// let _item = RovingFocusItem::new("nav-row-1")
///     .typeahead_label("Catalog")
///     .disabled(false);
/// ```
#[derive(IntoElement)]
pub struct RovingFocusItem {
    id: ElementId,
    base: Stateful<Div>,
    style: StyleRefinement,
    disabled: bool,
    typeahead_label: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    children: Vec<AnyElement>,
}

impl RovingFocusItem {
    /// Creates a new [`RovingFocusItem`] with `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        let id = id.into();
        Self {
            base: div().id(id.clone()),
            id,
            style: StyleRefinement::default(),
            disabled: false,
            typeahead_label: None,
            focus_handle: None,
            children: Vec::new(),
        }
    }

    /// Marks this item as disabled so roving focus skips it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the label matched by typeahead inside [`RovingFocusGroup`].
    pub fn typeahead_label(mut self, label: impl Into<SharedString>) -> Self {
        self.typeahead_label = Some(label.into());
        self
    }

    /// Binds a caller-owned [`FocusHandle`] instead of allocating keyed focus state.
    pub fn track_focus(mut self, focus_handle: &FocusHandle) -> Self {
        self.focus_handle = Some(focus_handle.clone());
        self
    }
}

impl Styled for RovingFocusItem {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for RovingFocusItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl InteractiveElement for RovingFocusItem {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl StatefulInteractiveElement for RovingFocusItem {}

impl RenderOnce for RovingFocusItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (handle, tab_stop) = RovingFocusGroup::register_stateful_item(
            &self.id,
            self.focus_handle.as_ref(),
            self.disabled,
            self.typeahead_label,
            window,
            cx,
        );
        let tab_stop = tab_stop.unwrap_or(true);
        let el = self.base.children(self.children).refine_style(&self.style);
        if !self.disabled || handle.is_focused(window) {
            el.track_focus(&handle.tab_index(0).tab_stop(tab_stop && !self.disabled))
                .into_any_element()
        } else {
            el.into_any_element()
        }
    }
}
