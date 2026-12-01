//! Public event callback aliases and font-resolution helpers for element authors.

use std::rc::Rc;

use gpui_kit::base::{Scrollbar, ScrollbarHandle, ScrollbarMode};
use gpui_kit::{App, Axis, ClickEvent, MouseDownEvent, SharedString, Window, px};

use crate::theme::ChronoAppExt;

/// Reference-counted click callback used by interactive `RenderOnce` components.
pub type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Reference-counted mouse-down callback used by draggable or custom-pointer components.
pub type MouseDownHandler = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;

/// Reference-counted double-click callback used by resettable sashes and header controls.
pub type DoubleClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Reference-counted close or reset callback used by dismissible overlays and resettable controls.
pub type CloseHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Reference-counted keyboard resize step callback used by [`crate::components::layout::SplitSash`].
pub type SashStepHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;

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

/// Renders a `0px` square-thumb `gpui_base::Scrollbar` synced to `ChronoTheme`.
#[allow(dead_code)]
pub(crate) fn chrono_scrollbar<H: ScrollbarHandle + Clone>(
    handle: &H,
    axis: Axis,
    mode: ScrollbarMode,
    cx: &App,
) -> Scrollbar {
    let palette = cx.chrono().palette;
    let bar = match axis {
        Axis::Vertical => Scrollbar::vertical(handle),
        Axis::Horizontal => Scrollbar::horizontal(handle),
    };
    bar.mode(mode).styles(move |s| {
        s.track(|t| t.bg(palette.chrome_bg.hsla().opacity(0.35)))
            .thumb(|t| {
                t.bg(palette.chrome_border.hsla())
                    .radius(px(0.0))
                    .width(px(6.0))
            })
            .thumb_hover(|t| t.bg(palette.accent.hsla()).radius(px(0.0)).width(px(8.0)))
            .thumb_active(|t| t.bg(palette.accent.hsla()).radius(px(0.0)).width(px(8.0)))
    })
}
