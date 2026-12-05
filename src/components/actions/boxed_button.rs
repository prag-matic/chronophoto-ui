//! Standalone `1px`-bordered cell button with `ControlSized` density and `-2px` outer focus halo.

use gpui_kit::assets::IconNamed;
use gpui_kit::base::{Disableable, FocusableExt, Selectable, StyledExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::cell_button::GridCellButton;
use crate::components::shared::{
    ControlSize, ControlSized, FocusRing, GridTone, resolve_focus_handle,
};
use crate::motion::{blend_hsla, use_detent_state};
use crate::theme::ChronoAppExt;

/// Standalone `1px`-bordered button component (`Sm 24px / Md 28px / Lg 34px`) with `-2px`
/// outer keyboard focus halo and `disabled_*` palette treatment.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::actions::GridBoxedButton;
///
/// let btn = GridBoxedButton::new("add-btn")
///     .icon(IconName::Plus)
///     .label("Add")
///     .control_size(ControlSize::Sm)
///     .selected(true);
/// assert!(btn.is_selected());
/// ```
#[derive(IntoElement)]
pub struct GridBoxedButton {
    id: ElementId,
    style: StyleRefinement,
    control_size: ControlSize,
    disabled: bool,
    selected: bool,
    focus_ring_enabled: bool,
    focus_handle: Option<FocusHandle>,
    inner: GridCellButton,
}

impl GridBoxedButton {
    /// Creates a new [`GridBoxedButton`] with the given element `id` (defaults to [`ControlSize::Md`]).
    pub fn new(id: impl Into<ElementId>) -> Self {
        let id = id.into();
        Self {
            id: id.clone(),
            style: StyleRefinement::default(),
            control_size: ControlSize::Md,
            disabled: false,
            selected: false,
            focus_ring_enabled: true,
            focus_handle: None,
            inner: GridCellButton::new(id),
        }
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

    /// Sets an optional hover tooltip string.
    pub fn maybe_tooltip(mut self, tooltip: Option<impl Into<SharedString>>) -> Self {
        self.inner = self.inner.maybe_tooltip(tooltip);
        self
    }

    /// Sets the surface polarity and emphasis tone.
    pub fn tone(mut self, tone: GridTone) -> Self {
        self.inner = self.inner.tone(tone);
        self
    }

    /// Disables pointer and keyboard activation and applies `disabled_*` palette roles.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self.inner = self.inner.disabled(disabled);
        self
    }

    /// Marks the button as selected or open (e.g. when driving a popover or menu).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Sets whether this button participates in `Tab` focus traversal (default `true`).
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.inner = self.inner.tab_stop(tab_stop);
        self
    }

    /// Binds a caller-owned [`FocusHandle`] instead of allocating keyed focus state.
    pub fn track_focus(mut self, focus_handle: &FocusHandle) -> Self {
        self.focus_handle = Some(focus_handle.clone());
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

impl GridBoxedButton {
    #[cfg(feature = "components-menus")]
    pub(crate) fn element_id(&self) -> ElementId {
        self.id.clone()
    }
}

impl Styled for GridBoxedButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for GridBoxedButton {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self.inner = self.inner.disabled(disabled);
        self
    }
}

impl Selectable for GridBoxedButton {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl FocusableExt for GridBoxedButton {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl ControlSized for GridBoxedButton {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

impl RenderOnce for GridBoxedButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let is_focused = !self.disabled && focus_handle.is_focused(window);

        let detent_ms = cx.chrono().tokens.motion.detent_flash_ms;
        let detent_flash = if self.disabled {
            0.0
        } else {
            use_detent_state(&self.id, "detent", detent_ms, window, cx)
                .read(cx)
                .intensity(cx)
        };
        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let height = self.control_size.scaled_height(chrono);
        let h_pad = self.control_size.horizontal_padding(&chrono.tokens);
        let icon_size = self.control_size.icon_size();
        let radius = chrono.tokens.radii.control;
        let tone = self.inner.active_tone();
        let base_border = if self.disabled {
            palette.disabled_border.hsla()
        } else if self.selected && tone != GridTone::Primary {
            palette.accent.hsla()
        } else {
            tone.border_color(palette)
        };
        let detent_col = if tone == GridTone::Primary {
            palette.accent_foreground.hsla()
        } else {
            palette.accent.hsla()
        };
        let border_col = blend_hsla(base_border, detent_col, detent_flash);
        let focus_id: ElementId = (self.id.clone(), "focus").into();

        let mut inner = self
            .inner
            .track_focus(&focus_handle)
            .suppress_focus_ring(true)
            .padding_override(h_pad, icon_size)
            .aria_selected_state(Some(self.selected))
            .rounded(radius)
            .border_1()
            .border_color(border_col);

        if self.selected && !self.disabled {
            inner = if tone == GridTone::Primary {
                inner
                    .rest_bg(palette.accent_active.hsla())
                    .hover_bg(palette.accent_hover.hsla())
                    .hover_fg(palette.accent_foreground.hsla())
            } else {
                inner
                    .rest_bg(palette.surface_selected.hsla())
                    .rest_fg(palette.accent.hsla())
                    .hover_bg(palette.surface_selected.hsla())
                    .hover_fg(palette.accent.hsla())
            };
        }

        div()
            .relative()
            .h(height)
            .min_w_0()
            .child(inner)
            .when(!self.disabled, |el| {
                el.child(
                    FocusRing::outer_halo()
                        .id(focus_id)
                        .focused(is_focused)
                        .focus_ring(self.focus_ring_enabled)
                        .radius(radius),
                )
            })
            .refine_style(&self.style)
    }
}
