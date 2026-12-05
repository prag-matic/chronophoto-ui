//! Binary toggle button (`ToggleButton`) wrapping `gpui_kit::base::Toggle` with
//! `ChronoTheme` tokens, `ControlSized` density, and `-2px` outer focus halo.

use std::rc::Rc;

use gpui_kit::assets::IconNamed;
use gpui_kit::base::{Disableable, FocusableExt, StyledExt as _, Toggle};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::components::shared::{
    ControlSize, ControlSized, FocusRing, GridTone, GridTooltipExt as _, resolve_focus_handle,
    resolve_mono_font,
};
use crate::motion::{blend_hsla, chrono_spring, chrono_transition};
use crate::theme::ChronoAppExt;

type ToggleChangeHandler = Rc<dyn Fn(bool, &ClickEvent, &mut Window, &mut App)>;

/// Standalone `1px`-bordered binary toggle button (`Role::Button` + `aria_toggled`).
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::actions::ToggleButton;
///
/// let btn = ToggleButton::new("grid-toggle")
///     .icon(IconName::LayoutGrid)
///     .label("Grid")
///     .control_size(ControlSize::Sm)
///     .pressed(true);
/// assert!(btn.is_pressed());
/// ```
#[derive(IntoElement)]
pub struct ToggleButton {
    id: ElementId,
    style: StyleRefinement,
    control_size: ControlSize,
    pressed: bool,
    disabled: bool,
    focus_ring_enabled: bool,
    tab_stop: bool,
    focus_handle: Option<FocusHandle>,
    tone: GridTone,
    icon: Option<SharedString>,
    label: Option<SharedString>,
    tooltip: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    on_change: Option<ToggleChangeHandler>,
}

impl ToggleButton {
    /// Creates a new [`ToggleButton`] with the given element `id` (defaults to [`ControlSize::Md`]).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            control_size: ControlSize::Md,
            pressed: false,
            disabled: false,
            focus_ring_enabled: true,
            tab_stop: true,
            focus_handle: None,
            tone: GridTone::default(),
            icon: None,
            label: None,
            tooltip: None,
            accessibility_label: None,
            on_change: None,
        }
    }

    /// Sets the controlled pressed state (`aria_toggled`).
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    /// Returns whether the toggle button is currently pressed.
    pub fn is_pressed(&self) -> bool {
        self.pressed
    }

    /// Sets the button icon from any [`IconNamed`] value.
    pub fn icon(mut self, icon: impl IconNamed) -> Self {
        self.icon = Some(icon.path());
        self
    }

    /// Sets an optional icon from any [`IconNamed`] value.
    pub fn maybe_icon(mut self, icon: Option<impl IconNamed>) -> Self {
        self.icon = icon.map(|i| i.path());
        self
    }

    /// Sets the button icon from a raw asset path.
    pub fn icon_path(mut self, path: impl Into<SharedString>) -> Self {
        self.icon = Some(path.into());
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

    /// Sets an explicit accessibility label.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Registers a callback invoked with the requested next pressed state.
    pub fn on_change(
        mut self,
        handler: impl Fn(bool, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for ToggleButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for ToggleButton {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl FocusableExt for ToggleButton {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl ControlSized for ToggleButton {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

impl RenderOnce for ToggleButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let is_focused = !self.disabled && focus_handle.is_focused(window);

        let (micro_ms, state_ms) = {
            let m = cx.chrono().tokens.motion;
            (m.micro_ms, m.state_ms)
        };
        let target = if self.pressed { 1.0 } else { 0.0 };
        let t_press = chrono_transition((self.id.clone(), "press"), target, micro_ms, window, cx);
        let bar_w = chrono_spring((self.id.clone(), "bar"), target, state_ms, window, cx);

        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let height = self.control_size.scaled_height(chrono);
        let h_pad = self.control_size.horizontal_padding(&chrono.tokens);
        let icon_size = chrono.typography.scale(self.control_size.icon_size());
        let radius = chrono.tokens.radii.control;
        let accent_col = palette.accent.hsla();
        let (_, _, _, hover_bg, hover_fg, hover_border, active_bg) =
            super::toggle_colors(palette, self.tone, self.pressed, self.disabled);
        let (rest_bg, rest_fg, border_col) = if self.disabled {
            (
                palette.disabled_bg.hsla(),
                palette.disabled_text.hsla(),
                palette.disabled_border.hsla(),
            )
        } else {
            let (off_bg, off_fg, off_br, _, _, _, _) =
                super::toggle_colors(palette, self.tone, false, false);
            let (on_bg, on_fg, on_br, _, _, _, _) =
                super::toggle_colors(palette, self.tone, true, false);
            (
                blend_hsla(off_bg, on_bg, t_press),
                blend_hsla(off_fg, on_fg, t_press),
                blend_hsla(off_br, on_br, t_press),
            )
        };
        let focus_id: ElementId = (self.id.clone(), "focus").into();
        let toggle = Toggle::new(self.id.clone())
            .pressed(self.pressed)
            .disabled(self.disabled)
            .tab_stop(self.tab_stop)
            .track_focus(&focus_handle)
            .when_some(
                self.accessibility_label.or_else(|| self.label.clone()),
                |el, lbl| el.accessibility_label(lbl),
            )
            .when_some(self.on_change, |el, cb| {
                el.on_change(move |next, ev, w, cx| cb(next, ev, w, cx))
            })
            .h(height)
            .min_w(height)
            .px(h_pad)
            .gap(chrono.tokens.spacing.xs)
            .rounded(radius)
            .border_1()
            .border_color(border_col)
            .bg(rest_bg)
            .text_color(rest_fg)
            .font_family(resolve_mono_font(cx))
            .text_size(
                chrono
                    .typography
                    .scale_token(chrono.tokens.typography.micro),
            )
            .font_weight(FontWeight::SEMIBOLD)
            .when(!self.disabled, |el| {
                el.cursor_pointer()
                    .hover(move |s| {
                        s.bg(hover_bg)
                            .text_color(hover_fg)
                            .border_color(hover_border)
                    })
                    .active(move |s| s.bg(active_bg))
            })
            .when_some(self.tooltip, |el, tip| el.grid_tooltip(tip))
            .when_some(self.icon, |el, path| {
                el.child(Icon::default().path(path).size(icon_size).flex_shrink_0())
            })
            .when_some(self.label, |el, text| el.child(text));

        toggle
            .relative()
            .when(!self.disabled && bar_w > 0.01, |el| {
                el.child(
                    div()
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .h(px(2.0))
                        .w(relative(bar_w))
                        .bg(accent_col),
                )
            })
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
