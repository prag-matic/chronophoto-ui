//! Cross-platform Win32 `GetSysColor` High Contrast palette synthesis.

use crate::palette::{
    HIGH_CONTRAST_DARK, HIGH_CONTRAST_LIGHT, PaletteTone, RgbaHex, ThemeBackdrop, ThemePalette,
    contrast_ratio, relative_luminance,
};

/// Raw Win32 system colors sampled from `GetSysColor` under `HCF_HIGHCONTRASTON`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Win32SysColors {
    /// `COLOR_WINDOW`: Window background.
    pub window: RgbaHex,
    /// `COLOR_WINDOWTEXT`: Text in windows.
    pub window_text: RgbaHex,
    /// `COLOR_BTNFACE`: Face color for three-dimensional display elements and dialog boxes.
    pub btn_face: RgbaHex,
    /// `COLOR_BTNTEXT`: Text on push buttons.
    pub btn_text: RgbaHex,
    /// `COLOR_HIGHLIGHT`: Item(s) selected in a control.
    pub highlight: RgbaHex,
    /// `COLOR_HIGHLIGHTTEXT`: Text of item(s) selected in a control.
    pub highlight_text: RgbaHex,
    /// `COLOR_HOTLIGHT`: Color for a hyperlink or hot-tracked item.
    pub hotlight: RgbaHex,
    /// `COLOR_GRAYTEXT`: Grayed (disabled) text, guarded by `GetSysColorBrush`.
    pub gray_text: Option<RgbaHex>,
}

/// Converts a Win32 `COLORREF` (`0x00BBGGRR`) into an opaque [`RgbaHex`] (`0xRRGGBBFF`).
pub const fn colorref_to_rgba_hex(colorref: u32) -> RgbaHex {
    let r = colorref & 0xFF;
    let g = (colorref >> 8) & 0xFF;
    let b = (colorref >> 16) & 0xFF;
    RgbaHex::rgb((r << 16) | (g << 8) | b)
}

struct HcResolvedRoles {
    tone: PaletteTone,
    base: ThemePalette,
    elevated: RgbaHex,
    accent_foreground: RgbaHex,
    info: RgbaHex,
    success: RgbaHex,
    warning: (RgbaHex, RgbaHex),
    danger: (RgbaHex, RgbaHex),
    focus_ring: RgbaHex,
}

fn select_contrasting_pair(
    candidate: (RgbaHex, RgbaHex),
    surfaces: [RgbaHex; 2],
    fallback: (RgbaHex, RgbaHex),
) -> (RgbaHex, RgbaHex) {
    let passes = surfaces
        .iter()
        .all(|&bg| contrast_ratio(candidate.0, bg) >= 4.5)
        && contrast_ratio(candidate.1, candidate.0) >= 4.5;
    if passes { candidate } else { fallback }
}

fn resolve_hc_roles(sys: Win32SysColors) -> HcResolvedRoles {
    let is_dark = relative_luminance(sys.window) < 0.5;
    let tone = if is_dark {
        PaletteTone::Dark
    } else {
        PaletteTone::Light
    };
    let base = if is_dark {
        HIGH_CONTRAST_DARK
    } else {
        HIGH_CONTRAST_LIGHT
    };

    let elevated = if contrast_ratio(sys.window_text, sys.btn_face) >= 4.5
        && contrast_ratio(sys.btn_text, sys.btn_face) >= 4.5
    {
        sys.btn_face
    } else {
        sys.window
    };

    let accent_foreground = if contrast_ratio(sys.highlight_text, sys.highlight) >= 4.5 {
        sys.highlight_text
    } else if contrast_ratio(sys.window, sys.highlight)
        >= contrast_ratio(sys.window_text, sys.highlight)
    {
        sys.window
    } else {
        sys.window_text
    };

    let info = if contrast_ratio(sys.hotlight, sys.window) >= 4.5 {
        sys.hotlight
    } else {
        sys.window_text
    };

    let surfaces = [sys.window, elevated];
    let fallback = (sys.window_text, sys.window);
    let success = if surfaces
        .iter()
        .all(|&bg| contrast_ratio(base.success, bg) >= 4.5)
    {
        base.success
    } else {
        sys.window_text
    };
    let warning =
        select_contrasting_pair((base.warning, base.warning_foreground), surfaces, fallback);
    let danger = select_contrasting_pair((base.danger, base.danger_foreground), surfaces, fallback);

    let focus_ring = if surfaces
        .iter()
        .all(|&bg| contrast_ratio(sys.highlight, bg) >= 3.0)
    {
        sys.highlight
    } else {
        sys.window_text
    };

    HcResolvedRoles {
        tone,
        base,
        elevated,
        accent_foreground,
        info,
        success,
        warning,
        danger,
        focus_ring,
    }
}

