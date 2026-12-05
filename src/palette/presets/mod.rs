//! Built-in theme palettes, preset metadata, and accent overrides.

pub mod accents;
pub mod dark;
pub mod high_contrast;
pub mod light;
pub mod mica;

#[cfg(test)]
mod wcag_tests;

pub use accents::*;
pub use dark::*;
pub use high_contrast::*;
pub use light::*;
pub use mica::*;

use super::types::{ThemeBadge, ThemePalette, ThemePreset};

/// Ordered list of the 7 built-in opaque theme palettes.
pub const BUILTIN_OPAQUE_THEMES: [ThemePalette; 7] = [
    CHRONOPHOTOGRAPHIC,
    BLUEPRINT_CYANOTYPE,
    PHOSPHOR_AMBER,
    NORDIC_FROST,
    ARCHIVAL_PAPER,
    HIGH_CONTRAST_DARK,
    HIGH_CONTRAST_LIGHT,
];

/// Ordered catalog of all 10 built-in theme presets.
pub const BUILTIN_THEME_PRESETS: [ThemePreset; 10] = [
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
        swatches: [0xECE8DF, 0xF7F5F0, 0x9E4404],
        is_mica: false,
    },
    ThemePreset {
        id: HIGH_CONTRAST_DARK.id,
        name: HIGH_CONTRAST_DARK.name,
        description: HIGH_CONTRAST_DARK.description,
        badge: ThemeBadge::Dark,
        swatches: [0x000000, 0x0A0A0A, 0x70E5FF],
        is_mica: false,
    },
    ThemePreset {
        id: HIGH_CONTRAST_LIGHT.id,
        name: HIGH_CONTRAST_LIGHT.name,
        description: HIGH_CONTRAST_LIGHT.description,
        badge: ThemeBadge::Light,
        swatches: [0xFFFFFF, 0xF5F5F5, 0x003D99],
        is_mica: false,
    },
    ThemePreset {
        id: "mica-system",
        name: "Mica (System)",
        description: "Follows Windows 11 Dark/Light Mica",
        badge: ThemeBadge::Auto,
        swatches: [0x202020, 0xF3F3F3, 0xFFFFFF],
        is_mica: true,
    },
    ThemePreset {
        id: MICA_DARK.id,
        name: MICA_DARK.name,
        description: MICA_DARK.description,
        badge: ThemeBadge::Dark,
        swatches: [0x202020, 0x2C2C2C, 0xFFFFFF],
        is_mica: true,
    },
    ThemePreset {
        id: MICA_LIGHT.id,
        name: MICA_LIGHT.name,
        description: MICA_LIGHT.description,
        badge: ThemeBadge::Light,
        swatches: [0xEAEAEA, 0xF7F7F7, 0x000000],
        is_mica: true,
    },
];

#[cfg(test)]
mod tests {
    use super::wcag_tests::assert_palette_wcag;
    use super::*;
    use crate::palette::color::{RgbaHex, contrast_ratio};

    #[test]
    fn wcag_contrast_passes_for_all_accent_presets_on_standard_opaque_themes() {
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
                assert_palette_wcag(&themed, &format!("{}+{}", base.id, preset.id), 4.5);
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

        for opaque in BUILTIN_OPAQUE_THEMES
            .into_iter()
            .chain([MICA_DARK_FALLBACK, MICA_LIGHT_FALLBACK])
        {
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
