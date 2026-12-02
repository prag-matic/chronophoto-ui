//! Item descriptor for [`super::TagGroup`].

use gpui_kit::SharedString;
use gpui_kit::assets::IconNamed;

use crate::components::shared::BadgeTone;

/// Descriptor for an item inside a [`super::TagGroup`].
#[derive(Clone)]
pub struct TagItem {
    pub(crate) label: SharedString,
    pub(crate) tone: BadgeTone,
    pub(crate) icon: Option<SharedString>,
    pub(crate) dot: bool,
    pub(crate) selected: bool,
    pub(crate) removable: bool,
    pub(crate) disabled: bool,
    pub(crate) accessibility_label: Option<SharedString>,
}

impl TagItem {
    /// Creates a new [`TagItem`] with the given label.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            tone: BadgeTone::Neutral,
            icon: None,
            dot: false,
            selected: false,
            removable: false,
            disabled: false,
            accessibility_label: None,
        }
    }

    /// Sets the semantic [`BadgeTone`].
    pub fn tone(mut self, tone: BadgeTone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets an optional leading icon from any [`IconNamed`] value.
    pub fn icon(mut self, icon: impl IconNamed) -> Self {
        self.icon = Some(icon.path());
        self
    }

    /// Shows a leading status dot when `true`.
    pub fn dot(mut self, dot: bool) -> Self {
        self.dot = dot;
        self
    }

    /// Marks this tag as selected.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Marks this tag as removable (`×` button + `Backspace`/`Delete`).
    pub fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    /// Disables interaction for this tag.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets an explicit accessibility label.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

pub(super) fn next_focus_after_remove(total: usize, idx: usize) -> Option<usize> {
    if total <= 1 {
        None
    } else if idx + 1 < total {
        Some(idx)
    } else {
        Some(idx - 1)
    }
}
