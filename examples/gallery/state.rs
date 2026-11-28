//! Pure configuration, asset table, drag state, and geometry helpers for the gallery workbench.

use chronophoto_ui::palette::{BUILTIN_THEME_PRESETS, ThemeCatalog, ThemePalette};
use chronophoto_ui::prelude::*;

const BRAND_MARK_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="18" height="18"/><line x1="9" y1="3" x2="9" y2="21"/><line x1="15" y1="3" x2="15" y2="21"/><line x1="3" y1="12" x2="21" y2="12"/></svg>"#;

pub(crate) const GALLERY_ASSETS: &[(&str, &[u8])] = &[("brand/chronophoto.svg", BRAND_MARK_SVG)];

pub(crate) const DEFAULT_SIDEBAR_WIDTH: f32 = 256.0;
pub(crate) const MIN_SIDEBAR_WIDTH: f32 = 196.0;
pub(crate) const MAX_SIDEBAR_WIDTH: f32 = 380.0;
pub(crate) const DEFAULT_DRAWER_HEIGHT: f32 = 132.0;
pub(crate) const MIN_DRAWER_HEIGHT: f32 = 72.0;
pub(crate) const MAX_DRAWER_HEIGHT: f32 = 240.0;
const SASH_DETENT_SNAP_PX: f32 = 10.0;

#[derive(Clone, Copy)]
pub(crate) enum GalleryIcon {
    BrandMark,
}

impl IconNamed for GalleryIcon {
    fn path(self) -> SharedString {
        match self {
            Self::BrandMark => "brand/chronophoto.svg".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct GalleryConfig {
    pub(crate) theme_id: &'static str,
    pub(crate) accent_id: Option<&'static str>,
    pub(crate) tokens: DesignTokens,
    pub(crate) ui_scale: f32,
    pub(crate) simulated_mica_available: bool,
    pub(crate) os_appearance: WindowAppearance,
}

impl GalleryConfig {
    pub(crate) fn new(os_appearance: WindowAppearance, mica_available: bool) -> Self {
        Self {
            theme_id: BUILTIN_THEME_PRESETS[0].id,
            accent_id: None,
            tokens: DesignTokens::CHRONO_DEFAULT,
            ui_scale: 1.0,
            simulated_mica_available: mica_available,
            os_appearance,
        }
    }

    pub(crate) fn set_ui_scale(&mut self, scale: f32) {
        self.ui_scale = clamp_ui_scale(scale);
    }

    pub(crate) fn resolve_palette(&self) -> ThemePalette {
        ThemeCatalog::new().resolve_palette(
            self.theme_id,
            self.accent_id,
            self.os_appearance,
            self.simulated_mica_available,
        )
    }
}

pub(crate) fn clamp_ui_scale(scale: f32) -> f32 {
    (ThemeTypography::clamp_ui_scale(scale) * 100.0).round() / 100.0
}

pub(crate) fn snap_with_detent(value: f32, default: f32, min: f32, max: f32) -> (f32, bool) {
    let clamped = value.clamp(min, max);
    if (clamped - default).abs() <= SASH_DETENT_SNAP_PX {
        (default, true)
    } else {
        (clamped, false)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HeaderMenu {
    Theme,
    Accent,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum ActiveDrag {
    Sidebar { start_x: f32, start_width: f32 },
    Drawer { start_y: f32, start_height: f32 },
}

#[cfg(test)]
mod tests {
    use super::*;
    use chronophoto_ui::palette::{
        ACCENT_PRESETS, MICA_DARK, MICA_DARK_FALLBACK, MICA_LIGHT, MICA_LIGHT_FALLBACK,
    };

    #[test]
    fn ui_scale_clamps_to_supported_workbench_range() {
        assert_eq!(clamp_ui_scale(0.50), 0.75);
        assert_eq!(clamp_ui_scale(0.75), 0.75);
        assert_eq!(clamp_ui_scale(1.05), 1.05);
        assert_eq!(clamp_ui_scale(1.25), 1.25);
        assert_eq!(clamp_ui_scale(2.00), 2.00);
        assert_eq!(clamp_ui_scale(2.50), 2.00);
    }

    #[test]
    fn gallery_config_exercises_all_presets_accents_and_mica_fallback() {
        let mut config = GalleryConfig::new(WindowAppearance::Dark, true);
        for preset in BUILTIN_THEME_PRESETS {
            config.theme_id = preset.id;
            let resolved = config.resolve_palette();
            assert_eq!(
                resolved.id,
                if preset.id == "mica-system" {
                    "mica-dark"
                } else {
                    preset.id
                }
            );
        }

        config.theme_id = "mica-system";
        config.os_appearance = WindowAppearance::Light;
        config.simulated_mica_available = true;
        assert_eq!(config.resolve_palette(), MICA_LIGHT);

        config.simulated_mica_available = false;
        assert_eq!(config.resolve_palette(), MICA_LIGHT_FALLBACK);

        config.os_appearance = WindowAppearance::Dark;
        assert_eq!(config.resolve_palette(), MICA_DARK_FALLBACK);

        config.simulated_mica_available = true;
        assert_eq!(config.resolve_palette(), MICA_DARK);

        for accent in ACCENT_PRESETS {
            config.accent_id = Some(accent.id);
            let resolved = config.resolve_palette();
            assert_eq!(resolved.accent, RgbaHex::rgb(accent.accent));
        }
    }

    #[test]
    fn sash_detent_snaps_within_radius_and_clamps_bounds() {
        assert_eq!(snap_with_detent(250.0, 256.0, 196.0, 380.0), (256.0, true));
        assert_eq!(snap_with_detent(300.0, 256.0, 196.0, 380.0), (300.0, false));
        assert_eq!(snap_with_detent(120.0, 256.0, 196.0, 380.0), (196.0, false));
        assert_eq!(snap_with_detent(500.0, 256.0, 196.0, 380.0), (380.0, false));
    }
}
