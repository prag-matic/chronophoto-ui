//! Pure OS/environment probe inputs and priority-ordered Mica availability rules.

use gpui_kit::WindowAppearance;

/// Minimum Windows build number supporting `DWMWA_SYSTEMBACKDROP_TYPE` (Windows 11 22H2).
pub const MIN_MICA_WINDOWS_BUILD: u32 = 22621;

/// Reason why native Windows 11 Mica translucency is unavailable and the UI
/// has fallen back to a calibrated opaque palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MicaFallbackReason {
    /// OS is non-Windows, `mica` feature is disabled, or Windows build `< 22621`.
    UnsupportedOs,
    /// `GPUI_DISABLE_DIRECT_COMPOSITION` is enabled (`"1"` or `"true"`).
    DirectCompositionDisabled,
    /// Windows High Contrast mode (`SPI_GETHIGHCONTRAST` / `HCF_HIGHCONTRASTON`) is active.
    HighContrastActive,
    /// Windows Transparency Effects (`EnableTransparency == 0`) are turned off.
    TransparencyDisabled,
    /// A Win32 DWM call returned a failure `HRESULT` (`< 0`).
    DwmRejected,
}

impl MicaFallbackReason {
    /// Returns a human-readable status note describing why Mica fell back to opaque.
    pub const fn status_note(self) -> &'static str {
        match self {
            Self::UnsupportedOs => {
                "Translucent Mica requires Windows 11 22H2 or newer; showing opaque theme."
            }
            Self::DirectCompositionDisabled => {
                "DirectComposition is disabled (GPUI_DISABLE_DIRECT_COMPOSITION); showing opaque theme."
            }
            Self::HighContrastActive => {
                "Windows High Contrast is active; showing opaque theme for legibility."
            }
            Self::TransparencyDisabled => {
                "Windows Transparency Effects are turned off; showing opaque theme."
            }
            Self::DwmRejected => {
                "Windows declined the translucent Mica backdrop; showing opaque theme."
            }
        }
    }
}

/// Pure snapshot of OS and runtime inputs used to evaluate Mica availability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MicaProbeInputs {
    /// Detected Windows build number (`None` on non-Windows or when unavailable).
    pub windows_build: Option<u32>,
    /// Whether `GPUI_DISABLE_DIRECT_COMPOSITION` is enabled.
    pub direct_composition_disabled: bool,
    /// Whether Windows High Contrast mode is active.
    pub high_contrast_active: bool,
    /// Whether Windows Transparency Effects are enabled.
    pub transparency_enabled: bool,
    /// Whether a prior DWM backdrop call failed with a negative `HRESULT`.
    pub dwm_rejected: bool,
}

/// Evaluates Mica availability in strict priority order.
pub fn evaluate_mica_availability(inputs: MicaProbeInputs) -> Result<(), MicaFallbackReason> {
    if inputs
        .windows_build
        .is_none_or(|build| build < MIN_MICA_WINDOWS_BUILD)
    {
        return Err(MicaFallbackReason::UnsupportedOs);
    }
    if inputs.direct_composition_disabled {
        return Err(MicaFallbackReason::DirectCompositionDisabled);
    }
    if inputs.high_contrast_active {
        return Err(MicaFallbackReason::HighContrastActive);
    }
    if !inputs.transparency_enabled {
        return Err(MicaFallbackReason::TransparencyDisabled);
    }
    if inputs.dwm_rejected {
        return Err(MicaFallbackReason::DwmRejected);
    }
    Ok(())
}

/// Parses the `GPUI_DISABLE_DIRECT_COMPOSITION` environment variable value.
pub fn is_direct_composition_disabled_value(value: Option<&str>) -> bool {
    matches!(value, Some(v) if v == "1" || v.eq_ignore_ascii_case("true"))
}

/// Maps Windows `AppsUseLightTheme` registry DWORD value to GPUI's [`WindowAppearance`].
pub fn parse_apps_use_light_theme(value: Option<u32>) -> WindowAppearance {
    match value {
        Some(v) if v != 0 => WindowAppearance::Light,
        _ => WindowAppearance::Dark,
    }
}

