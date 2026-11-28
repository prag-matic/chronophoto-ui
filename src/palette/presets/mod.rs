//! Built-in theme palettes, preset metadata, and accent overrides.

pub mod accents;
pub mod dark;
pub mod light;
pub mod mica;

pub use accents::*;
pub use dark::*;
pub use light::*;
pub use mica::*;

use super::types::{ThemeBadge, ThemePalette, ThemePreset};

/// Ordered list of the 5 built-in opaque theme palettes.
pub const BUILTIN_OPAQUE_THEMES: [ThemePalette; 5] = [
    CHRONOPHOTOGRAPHIC,
    BLUEPRINT_CYANOTYPE,
    PHOSPHOR_AMBER,
    NORDIC_FROST,
    ARCHIVAL_PAPER,
];

/// Ordered catalog of all 8 built-in theme presets.
pub const BUILTIN_THEME_PRESETS: [ThemePreset; 8] = [
    ThemePreset {
        id: CHRONOPHOTOGRAPHIC.id,
        name: CHRONOPHOTOGRAPHIC.name,
        description: CHRONOPHOTOGRAPHIC.description,
        badge: ThemeBadge::Dark,
        swatches: [0x141311, 0x1E1D1A, 0xE58A35],
        is_mica: false,
    },
    ThemePreset {
        id: BLUEPRINT_CYANOTYPE.id,
        name: BLUEPRINT_CYANOTYPE.name,
        description: BLUEPRINT_CYANOTYPE.description,
        badge: ThemeBadge::Dark,
        swatches: [0x0D131D, 0x121A28, 0x38BDF8],
        is_mica: false,
    },
    ThemePreset {
        id: PHOSPHOR_AMBER.id,
        name: PHOSPHOR_AMBER.name,
        description: PHOSPHOR_AMBER.description,
        badge: ThemeBadge::Dark,
        swatches: [0x0A0B0A, 0x101210, 0xF59E0B],
        is_mica: false,
    },
    ThemePreset {
        id: NORDIC_FROST.id,
        name: NORDIC_FROST.name,
        description: NORDIC_FROST.description,
        badge: ThemeBadge::Dark,
        swatches: [0x151920, 0x1B2028, 0x2DD4BF],
        is_mica: false,
    },
    ThemePreset {
        id: ARCHIVAL_PAPER.id,
        name: ARCHIVAL_PAPER.name,
        description: ARCHIVAL_PAPER.description,
        badge: ThemeBadge::Light,
        swatches: [0xECE8DF, 0xF7F5F0, 0xB85208],
        is_mica: false,
    },
    ThemePreset {
        id: "mica-system",
        name: "Mica (System)",
        description: "Follows Windows 11 Dark/Light Mica",
        badge: ThemeBadge::Auto,
        swatches: [0x202020, 0xF3F3F3, 0xE58A35],
        is_mica: true,
    },
    ThemePreset {
        id: MICA_DARK.id,
        name: MICA_DARK.name,
        description: MICA_DARK.description,
        badge: ThemeBadge::Dark,
        swatches: [0x202020, 0x2C2C2C, 0xE58A35],
        is_mica: true,
    },
    ThemePreset {
        id: MICA_LIGHT.id,
        name: MICA_LIGHT.name,
        description: MICA_LIGHT.description,
        badge: ThemeBadge::Light,
        swatches: [0xEAEAEA, 0xF7F7F7, 0xB85208],
        is_mica: true,
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::color::{RgbaHex, composite_over, contrast_ratio};

    fn assert_palette_wcag(p: &ThemePalette, label: &str) {
        for (name, fg, bg, min) in [
            ("chrome_text/chrome_bg", p.chrome_text, p.chrome_bg, 4.5),
            ("surface_text/surface_bg", p.surface_text, p.surface_bg, 4.5),
            ("accent_fg/accent", p.accent_foreground, p.accent, 4.5),
            (
                "accent_fg/accent_hover",
                p.accent_foreground,
                p.accent_hover,
                4.5,
            ),
            (
                "accent_fg/accent_active",
                p.accent_foreground,
                p.accent_active,
                4.5,
            ),
            ("danger_fg/danger", p.danger_foreground, p.danger, 4.5),
            ("warning_fg/warning", p.warning_foreground, p.warning, 4.5),
            (
                "chrome_text/chrome_hover",
                p.chrome_text,
                p.chrome_hover,
                4.5,
            ),
            ("accent/chrome_elevated", p.accent, p.chrome_elevated, 4.5),
            ("success/chrome_elevated", p.success, p.chrome_elevated, 4.5),
            ("warning/chrome_elevated", p.warning, p.chrome_elevated, 4.5),
            ("danger/chrome_elevated", p.danger, p.chrome_elevated, 4.5),
            ("info/surface_bg", p.info, p.surface_bg, 4.5),
            ("chrome_muted/chrome_bg", p.chrome_muted, p.chrome_bg, 3.0),
            (
                "surface_muted/surface_bg",
                p.surface_muted,
                p.surface_bg,
                3.0,
            ),
            ("focus_ring/chrome_bg", p.focus_ring, p.chrome_bg, 3.0),
            (
                "focus_ring/chrome_elevated",
                p.focus_ring,
                p.chrome_elevated,
                3.0,
            ),
            ("focus_ring/surface_bg", p.focus_ring, p.surface_bg, 3.0),
        ] {
            let ratio = contrast_ratio(fg, bg);
            assert!(ratio >= min, "{label}: {name} contrast {ratio:.2} < {min}");
        }
        for (tone_name, hue) in [
            ("alert_danger", p.danger),
            ("alert_warning", p.warning),
            ("alert_success", p.success),
            ("alert_accent", p.accent),
        ] {
            let tint = RgbaHex::rgba((hue.0 & 0xFFFF_FF00) | 36);
            let tinted_bg = composite_over(tint, p.surface_bg);
            let ratio = contrast_ratio(hue, tinted_bg);
            assert!(
                ratio >= 3.0,
                "{label}: {tone_name} icon on tinted surface {ratio:.2} < 3.0"
            );
            let hover_overlay = RgbaHex::rgba((hue.0 & 0xFFFF_FF00) | 46);
            let hover_bg = composite_over(hover_overlay, tinted_bg);
            let btn_ratio = contrast_ratio(p.surface_text, hover_bg);
            assert!(
                btn_ratio >= 4.5,
                "{label}: {tone_name} action text on hover bg {btn_ratio:.2} < 4.5"
            );
        }
    }

    #[test]
    fn wcag_contrast_passes_for_all_opaque_themes_and_fallbacks() {
        let palettes = [
            CHRONOPHOTOGRAPHIC,
            BLUEPRINT_CYANOTYPE,
            PHOSPHOR_AMBER,
            NORDIC_FROST,
            ARCHIVAL_PAPER,
            MICA_DARK_FALLBACK,
            MICA_LIGHT_FALLBACK,
        ];
        for p in palettes {
            assert_palette_wcag(&p, p.id);
        }
    }

    #[test]
    fn wcag_contrast_passes_for_all_accent_presets() {
        let base_palettes = [
            CHRONOPHOTOGRAPHIC,
            BLUEPRINT_CYANOTYPE,
            PHOSPHOR_AMBER,
            NORDIC_FROST,
            ARCHIVAL_PAPER,
            MICA_DARK_FALLBACK,
            MICA_LIGHT_FALLBACK,
        ];
        for preset in ACCENT_PRESETS {
            for fg_test in [
                ("accent", preset.accent),
                ("accent_hover", preset.accent_hover),
                ("accent_active", preset.accent_active),
            ] {
                let ratio = contrast_ratio(
                    RgbaHex::rgb(preset.accent_foreground),
                    RgbaHex::rgb(fg_test.1),
                );
                assert!(
                    ratio >= 4.5,
                    "accent preset {}: {} contrast {ratio:.2} < 4.5",
                    preset.id,
                    fg_test.0
                );
            }
            for base in base_palettes {
                let themed = base.with_accent(preset);
                assert_palette_wcag(&themed, &format!("{}+{}", base.id, preset.id));
            }
        }
    }

    #[test]
    fn variant_c_alpha_calibration_bounds_hold() {
        for mica in [MICA_DARK, MICA_LIGHT] {
            assert_eq!(
                mica.titlebar_bg.a(),
                0,
                "{}: titlebar_bg must be 0%",
                mica.id
            );
            assert!(
                mica.chrome_bg.a() > 0 && mica.chrome_bg.a() < mica.surface_bg.a(),
                "{}: expected 0 < chrome_bg.a ({}) < surface_bg.a ({})",
                mica.id,
                mica.chrome_bg.a(),
                mica.surface_bg.a()
            );
            assert!(
                mica.surface_bg.a() < 255,
                "{}: surface_bg must be translucent",
                mica.id
            );
            assert_eq!(
                mica.modal_bg.a(),
                255,
                "{}: modal_bg must be opaque",
                mica.id
            );
            assert!(
                mica.popover_bg.a() > mica.surface_bg.a() && mica.popover_bg.a() <= 190,
                "{}: expected surface_bg.a ({}) < popover_bg.a ({}) <= 190 for frosted Mica popovers",
                mica.id,
                mica.surface_bg.a(),
                mica.popover_bg.a()
            );
        }

        for opaque in [
            CHRONOPHOTOGRAPHIC,
            BLUEPRINT_CYANOTYPE,
            PHOSPHOR_AMBER,
            NORDIC_FROST,
            ARCHIVAL_PAPER,
            MICA_DARK_FALLBACK,
            MICA_LIGHT_FALLBACK,
        ] {
            for (field, color) in [
                ("titlebar_bg", opaque.titlebar_bg),
                ("chrome_bg", opaque.chrome_bg),
                ("chrome_elevated", opaque.chrome_elevated),
                ("chrome_hover", opaque.chrome_hover),
                ("disabled_bg", opaque.disabled_bg),
                ("surface_bg", opaque.surface_bg),
                ("surface_header_bg", opaque.surface_header_bg),
                ("input_bg", opaque.input_bg),
                ("track_bg", opaque.track_bg),
                ("modal_bg", opaque.modal_bg),
                ("popover_bg", opaque.popover_bg),
            ] {
                assert_eq!(
                    color.a(),
                    255,
                    "{}: non-scrim surface {field} must be opaque (a=255)",
                    opaque.id
                );
            }
        }
    }
}
