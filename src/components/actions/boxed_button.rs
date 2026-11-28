//! Standalone `1px`-bordered cell button with explicit height.

use gpui_kit::assets::IconNamed;
use gpui_kit::*;

use super::cell_button::GridCellButton;
use crate::components::shared::GridTone;
use crate::theme::ChronoAppExt;

/// Standalone `1px`-bordered cell button with explicit `height` (for inline/empty-state CTAs).
#[derive(IntoElement)]
pub struct GridBoxedButton {
    height: Option<Pixels>,
    disabled: bool,
    inner: GridCellButton,
}

impl GridBoxedButton {
    /// Creates a new [`GridBoxedButton`] with the given element `id` (defaults to scaled
    /// `section_header_height`).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            height: None,
            disabled: false,
            inner: GridCellButton::new(id),
        }
    }

    /// Sets the explicit outer height of the boxed button.
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = Some(height);
        self
    }

    /// Sets the button icon from any [`IconNamed`] value.
    pub fn icon(mut self, icon: impl IconNamed) -> Self {
        self.inner = self.inner.icon(icon);
        self
    }

    /// Sets an optional icon from any [`IconNamed`] value.
    pub fn maybe_icon(mut self, icon: Option<impl IconNamed>) -> Self {
        self.inner = self.inner.maybe_icon(icon);
        self
    }

    /// Sets the button icon from a raw asset path.
    pub fn icon_path(mut self, path: impl Into<SharedString>) -> Self {
        self.inner = self.inner.icon_path(path);
        self
    }

    /// Sets the button label text.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.inner = self.inner.label(label);
        self
    }

    /// Sets an optional button label text.
    pub fn maybe_label(mut self, label: Option<impl Into<SharedString>>) -> Self {
        self.inner = self.inner.maybe_label(label);
        self
    }

    /// Sets a hover tooltip string.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.inner = self.inner.tooltip(tooltip);
        self
    }

    /// Sets the surface polarity and emphasis tone.
    pub fn tone(mut self, tone: GridTone) -> Self {
        self.inner = self.inner.tone(tone);
        self
    }

    /// Enables tighter horizontal padding.
    pub fn compact(mut self, compact: bool) -> Self {
        self.inner = self.inner.compact(compact);
        self
    }

    /// Disables pointer and keyboard activation and dims the control.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self.inner = self.inner.disabled(disabled);
        self
    }

    /// Sets whether this button participates in `Tab` focus traversal (default `true`).
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.inner = self.inner.tab_stop(tab_stop);
        self
    }

    /// Binds a caller-owned [`FocusHandle`] instead of allocating keyed focus state.
    pub fn track_focus(mut self, focus_handle: &FocusHandle) -> Self {
        self.inner = self.inner.track_focus(focus_handle);
        self
    }

    /// Sets an explicit accessibility label.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.inner = self.inner.accessibility_label(label);
        self
    }

    /// Registers a click callback.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.inner = self.inner.on_click(handler);
        self
    }
}

impl RenderOnce for GridBoxedButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let height = self.height.unwrap_or_else(|| {
            chrono
                .typography
                .scale(chrono.tokens.chrome.section_header_height)
        });
        let border_col = if self.disabled {
            self.inner.active_tone().border_color(palette).opacity(0.6)
        } else {
            self.inner.active_tone().border_color(palette)
        };
        let radius = chrono.tokens.radii.control;
        div()
            .h(height)
            .min_w_0()
            .rounded(radius)
            .overflow_hidden()
            .border_1()
            .border_color(border_col)
            .child(self.inner.ring_radius(radius))
    }
}