/// Synthesizes an opaque [`ThemePalette`] from sampled Win32 `GetSysColor` values.
///
/// Mirrors Windows High Contrast semantic pairings:
/// - `COLOR_WINDOW` / `COLOR_WINDOWTEXT` drive page surfaces, text, and 1px hairline borders.
/// - `COLOR_BTNFACE` / `COLOR_BTNTEXT` drive elevated/hovered surfaces when contrast against
///   `COLOR_WINDOWTEXT` meets `>= 4.5:1`, otherwise safely fall back to `COLOR_WINDOW`.
/// - `COLOR_HIGHLIGHT` / `COLOR_HIGHLIGHTTEXT` drive primary accent and active selection ink.
/// - `COLOR_HOTLIGHT` drives links/telemetry (`info`) when `>= 4.5:1` over `COLOR_WINDOW`.
/// - `COLOR_GRAYTEXT` (guarded by `GetSysColorBrush`) drives `disabled_text` and
///   `disabled_border` fallback when available.
/// - `shadow` is forced to `0x00000000` and `backdrop` is forced to [`ThemeBackdrop::Opaque`].
pub fn synthesize_high_contrast_palette(sys: Win32SysColors) -> ThemePalette {
    let roles = resolve_hc_roles(sys);

    ThemePalette {
        id: "hc-win32",
        name: "Windows High Contrast",
        description: "Live Windows High Contrast system colors (Win32 GetSysColor)",
        backdrop: ThemeBackdrop::Opaque,
        tone: roles.tone,
        titlebar_bg: sys.window,
        chrome_bg: sys.window,
        chrome_elevated: roles.elevated,
        chrome_hover: roles.elevated,
        chrome_border: sys.window_text,
        chrome_text: sys.window_text,
        chrome_muted: sys.window_text,
        surface_bg: sys.window,
        surface_header_bg: sys.window,
        surface_selected: roles.elevated,
        surface_hover: roles.elevated,
        surface_border: sys.window_text,
        surface_text: sys.window_text,
        surface_muted: sys.window_text,
        input_bg: sys.window,
        track_bg: sys.window,
        modal_scrim: roles.base.modal_scrim,
        modal_bg: sys.window,
        popover_bg: sys.window,
        accent: sys.highlight,
        accent_hover: sys.highlight,
        accent_active: sys.highlight,
        accent_foreground: roles.accent_foreground,
        info: roles.info,
        success: roles.success,
        warning: roles.warning.0,
        warning_foreground: roles.warning.1,
        danger: roles.danger.0,
        danger_foreground: roles.danger.1,
        disabled_bg: sys.window,
        disabled_text: sys.gray_text.unwrap_or(sys.window_text),
        disabled_border: sys.gray_text.unwrap_or(sys.btn_text),
        focus_ring: roles.focus_ring,
        shadow: RgbaHex::rgba(0x00000000),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(c: [u32; 8]) -> Win32SysColors {
        Win32SysColors {
            window: RgbaHex::rgb(c[0]),
            window_text: RgbaHex::rgb(c[1]),
            btn_face: RgbaHex::rgb(c[2]),
            btn_text: RgbaHex::rgb(c[3]),
            highlight: RgbaHex::rgb(c[4]),
            highlight_text: RgbaHex::rgb(c[5]),
            hotlight: RgbaHex::rgb(c[6]),
            gray_text: Some(RgbaHex::rgb(c[7])),
        }
    }

    fn windows_theme_samples() -> [(&'static str, PaletteTone, Win32SysColors); 4] {
        [
            (
                "Aquatic",
                PaletteTone::Dark,
                sample([
                    0x202020, 0xFFFFFF, 0x202020, 0xFFFFFF, 0x8EE3F0, 0x262626, 0x75E9FC, 0xA6A6A6,
                ]),
            ),
            (
                "Desert",
                PaletteTone::Light,
                sample([
                    0xFFFAEF, 0x3D3D3D, 0xFFFAEF, 0x202020, 0x903909, 0xFFF5E3, 0x1C5E75, 0x676767,
                ]),
            ),
            (
                "Dusk",
                PaletteTone::Dark,
                sample([
                    0x2D3236, 0xFFFFFF, 0x2D3236, 0xFFFFFF, 0xA1BFDE, 0x212D3B, 0x70EBDE, 0xA6A6A6,
                ]),
            ),
            (
                "Night Sky",
                PaletteTone::Dark,
                sample([
                    0x000000, 0xFFFFFF, 0x000000, 0xFFFFFF, 0xD6B4FD, 0x2B2B2B, 0x8080FF, 0x3FF23F,
                ]),
            ),
        ]
    }

    #[test]
    fn colorref_unpacks_bbggrr_into_opaque_rrggbbff() {
        // Win32 COLORREF 0x00BBGGRR: R=0x12, G=0x34, B=0xAB -> 0x1234ABFF
        assert_eq!(colorref_to_rgba_hex(0x00AB_3412), RgbaHex::rgb(0x1234AB));
        assert_eq!(colorref_to_rgba_hex(0x0000_0000), RgbaHex::rgb(0x000000));
        assert_eq!(colorref_to_rgba_hex(0x00FF_FFFF), RgbaHex::rgb(0xFFFFFF));
    }

    #[test]
    fn windows_11_high_contrast_themes_synthesize_cleanly() {
        for (name, expected_tone, sys) in windows_theme_samples() {
            let p = synthesize_high_contrast_palette(sys);
            assert_eq!(p.backdrop, ThemeBackdrop::Opaque, "{name}");
            assert_eq!(p.tone, expected_tone, "{name}");
            assert_eq!(p.shadow, RgbaHex::rgba(0x00000000), "{name}");
            assert_eq!(p.chrome_border, sys.window_text, "{name}");
            assert_eq!(p.surface_border, sys.window_text, "{name}");
            assert_eq!(p.accent, sys.highlight, "{name}");
            assert_eq!(p.accent_foreground, sys.highlight_text, "{name}");
            assert_eq!(p.info, sys.hotlight, "{name}");
            assert_eq!(Some(p.disabled_text), sys.gray_text, "{name}");

            for (label, fg, bg, min) in [
                ("text", p.chrome_text, p.chrome_bg, 7.0),
                ("accent fg", p.accent_foreground, p.accent, 4.5),
                ("hotlight", p.info, p.surface_bg, 4.5),
                ("warning", p.warning, p.chrome_elevated, 4.5),
                ("danger", p.danger, p.chrome_elevated, 4.5),
            ] {
                assert!(contrast_ratio(fg, bg) >= min, "{name} {label} contrast");
            }
        }
    }

    #[test]
    fn null_gray_text_brush_falls_back_to_window_text_and_midtone_btnface_falls_back_to_window() {
        let sys = Win32SysColors {
            window: RgbaHex::rgb(0x000000),
            window_text: RgbaHex::rgb(0xFFFFFF),
            btn_face: RgbaHex::rgb(0x9E9E9E),
            btn_text: RgbaHex::rgb(0x000000),
            highlight: RgbaHex::rgb(0x00FF00),
            highlight_text: RgbaHex::rgb(0x000000),
            hotlight: RgbaHex::rgb(0x000080),
            gray_text: None,
        };
        let p = synthesize_high_contrast_palette(sys);
        assert_eq!(p.disabled_text, sys.window_text);
        assert_eq!(p.chrome_elevated, sys.window);
        assert_eq!(p.info, sys.window_text);
    }
}
