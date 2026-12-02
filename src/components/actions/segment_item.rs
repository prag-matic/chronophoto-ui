//! Item descriptor and selection mode types for [`super::SegmentedControl`].

use std::collections::BTreeSet;

use gpui_kit::SharedString;
use gpui_kit::assets::IconNamed;

/// Selection mode for [`super::SegmentedControl`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SegmentedSelectionMode {
    /// At most one segment is selected at a time.
    #[default]
    Single,
    /// Any number of segments can be toggled independently.
    Multiple,
}

/// Descriptor for a single segment in a [`super::SegmentedControl`].
#[derive(Clone)]
pub struct SegmentItem {
    pub(crate) label: SharedString,
    pub(crate) icon: Option<SharedString>,
    pub(crate) disabled: bool,
    pub(crate) tooltip: Option<SharedString>,
    pub(crate) accessibility_label: Option<SharedString>,
}

impl SegmentItem {
    /// Creates a new segment item with a stable key and visible label.
    pub fn new(_key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            disabled: false,
            tooltip: None,
            accessibility_label: None,
        }
    }

    /// Sets an icon from any [`IconNamed`] value.
    pub fn icon(mut self, icon: impl IconNamed) -> Self {
        self.icon = Some(icon.path());
        self
    }

    /// Disables this individual segment.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets a hover tooltip string.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Sets an explicit accessibility label.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

pub(super) fn next_selection(
    mode: SegmentedSelectionMode,
    current: &BTreeSet<usize>,
    idx: usize,
) -> Vec<usize> {
    let mut next = current.clone();
    match mode {
        SegmentedSelectionMode::Single => {
            next.clear();
            next.insert(idx);
        }
        SegmentedSelectionMode::Multiple => {
            if !next.insert(idx) {
                next.remove(&idx);
            }
        }
    }
    next.into_iter().collect()
}
