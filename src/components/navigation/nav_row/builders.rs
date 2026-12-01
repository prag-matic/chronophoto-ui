use std::rc::Rc;

use gpui_kit::assets::IconNamed;
use gpui_kit::base::RoleOverride;
use gpui_kit::*;

use super::GridNavRow;
use crate::components::shared::{ControlSize, NavRowTone};

impl GridNavRow {
    /// Creates a new [`GridNavRow`] with `id`, an [`IconNamed`] icon, and `label`.
    pub fn new(
        id: impl Into<ElementId>,
        icon: impl IconNamed,
        label: impl Into<SharedString>,
    ) -> Self {
        Self::with_icon_path(id, icon.path(), label)
    }

    /// Creates a new [`GridNavRow`] using a raw icon asset path.
    pub fn with_icon_path(
        id: impl Into<ElementId>,
        icon_path: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            control_size: ControlSize::Lg,
            role: RoleOverride::Implicit,
            icon_path: icon_path.into(),
            label: label.into(),
            selected: false,
            trailing_count: None,
            trailing: None,
            tone: NavRowTone::Chrome,
            tooltip: None,
            accessibility_label: None,
            disabled: false,
            focus_ring_enabled: true,
            tab_stop: true,
            focus_handle: None,
            on_click: None,
        }
    }

    /// Overrides the AccessKit role (defaults to `Role::Button`).
    pub fn role(mut self, role: impl Into<RoleOverride>) -> Self {
        self.role = role.into();
        self
    }

    /// Marks the navigation row as active/selected.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Sets an optional right-bordered count cell.
    pub fn trailing_count(mut self, count: Option<usize>) -> Self {
        self.trailing_count = count;
        self
    }

    /// Sets a custom right-aligned trailing element (rendered before any trailing count cell).
    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_any_element());
        self
    }

    /// Sets the surface polarity tone.
    pub fn tone(mut self, tone: NavRowTone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets an optional hover tooltip string.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Sets an explicit accessibility label (defaults to the visible label).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Disables pointer and keyboard activation and applies `disabled_*` palette roles.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets whether this row participates in `Tab` focus traversal (default `true`).
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    /// Binds a caller-owned [`FocusHandle`] instead of allocating keyed focus state.
    pub fn track_focus(mut self, focus_handle: &FocusHandle) -> Self {
        self.focus_handle = Some(focus_handle.clone());
        self
    }

    /// Registers a click callback.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}
