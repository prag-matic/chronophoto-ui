//! Pure configuration, asset table, drag state, and geometry helpers for the gallery workbench.

use chronophoto_ui::palette::{BUILTIN_THEME_PRESETS, ThemeCatalog, ThemePalette};
use chronophoto_ui::prelude::*;

const BRAND_MARK_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="18" height="18"/><line x1="9" y1="3" x2="9" y2="21"/><line x1="15" y1="3" x2="15" y2="21"/><line x1="3" y1="12" x2="21" y2="12"/></svg>"#;

pub(crate) const GALLERY_ASSETS: &[(&str, &[u8])] = &[("brand/chronophoto.svg", BRAND_MARK_SVG)];

pub(crate) const DEFAULT_SIDEBAR_WIDTH: f32 = 256.0;
pub(crate) const MIN_SIDEBAR_WIDTH: f32 = 196.0;
pub(crate) const MAX_SIDEBAR_WIDTH: f32 = 380.0;
pub(crate) const DEFAULT_DRAWER_HEIGHT: f32 = 152.0;
pub(crate) const MIN_DRAWER_HEIGHT: f32 = 96.0;
pub(crate) const MAX_DRAWER_HEIGHT: f32 = 260.0;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum DiagnosticsTab {
    #[default]
    Telemetry,
    Contrast,
    A11y,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum SpecimenStateMode {
    #[default]
    Normal,
    Disabled,
    Invalid,
    Loading,
    Empty,
}

impl SpecimenStateMode {
    pub(crate) const ALL: [Self; 5] = [
        Self::Normal,
        Self::Disabled,
        Self::Invalid,
        Self::Loading,
        Self::Empty,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Normal => "NORM",
            Self::Disabled => "DIS",
            Self::Invalid => "ERR",
            Self::Loading => "LOAD",
            Self::Empty => "EMPTY",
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
    Drawer { start_y: f32, start_height: f32 },
}

#[cfg(test)]
mod tests {
    use super::*;
    use chronophoto_ui::palette::{
        ACCENT_PRESETS, HIGH_CONTRAST_DARK, HIGH_CONTRAST_LIGHT, MICA_DARK, MICA_DARK_FALLBACK,
        MICA_LIGHT, MICA_LIGHT_FALLBACK,
    };

    #[test]
    fn ui_scale_clamps_to_supported_workbench_range() {
        assert!((clamp_ui_scale(0.50) - 0.75).abs() < f32::EPSILON);
        assert!((clamp_ui_scale(0.75) - 0.75).abs() < f32::EPSILON);
        assert!((clamp_ui_scale(1.123) - 1.12).abs() < f32::EPSILON);
        assert!((clamp_ui_scale(2.00) - 2.00).abs() < f32::EPSILON);
        assert!((clamp_ui_scale(2.50) - 2.00).abs() < f32::EPSILON);
    }

    #[test]
    fn sash_detent_snaps_within_radius_and_clamps_bounds() {
        assert_eq!(
            snap_with_detent(
                262.0,
                DEFAULT_SIDEBAR_WIDTH,
                MIN_SIDEBAR_WIDTH,
                MAX_SIDEBAR_WIDTH
            ),
            (DEFAULT_SIDEBAR_WIDTH, true)
        );
        assert_eq!(
            snap_with_detent(
                120.0,
                DEFAULT_SIDEBAR_WIDTH,
                MIN_SIDEBAR_WIDTH,
                MAX_SIDEBAR_WIDTH
            ),
            (MIN_SIDEBAR_WIDTH, false)
        );
        assert_eq!(
            snap_with_detent(
                520.0,
                DEFAULT_SIDEBAR_WIDTH,
                MIN_SIDEBAR_WIDTH,
                MAX_SIDEBAR_WIDTH
            ),
            (MAX_SIDEBAR_WIDTH, false)
        );
    }

    #[test]
    fn gallery_config_exercises_all_presets_accents_and_mica_fallback() {
        let mut cfg = GalleryConfig::new(WindowAppearance::Dark, true);
        assert_eq!(cfg.resolve_palette().id, BUILTIN_THEME_PRESETS[0].id);

        cfg.theme_id = "mica-dark";
        assert_eq!(cfg.resolve_palette().id, MICA_DARK.id);
        cfg.simulated_mica_available = false;
        assert_eq!(cfg.resolve_palette().id, MICA_DARK_FALLBACK.id);

        cfg.theme_id = "mica-system";
        cfg.simulated_mica_available = true;
        cfg.os_appearance = WindowAppearance::Light;
        assert_eq!(cfg.resolve_palette().id, MICA_LIGHT.id);
        cfg.simulated_mica_available = false;
        assert_eq!(cfg.resolve_palette().id, MICA_LIGHT_FALLBACK.id);

        cfg.theme_id = HIGH_CONTRAST_DARK.id;
        assert_eq!(cfg.resolve_palette().id, HIGH_CONTRAST_DARK.id);
        cfg.theme_id = HIGH_CONTRAST_LIGHT.id;
        assert_eq!(cfg.resolve_palette().id, HIGH_CONTRAST_LIGHT.id);

        cfg.theme_id = "chronophotographic";
        for accent in ACCENT_PRESETS {
            cfg.accent_id = Some(accent.id);
            let resolved = cfg.resolve_palette();
            assert_eq!(resolved.accent.0 >> 8, accent.accent);
        }
    }

    #[test]
    fn specimen_state_modes_cover_all_five_states() {
        assert_eq!(SpecimenStateMode::ALL.len(), 5);
        assert_eq!(SpecimenStateMode::default(), SpecimenStateMode::Normal);
    }
}
