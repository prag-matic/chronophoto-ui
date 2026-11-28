//! Extensible theme and accent catalog resolution.

use gpui_kit::WindowAppearance;

use super::presets::{
    ACCENT_PRESETS, BUILTIN_OPAQUE_THEMES, BUILTIN_THEME_PRESETS, CHRONOPHOTOGRAPHIC, MICA_DARK,
    MICA_DARK_FALLBACK, MICA_LIGHT, MICA_LIGHT_FALLBACK,
};
use super::types::{AccentPreset, ThemePalette, ThemePreset};

/// Extensible catalog combining built-in themes and accents with caller-supplied overrides.
#[derive(Debug, Clone, Copy, Default)]
pub struct ThemeCatalog<'a> {
    custom_palettes: &'a [ThemePalette],
    custom_presets: &'a [ThemePreset],
    custom_accents: &'a [AccentPreset],
}

impl<'a> ThemeCatalog<'a> {
    /// Creates a catalog containing only the built-in presets and accents.
    pub const fn new() -> Self {
        Self {
            custom_palettes: &[],
            custom_presets: &[],
            custom_accents: &[],
        }
    }

    /// Registers caller-supplied [`ThemePalette`] entries checked before built-ins.
    pub const fn with_palettes(mut self, palettes: &'a [ThemePalette]) -> Self {
        self.custom_palettes = palettes;
        self
    }

    /// Registers caller-supplied [`ThemePreset`] metadata entries checked before built-ins.
    pub const fn with_presets(mut self, presets: &'a [ThemePreset]) -> Self {
        self.custom_presets = presets;
        self
    }

    /// Registers caller-supplied [`AccentPreset`] entries checked before built-ins.
    pub const fn with_accents(mut self, accents: &'a [AccentPreset]) -> Self {
        self.custom_accents = accents;
        self
    }

    /// Iterates over all available theme presets (custom entries first, then built-ins).
    pub fn all_presets(&self) -> impl Iterator<Item = &ThemePreset> {
        self.custom_presets
            .iter()
            .chain(BUILTIN_THEME_PRESETS.iter())
    }

    /// Iterates over all available accent presets (custom entries first, then built-ins).
    pub fn all_accents(&self) -> impl Iterator<Item = &AccentPreset> {
        self.custom_accents.iter().chain(ACCENT_PRESETS.iter())
    }

    /// Looks up an [`AccentPreset`] by `id`.
    pub fn find_accent_preset(&self, id: &str) -> Option<&AccentPreset> {
        self.all_accents().find(|p| p.id == id)
    }

    /// Looks up a [`ThemePreset`] by `id`, falling back to `chronophotographic`.
    pub fn find_theme_preset(&self, id: &str) -> &ThemePreset {
        self.all_presets()
            .find(|p| p.id == id)
            .unwrap_or(&BUILTIN_THEME_PRESETS[0])
    }

    /// Resolves a theme preset `id`, optional accent override, OS appearance, and Mica capability
    /// into a concrete [`ThemePalette`] without any platform side effects.
    pub fn resolve_palette(
        &self,
        id: &str,
        accent_override: Option<&str>,
        os_appearance: WindowAppearance,
        mica_available: bool,
    ) -> ThemePalette {
        let os_is_light = matches!(
            os_appearance,
            WindowAppearance::Light | WindowAppearance::VibrantLight
        );
        let palette = if let Some(custom) = self.custom_palettes.iter().find(|p| p.id == id) {
            *custom
        } else {
            match id {
                "mica-system" => match (os_is_light, mica_available) {
                    (false, true) => MICA_DARK,
                    (true, true) => MICA_LIGHT,
                    (false, false) => MICA_DARK_FALLBACK,
                    (true, false) => MICA_LIGHT_FALLBACK,
                },
                "mica-dark" => {
                    if mica_available {
                        MICA_DARK
                    } else {
                        MICA_DARK_FALLBACK
                    }
                }
                "mica-light" => {
                    if mica_available {
                        MICA_LIGHT
                    } else {
                        MICA_LIGHT_FALLBACK
                    }
                }
                _ => BUILTIN_OPAQUE_THEMES
                    .iter()
                    .copied()
                    .find(|t| t.id == id)
                    .unwrap_or(CHRONOPHOTOGRAPHIC),
            }
        };

        if let Some(preset) = accent_override.and_then(|aid| self.find_accent_preset(aid)) {
            palette.with_accent(preset)
        } else {
            palette
        }
    }
}

/// Looks up a built-in [`AccentPreset`] by `id`.
pub fn find_accent_preset(id: &str) -> Option<&'static AccentPreset> {
    ACCENT_PRESETS.iter().find(|p| p.id == id)
}

/// Looks up a built-in [`ThemePreset`] by `id`, falling back to `chronophotographic`.
pub fn find_theme_preset(id: &str) -> &'static ThemePreset {
    BUILTIN_THEME_PRESETS
        .iter()
        .find(|p| p.id == id)
        .unwrap_or(&BUILTIN_THEME_PRESETS[0])
}

/// Resolves a built-in theme preset `id`, optional accent override, OS appearance, and Mica capability
/// into a concrete [`ThemePalette`] without any platform side effects.
pub fn resolve_palette(
    id: &str,
    accent_override: Option<&str>,
    os_appearance: WindowAppearance,
    mica_available: bool,
) -> ThemePalette {
    ThemeCatalog::new().resolve_palette(id, accent_override, os_appearance, mica_available)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::color::RgbaHex;

    #[test]
    fn builtin_presets_and_catalog_resolve_correctly() {
        assert_eq!(BUILTIN_THEME_PRESETS.len(), 10);
        assert_eq!(ACCENT_PRESETS.len(), 5);
        assert_eq!(find_theme_preset("cyanotype").name, "Blueprint Cyanotype");
        assert_eq!(find_theme_preset("hc-dark").name, "High Contrast Dark");
        assert_eq!(find_theme_preset("hc-light").name, "High Contrast Light");
        assert_eq!(find_theme_preset("nonexistent").id, CHRONOPHOTOGRAPHIC.id);
        assert_eq!(
            resolve_palette("hc-dark", None, WindowAppearance::Dark, false).id,
            "hc-dark"
        );
        assert_eq!(
            resolve_palette("hc-light", None, WindowAppearance::Light, false).id,
            "hc-light"
        );
        assert_eq!(
            resolve_palette("mica-system", None, WindowAppearance::Dark, true),
            MICA_DARK
        );
        assert_eq!(
            resolve_palette("mica-system", None, WindowAppearance::Light, false),
            MICA_LIGHT_FALLBACK
        );

        let custom_palette = CHRONOPHOTOGRAPHIC
            .with_id("custom-lab")
            .with_name("Custom Lab");
        let custom_accent = AccentPreset {
            id: "violet",
            name: "Violet",
            accent: 0x7C3AED,
            accent_hover: 0x8B5CF6,
            accent_active: 0x6D28D9,
            accent_foreground: 0xFFFFFF,
            focus_ring: 0x7C3AED,
        };
        let catalog = ThemeCatalog::new()
            .with_palettes(std::slice::from_ref(&custom_palette))
            .with_accents(std::slice::from_ref(&custom_accent));
        let resolved =
            catalog.resolve_palette("custom-lab", Some("violet"), WindowAppearance::Dark, false);
        assert_eq!(resolved.id, "custom-lab");
        assert_eq!(resolved.accent, RgbaHex::rgb(0x7C3AED));
    }
}
