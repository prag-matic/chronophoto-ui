use std::rc::Rc;

use gpui_kit::assets::IconNamed;
use gpui_kit::*;

use super::GridCellButton;
use crate::components::shared::{CellBorder, GridTone};

impl GridCellButton {
    /// Creates a new [`GridCellButton`] with the given element `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            icon_path: None,
            label: None,
            tooltip: None,
            accessibility_label: None,
            tone: GridTone::Chrome,
            rest_bg_override: None,
            rest_fg_override: None,
            hover_bg_override: None,
            hover_fg_override: None,
            border: CellBorder::None,
            h_pad_override: None,
            icon_size_override: None,
            compact: false,
            disabled: false,
            focus_ring_enabled: true,
            suppress_focus_ring: false,
            aria_selected: None,
            tab_stop: true,
            focus_handle: None,
            on_click: None,
        }
    }

    /// Sets the button icon from any [`IconNamed`] value.
    pub fn icon(mut self, icon: impl IconNamed) -> Self {
        self.icon_path = Some(icon.path());
        self
    }

    /// Sets an optional icon from any [`IconNamed`] value.
    pub fn maybe_icon(mut self, icon: Option<impl IconNamed>) -> Self {
        self.icon_path = icon.map(IconNamed::path);
        self
    }

    /// Sets the button icon from a raw asset path.
    pub fn icon_path(mut self, path: impl Into<SharedString>) -> Self {
        self.icon_path = Some(path.into());
        self
    }

    /// Sets the button label text.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets an optional button label text.
    pub fn maybe_label(mut self, label: Option<impl Into<SharedString>>) -> Self {
        self.label = label.map(Into::into);
        self
    }

    /// Sets a hover tooltip string.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Sets an optional hover tooltip string.
    pub fn maybe_tooltip(mut self, tooltip: Option<impl Into<SharedString>>) -> Self {
        self.tooltip = tooltip.map(Into::into);
        self
    }

    /// Sets the surface polarity and emphasis tone.
    pub fn tone(mut self, tone: GridTone) -> Self {
        self.tone = tone;
        self
    }

    /// Returns the configured [`GridTone`].
    pub const fn active_tone(&self) -> GridTone {
        self.tone
    }

    /// Overrides the resting background fill color.
    pub fn rest_bg(mut self, bg: Hsla) -> Self {
        self.rest_bg_override = Some(bg);
        self
    }

    /// Overrides the resting foreground text and icon color.
    pub fn rest_fg(mut self, fg: Hsla) -> Self {
        self.rest_fg_override = Some(fg);
        self
    }

    /// Overrides the hovered background fill color.
    pub fn hover_bg(mut self, bg: Hsla) -> Self {
        self.hover_bg_override = Some(bg);
        self
    }

    /// Overrides the hovered foreground text and icon color.
    pub fn hover_fg(mut self, fg: Hsla) -> Self {
        self.hover_fg_override = Some(fg);
        self
    }

    #[cfg_attr(not(feature = "components-indicators"), allow(dead_code))]
    pub(crate) fn with_fallback_surface(
        mut self,
        rest_bg: Hsla,
        rest_fg: Hsla,
        hover_bg: Hsla,
        hover_fg: Hsla,
    ) -> Self {
        self.rest_bg_override.get_or_insert(rest_bg);
        self.rest_fg_override.get_or_insert(rest_fg);
        self.hover_bg_override.get_or_insert(hover_bg);
        self.hover_fg_override.get_or_insert(hover_fg);
        self
    }

    /// Sets which vertical `1px` logical cell dividers to render.
    pub fn border(mut self, border: CellBorder) -> Self {
        self.border = border;
        self
    }

    /// Enables tighter horizontal padding (`spacing.sm` instead of `spacing.md`).
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Disables pointer and keyboard activation and applies `disabled_*` palette roles.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets whether this button participates in `Tab` focus traversal (default `true`).
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    /// Binds a caller-owned [`FocusHandle`] instead of allocating keyed focus state.
    pub fn track_focus(mut self, focus_handle: &FocusHandle) -> Self {
        self.focus_handle = Some(focus_handle.clone());
        self
    }

    /// Sets an explicit accessibility label (defaults to the visible label or tooltip).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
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

    pub(crate) fn suppress_focus_ring(mut self, suppress: bool) -> Self {
        self.suppress_focus_ring = suppress;
        self
    }

    pub(crate) fn padding_override(mut self, h_pad: Pixels, icon_size: Pixels) -> Self {
        self.h_pad_override = Some(h_pad);
        self.icon_size_override = Some(icon_size);
        self
    }

    pub(crate) fn aria_selected_state(mut self, selected: Option<bool>) -> Self {
        self.aria_selected = selected;
        self
    }
}