/// Formats the Win32 window class name for a Mica preference listener instance.
#[cfg_attr(not(all(target_os = "windows", feature = "mica")), allow(dead_code))]
pub(super) fn listener_class_name(id: u64) -> String {
    if id == 0 {
        "ChronophotoMicaPrefListener\0".to_string()
    } else {
        format!("ChronophotoMicaPrefListener-{id}\0")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mica_fallback_reason_status_notes_are_non_empty() {
        for reason in [
            MicaFallbackReason::UnsupportedOs,
            MicaFallbackReason::DirectCompositionDisabled,
            MicaFallbackReason::HighContrastActive,
            MicaFallbackReason::TransparencyDisabled,
            MicaFallbackReason::DwmRejected,
        ] {
            assert!(!reason.status_note().is_empty());
        }
    }

    #[test]
    fn evaluate_mica_availability_enforces_strict_priority_order() {
        assert_eq!(
            evaluate_mica_availability(MicaProbeInputs {
                windows_build: Some(22000),
                direct_composition_disabled: true,
                high_contrast_active: true,
                transparency_enabled: false,
                dwm_rejected: true,
            }),
            Err(MicaFallbackReason::UnsupportedOs)
        );
        assert_eq!(
            evaluate_mica_availability(MicaProbeInputs {
                windows_build: None,
                direct_composition_disabled: false,
                high_contrast_active: false,
                transparency_enabled: true,
                dwm_rejected: false,
            }),
            Err(MicaFallbackReason::UnsupportedOs)
        );
        assert_eq!(
            evaluate_mica_availability(MicaProbeInputs {
                windows_build: Some(22621),
                direct_composition_disabled: true,
                high_contrast_active: true,
                transparency_enabled: false,
                dwm_rejected: true,
            }),
            Err(MicaFallbackReason::DirectCompositionDisabled)
        );
        assert_eq!(
            evaluate_mica_availability(MicaProbeInputs {
                windows_build: Some(22631),
                direct_composition_disabled: false,
                high_contrast_active: true,
                transparency_enabled: false,
                dwm_rejected: true,
            }),
            Err(MicaFallbackReason::HighContrastActive)
        );
        assert_eq!(
            evaluate_mica_availability(MicaProbeInputs {
                windows_build: Some(26100),
                direct_composition_disabled: false,
                high_contrast_active: false,
                transparency_enabled: false,
                dwm_rejected: true,
            }),
            Err(MicaFallbackReason::TransparencyDisabled)
        );
        assert_eq!(
            evaluate_mica_availability(MicaProbeInputs {
                windows_build: Some(26100),
                direct_composition_disabled: false,
                high_contrast_active: false,
                transparency_enabled: true,
                dwm_rejected: true,
            }),
            Err(MicaFallbackReason::DwmRejected)
        );
        assert_eq!(
            evaluate_mica_availability(MicaProbeInputs {
                windows_build: Some(22621),
                direct_composition_disabled: false,
                high_contrast_active: false,
                transparency_enabled: true,
                dwm_rejected: false,
            }),
            Ok(())
        );
    }

    #[test]
    fn apps_use_light_theme_maps_dword_to_window_appearance() {
        assert_eq!(parse_apps_use_light_theme(Some(0)), WindowAppearance::Dark);
        assert_eq!(parse_apps_use_light_theme(Some(1)), WindowAppearance::Light);
        assert_eq!(
            parse_apps_use_light_theme(Some(42)),
            WindowAppearance::Light
        );
        assert_eq!(parse_apps_use_light_theme(None), WindowAppearance::Dark);
    }

    #[test]
    fn direct_composition_env_parser_recognizes_disabled_values() {
        assert!(is_direct_composition_disabled_value(Some("1")));
        assert!(is_direct_composition_disabled_value(Some("true")));
        assert!(is_direct_composition_disabled_value(Some("TRUE")));
        assert!(!is_direct_composition_disabled_value(Some("0")));
        assert!(!is_direct_composition_disabled_value(Some("false")));
        assert!(!is_direct_composition_disabled_value(Some("")));
        assert!(!is_direct_composition_disabled_value(None));
    }

    #[test]
    fn listener_class_names_are_unique_and_nul_terminated() {
        let first = listener_class_name(0);
        let second = listener_class_name(1);
        let third = listener_class_name(2);
        assert_eq!(first, "ChronophotoMicaPrefListener\0");
        assert!(second.starts_with("ChronophotoMicaPrefListener-"));
        assert!(second.ends_with('\0'));
        assert_ne!(second, third);
    }
}
