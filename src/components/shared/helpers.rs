//! Public event callback aliases and font-resolution helpers for element authors.

use gpui_kit::{App, ClickEvent, MouseDownEvent, SharedString, Window};

use crate::theme::ChronoAppExt;

/// Boxed click callback used by interactive `RenderOnce` components.
pub type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Boxed mouse-down callback used by draggable or custom-pointer components.
pub type MouseDownHandler = Box<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;

/// Boxed double-click callback used by resettable sashes and header controls.
pub type DoubleClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Boxed close callback used by dismissible overlays and modal scrims.
pub type CloseHandler = Box<dyn Fn(&mut Window, &mut App)>;

/// Boxed keyboard resize step callback used by [`crate::components::layout::SplitSash`].
pub type SashStepHandler = Box<dyn Fn(&f32, &mut Window, &mut App)>;

/// Boxed keyboard reset callback used by [`crate::components::layout::SplitSash`].
pub type SashResetHandler = Box<dyn Fn(&(), &mut Window, &mut App)>;

/// Resolves the active monospace font family from [`crate::theme::ChronoTheme`] or
/// `gpui_kit::component::Theme`.
pub fn resolve_mono_font(cx: &App) -> SharedString {
    cx.chrono().resolve_mono_font(cx)
}

/// Resolves the active UI sans-serif font family from [`crate::theme::ChronoTheme`] or
/// `gpui_kit::component::Theme`.
pub fn resolve_sans_font(cx: &App) -> SharedString {
    cx.chrono().resolve_sans_font(cx)
}

#[cfg(any(
    feature = "components-actions",
    feature = "components-navigation",
    feature = "components-layout",
    feature = "components-overlays"
))]
mod focus {
    use gpui_kit::{
        App, Div, ElementId, FocusHandle, Hsla, InteractiveElement, Pixels, Stateful, Styled,
        Window, div, px,
    };

    use crate::palette::ThemePalette;

    #[allow(dead_code)]
    pub(crate) fn is_keyboard_focused(
        focus_handle: &FocusHandle,
        disabled: bool,
        window: &Window,
    ) -> bool {
        !disabled && focus_handle.is_focused(window) && window.last_input_was_keyboard()
    }

    pub(crate) fn resolve_focus_handle(
        id: &ElementId,
        provided: Option<&FocusHandle>,
        window: &mut Window,
        cx: &mut App,
    ) -> FocusHandle {
        provided.cloned().unwrap_or_else(|| {
            window
                .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone()
        })
    }

    #[allow(dead_code)]
    pub(crate) fn apply_interactive_focus<E: InteractiveElement>(
        el: Stateful<E>,
        focus_handle: &FocusHandle,
        tab_stop: bool,
        disabled: bool,
        window: &Window,
    ) -> Stateful<E> {
        if !disabled || focus_handle.is_focused(window) {
            el.track_focus(
                &focus_handle
                    .clone()
                    .tab_index(0)
                    .tab_stop(tab_stop && !disabled),
            )
        } else {
            el
        }
    }

    #[allow(dead_code)]
    pub(crate) fn focus_ring_color(palette: &ThemePalette, on_accent_fill: bool) -> Hsla {
        if on_accent_fill {
            palette.accent_foreground.hsla()
        } else {
            palette.focus_ring.hsla()
        }
    }

    #[allow(dead_code)]
    pub(crate) fn focus_ring_overlay(color: Hsla, radius: Pixels) -> Div {
        div()
            .absolute()
            .inset(px(1.0))
            .rounded(radius)
            .border_1()
            .border_color(color)
    }
}

#[cfg(any(
    feature = "components-actions",
    feature = "components-navigation",
    feature = "components-layout",
    feature = "components-overlays"
))]
pub(crate) use focus::*;
