//! Cross-platform typography configuration and `ui_scale` clamping for [`super::ChronoTheme`].

use std::sync::Arc;

use gpui_kit::{FontFallbacks, FontFeatures, Pixels, SharedString, px};

use crate::tokens::TypeToken;

/// Cross-platform typography configuration for [`super::ChronoTheme`].
///
/// `sans_font` defaults to `".SystemUIFont"` and `mono_font` defaults to `None`
/// so `gpui-kit` automatically resolves the platform UI sans and probes `"Consolas"`
/// (Windows), `"Menlo"` (macOS), or `"DejaVu Sans Mono"` (Linux).
#[derive(Debug, Clone, PartialEq)]
pub struct ThemeTypography {
    /// Optional UI sans-serif font family override (defaults to `Some(".SystemUIFont")`).
    pub sans_font: Option<SharedString>,
    /// Optional monospace font family override (`None` lets `gpui-kit` probe per OS).
    pub mono_font: Option<SharedString>,
    /// UI scale factor applied to scaled typography helpers (defaults to `1.0`, clamped to `0.75..=2.00`).
    pub ui_scale: f32,
    /// Optional fallback font family list for mixed-script, CJK, or emoji runs (`None` by default).
    pub font_fallbacks: Option<FontFallbacks>,
    /// Whether OpenType tabular numerals (`tnum`) are enabled via [`FontFeatures`] (defaults to `true`).
    pub tabular_nums: bool,
}

impl Default for ThemeTypography {
    fn default() -> Self {
        Self {
            sans_font: Some(".SystemUIFont".into()),
            mono_font: None,
            ui_scale: 1.0,
            font_fallbacks: None,
            tabular_nums: true,
        }
    }
}

impl ThemeTypography {
    /// Minimum supported UI scale factor (`75%`).
    pub const UI_SCALE_MIN: f32 = 0.75;
    /// Maximum supported UI scale factor (`200%`, matching WCAG 2.2 SC 1.4.4).
    pub const UI_SCALE_MAX: f32 = 2.00;

    /// Clamps `scale` to [`Self::UI_SCALE_MIN`]..=[`Self::UI_SCALE_MAX`] (non-finite values map to `1.0`).
    pub fn clamp_ui_scale(scale: f32) -> f32 {
        if scale.is_finite() {
            scale.clamp(Self::UI_SCALE_MIN, Self::UI_SCALE_MAX)
        } else {
            1.0
        }
    }

    /// Returns the clamped effective UI scale factor in `0.75..=2.00`.
    pub fn effective_ui_scale(&self) -> f32 {
        Self::clamp_ui_scale(self.ui_scale)
    }

    /// Scales a logical pixel size by [`Self::effective_ui_scale`].
    pub fn scale(&self, size: Pixels) -> Pixels {
        px(f32::from(size) * self.effective_ui_scale())
    }

    /// Scales a [`TypeToken`]'s logical pixel size by [`Self::effective_ui_scale`].
    pub fn scale_token(&self, token: TypeToken) -> Pixels {
        self.scale(token.size)
    }

    /// Returns the [`FontFeatures`] derived from [`Self::tabular_nums`].
    pub fn font_features(&self) -> FontFeatures {
        if self.tabular_nums {
            FontFeatures(Arc::new(vec![("tnum".to_string(), 1)]))
        } else {
            FontFeatures::default()
        }
    }

    /// Returns a copy of this configuration with [`Self::sans_font`] overridden.
    pub fn with_sans_font(mut self, sans_font: Option<SharedString>) -> Self {
        self.sans_font = sans_font;
        self
    }

    /// Returns a copy of this configuration with [`Self::mono_font`] overridden.
    pub fn with_mono_font(mut self, mono_font: Option<SharedString>) -> Self {
        self.mono_font = mono_font;
        self
    }

    /// Returns a copy of this configuration with [`Self::ui_scale`] clamped to `0.75..=2.00`.
    pub fn with_ui_scale(mut self, ui_scale: f32) -> Self {
        self.ui_scale = Self::clamp_ui_scale(ui_scale);
        self
    }

    /// Returns a copy of this configuration with [`Self::font_fallbacks`] set.
    pub fn with_font_fallbacks(mut self, font_fallbacks: Option<FontFallbacks>) -> Self {
        self.font_fallbacks = font_fallbacks;
        self
    }

    /// Returns a copy of this configuration with [`Self::tabular_nums`] set.
    pub fn with_tabular_nums(mut self, tabular_nums: bool) -> Self {
        self.tabular_nums = tabular_nums;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typography_defaults_are_cross_platform() {
        let typo = ThemeTypography::default();
        assert_eq!(typo.sans_font.as_deref(), Some(".SystemUIFont"));
        assert_eq!(typo.mono_font, None);
        assert_eq!(typo.font_fallbacks, None);
        assert!(typo.tabular_nums);
        assert_eq!(
            typo.font_features().tag_value_list(),
            &[("tnum".to_string(), 1)]
        );
        assert!((typo.ui_scale - 1.0).abs() < 1e-6);
        assert!((f32::from(typo.scale(px(12.0))) - 12.0).abs() < 1e-3);

        let clamped_low = typo.clone().with_ui_scale(0.5);
        assert!((clamped_low.ui_scale - 0.75).abs() < 1e-6);
        let clamped_high = typo.clone().with_ui_scale(2.5);
        assert!((clamped_high.ui_scale - 2.0).abs() < 1e-6);
        let direct_clamp = ThemeTypography {
            ui_scale: 3.0,
            tabular_nums: false,
            ..ThemeTypography::default()
        };
        assert!((f32::from(direct_clamp.scale(px(10.0))) - 20.0).abs() < 1e-3);
        assert!(direct_clamp.font_features().tag_value_list().is_empty());
    }
}
