//! Multi-window backdrop synchronization and Mica preference listener coordination.

use gpui_kit::{App, Subscription, Window, WindowAppearance};

use super::imp;
use super::probe::MicaFallbackReason;
use crate::palette::{PaletteTone, RgbaHex, ThemeBackdrop, ThemeBadge, ThemeCatalog, ThemePalette};
use crate::theme::apply_palette;

/// RAII handle for a background Mica preference listener thread.
///
/// Dropping this handle posts `WM_QUIT` to the listener thread and waits for it
/// to exit. Call [`MicaPreferenceHandle::detach`] to keep the listener running
/// for the lifetime of the process.
pub struct MicaPreferenceHandle {
    inner: Option<imp::ListenerInner>,
}

impl MicaPreferenceHandle {
    /// Detaches the listener so it continues running for the lifetime of the process.
    pub fn detach(mut self) {
        self.inner = None;
    }
}

impl Drop for MicaPreferenceHandle {
    fn drop(&mut self) {
        if let Some(inner) = self.inner.take() {
            inner.shutdown();
        }
    }
}

/// Queries the initial OS appearance before any GPUI window is open so `Mica (System)`
/// opens on frame 1 with the correct Dark/Light polarity.
pub fn initial_os_appearance() -> WindowAppearance {
    imp::initial_os_appearance()
}

/// Checks whether native Windows 11 Mica translucency is currently available.
pub fn mica_availability() -> Result<(), MicaFallbackReason> {
    imp::mica_availability()
}

/// Synthesizes a live [`ThemePalette`] from Win32 `GetSysColor` when OS High Contrast
/// (`HCF_HIGHCONTRASTON`) is active, or returns `None` otherwise.
pub fn high_contrast_palette() -> Option<ThemePalette> {
    imp::high_contrast_palette()
}

/// Applies the requested window backdrop (`Opaque`, `Mica`, or `MicaAlt`) and
/// immersive dark-mode polarity to a GPUI window.
pub fn apply_window_backdrop(
    window: &Window,
    backdrop: ThemeBackdrop,
    tone: PaletteTone,
) -> Result<(), String> {
    imp::apply_window_backdrop(window, backdrop, tone)
}

/// Re-asserts Win32 `DWMWA_USE_IMMERSIVE_DARK_MODE` on a GPUI window.
///
/// Intended to be called in a deferred task (`window.defer(...)`) after GPUI's
/// `WM_SETTINGCHANGE` handler runs so forced-polarity Mica themes keep their
/// DWM dark-mode bit.
pub fn assert_window_dark_mode(window: &Window, is_dark: bool) {
    imp::assert_window_dark_mode(window, is_dark);
}

/// Spawns a background listener that invokes `on_change` whenever Windows
/// Transparency Effects or High Contrast settings change.
///
/// On non-Windows targets or when the `mica` feature is disabled, returns a
/// no-op [`MicaPreferenceHandle`].
pub fn spawn_mica_preference_listener<F>(on_change: F) -> MicaPreferenceHandle
where
    F: Fn() + Send + 'static,
{
    MicaPreferenceHandle {
        inner: imp::spawn_mica_preference_listener(on_change),
    }
}

/// Returns `true` when `theme_id` forces a specific Mica dark/light polarity
/// (`"mica-dark"` or `"mica-light"`) rather than following the OS appearance.
pub fn is_forced_mica_polarity(theme_id: &str) -> bool {
    let catalog = ThemeCatalog::new();
    let preset = catalog.find_theme_preset(theme_id);
    preset.is_mica && preset.badge != ThemeBadge::Auto
}

fn apply_palette_to_all_windows(
    palette: ThemePalette,
    current_window: &mut Option<&mut Window>,
    cx: &mut App,
) -> bool {
    let mut any_failed = false;

    let current_handle = if let Some(win) = current_window.as_deref_mut() {
        if apply_window_backdrop(win, palette.backdrop, palette.tone).is_err() {
            any_failed = true;
        }
        win.refresh();
        Some(win.window_handle())
    } else {
        None
    };

    for handle in cx.windows() {
        if current_handle == Some(handle) {
            continue;
        }
        let _ = handle.update(cx, |_, win, _| {
            if apply_window_backdrop(win, palette.backdrop, palette.tone).is_err() {
                any_failed = true;
            }
            win.refresh();
        });
    }

    any_failed
}

fn resolve_effective_palette(
    hc_override: Option<ThemePalette>,
    theme_id: &str,
    accent_override: Option<&str>,
    os_appearance: WindowAppearance,
    mica_available: bool,
) -> ThemePalette {
    if let Some(hc) = hc_override {
        return hc
            .with_backdrop(ThemeBackdrop::Opaque)
            .with_shadow(RgbaHex::rgba(0x00000000));
    }
    ThemeCatalog::new().resolve_palette(theme_id, accent_override, os_appearance, mica_available)
}

