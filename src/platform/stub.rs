//! Safe opaque stub backend used on non-Windows targets or when `mica` is disabled.

use gpui_kit::{Window, WindowAppearance, WindowBackgroundAppearance};

use super::probe::{MicaFallbackReason, parse_apps_use_light_theme};
use crate::palette::{PaletteTone, ThemeBackdrop, ThemePalette};

pub(super) struct ListenerInner;

impl ListenerInner {
    pub(super) fn shutdown(self) {}
}

pub(super) fn win32_hwnd(_window: &Window) -> Option<isize> {
    None
}

pub(super) fn initial_os_appearance() -> WindowAppearance {
    parse_apps_use_light_theme(None)
}

pub(super) fn mica_availability() -> Result<(), MicaFallbackReason> {
    Err(MicaFallbackReason::UnsupportedOs)
}

pub(super) fn high_contrast_palette() -> Option<ThemePalette> {
    None
}

pub(super) fn apply_window_backdrop(
    window: &Window,
    backdrop: ThemeBackdrop,
    _tone: PaletteTone,
) -> Result<(), String> {
    window.set_background_appearance(WindowBackgroundAppearance::Opaque);
    match backdrop {
        ThemeBackdrop::Opaque => Ok(()),
        ThemeBackdrop::Mica | ThemeBackdrop::MicaAlt => {
            Err("Mica backdrop is unavailable without Windows mica support".to_string())
        }
    }
}

pub(super) fn assert_window_dark_mode(_window: &Window, _is_dark: bool) {}

pub(super) fn spawn_mica_preference_listener<F>(_on_change: F) -> Option<ListenerInner>
where
    F: Fn() + Send + 'static,
{
    None
}