fn sync_theme_and_backdrops_inner(
    theme_id: &str,
    accent_override: Option<&str>,
    mut current_window: Option<&mut Window>,
    cx: &mut App,
) -> ThemePalette {
    let os_appearance = if let Some(win) = current_window.as_deref() {
        win.appearance()
    } else {
        cx.windows()
            .into_iter()
            .find_map(|handle| handle.update(cx, |_, win, _| win.appearance()).ok())
            .unwrap_or_else(initial_os_appearance)
    };

    let hc_override = high_contrast_palette();
    let mica_available = hc_override.is_none() && mica_availability().is_ok();
    let mut palette = apply_palette(
        resolve_effective_palette(
            hc_override,
            theme_id,
            accent_override,
            os_appearance,
            mica_available,
        ),
        cx,
    );

    let any_failed = apply_palette_to_all_windows(palette, &mut current_window, cx);
    if any_failed && palette.backdrop != ThemeBackdrop::Opaque {
        palette = apply_palette(
            resolve_effective_palette(None, theme_id, accent_override, os_appearance, false),
            cx,
        );
        let _ = apply_palette_to_all_windows(palette, &mut current_window, cx);
    }

    palette
}

/// Synchronizes the active [`ThemePalette`], `ChronoTheme`, GPUI Kit tokens, and
/// DWM backdrops across every open window.
pub fn sync_theme_and_backdrops(
    theme_id: &str,
    accent_override: Option<&str>,
    cx: &mut App,
) -> ThemePalette {
    sync_theme_and_backdrops_inner(theme_id, accent_override, None, cx)
}

/// Synchronizes the active [`ThemePalette`], `ChronoTheme`, GPUI Kit tokens, and
/// DWM backdrops across the currently borrowed `window` and all other open windows.
pub fn sync_theme_and_backdrops_in_window(
    theme_id: &str,
    accent_override: Option<&str>,
    window: &mut Window,
    cx: &mut App,
) -> ThemePalette {
    sync_theme_and_backdrops_inner(theme_id, accent_override, Some(window), cx)
}

/// Observes OS window appearance changes (`WM_SETTINGCHANGE`) to re-sync
/// `Mica (System)` and defer `assert_window_dark_mode` for forced-polarity Mica themes.
pub fn observe_window_backdrop_sync<F>(window: &mut Window, mut selection_fn: F) -> Subscription
where
    F: FnMut(&mut App) -> Option<(String, Option<String>)> + 'static,
{
    window.observe_window_appearance(move |window, cx| {
        let Some((theme_id, accent_override)) = selection_fn(cx) else {
            return;
        };
        let palette =
            sync_theme_and_backdrops_in_window(&theme_id, accent_override.as_deref(), window, cx);
        if is_forced_mica_polarity(&theme_id) && palette.backdrop != ThemeBackdrop::Opaque {
            let is_dark = palette.tone == PaletteTone::Dark;
            window.defer(cx, move |window, cx| {
                assert_window_dark_mode(window, is_dark);
                let current_handle = window.window_handle();
                for handle in cx.windows() {
                    if handle == current_handle {
                        continue;
                    }
                    let _ = handle.update(cx, |_, win, _| {
                        assert_window_dark_mode(win, is_dark);
                    });
                }
            });
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_forced_mica_polarity_identifies_forced_presets_only() {
        assert!(is_forced_mica_polarity("mica-dark"));
        assert!(is_forced_mica_polarity("mica-light"));
        assert!(!is_forced_mica_polarity("mica-system"));
        assert!(!is_forced_mica_polarity("chronophotographic"));
        assert!(!is_forced_mica_polarity("unknown-preset"));
    }

    #[test]
    fn mica_availability_and_listener_handle_smoke_check() {
        let result = mica_availability();
        #[cfg(not(all(target_os = "windows", feature = "mica")))]
        assert_eq!(result, Err(MicaFallbackReason::UnsupportedOs));
        #[cfg(all(target_os = "windows", feature = "mica"))]
        if let Err(reason) = result {
            assert!(!reason.status_note().is_empty());
        }

        let appearance = initial_os_appearance();
        assert!(matches!(
            appearance,
            WindowAppearance::Dark | WindowAppearance::Light
        ));

        let handle1 = spawn_mica_preference_listener(|| {});
        let handle2 = spawn_mica_preference_listener(|| {});
        drop(handle1);
        drop(handle2);
    }

    #[test]
    fn high_contrast_override_forces_opaque_clears_shadow_and_suppresses_accent_override() {
        let mut simulated_hc =
            crate::platform::synthesize_high_contrast_palette(crate::platform::Win32SysColors {
                window: RgbaHex::rgb(0x000000),
                window_text: RgbaHex::rgb(0xFFFFFF),
                btn_face: RgbaHex::rgb(0x000000),
                btn_text: RgbaHex::rgb(0xFFFFFF),
                highlight: RgbaHex::rgb(0x1AEBFF),
                highlight_text: RgbaHex::rgb(0x000000),
                hotlight: RgbaHex::rgb(0xFFFF00),
                gray_text: Some(RgbaHex::rgb(0x3FF23F)),
            });
        simulated_hc.backdrop = ThemeBackdrop::Mica;
        simulated_hc.shadow = RgbaHex::rgba(0x00000080);

        let resolved = resolve_effective_palette(
            Some(simulated_hc),
            "mica-system",
            Some("crimson"),
            WindowAppearance::Light,
            true,
        );
        assert_eq!(resolved.backdrop, ThemeBackdrop::Opaque);
        assert_eq!(resolved.shadow, RgbaHex::rgba(0x00000000));
        assert_eq!(resolved.accent, RgbaHex::rgb(0x1AEBFF));
        assert_eq!(resolved.tone, PaletteTone::Dark);
    }
}
