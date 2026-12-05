//! Extensible runtime design-token bundles for spacing, typography, radii, chrome, and motion.
//!
//! Downstream applications can pass [`DesignTokens::CHRONO_DEFAULT`], [`DesignTokens::COMPACT`],
//! or construct custom [`DesignTokens`] overrides on [`crate::theme::ChronoTheme`] via `const fn`
//! `with_*` helpers without modifying library components.

use gpui_kit::{FontWeight, Pixels, px};

use super::{
    DETENT_FLASH_MS, FOCUS_RING_OFFSET, FOCUS_RING_WIDTH, INDICATOR_BAR_WIDTH, MODAL_FOOTER_HEIGHT,
    MOTION_MICRO_MS, MOTION_OVERLAY_MS, MOTION_STATE_MS, RADIUS_BADGE, RADIUS_CONTROL,
    RADIUS_MODAL, SECTION_HEADER_HEIGHT, SPACING_LG, SPACING_MD, SPACING_SM, SPACING_XL,
    SPACING_XS, TYPE_BODY, TYPE_DISPLAY, TYPE_HEADER, TYPE_HEADING, TYPE_MICRO, TYPE_ROW_PRIMARY,
};

/// Spacing scale tokens in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct SpacingScale {
    /// Extra-small spacing (`4px` default).
    pub xs: Pixels,
    /// Small spacing (`8px` default).
    pub sm: Pixels,
    /// Medium spacing (`12px` default).
    pub md: Pixels,
    /// Large spacing (`16px` default).
    pub lg: Pixels,
    /// Extra-large spacing (`20px` default).
    pub xl: Pixels,
}

impl Default for SpacingScale {
    fn default() -> Self {
        DesignTokens::CHRONO_DEFAULT.spacing
    }
}

/// Complete typography token specifying font size, line-height multiplier, weight, and tracking.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct TypeToken {
    /// Font size in logical pixels.
    pub size: Pixels,
    /// Unitless line-height multiplier (for example `1.33` or `1.27`).
    pub line_height: f32,
    /// Font weight (`400` normal, `600` semibold, `700` bold).
    pub weight: FontWeight,
    /// Letter spacing in `em` units (`0.0` or `0.02`).
    pub letter_spacing_em: f32,
}

impl Default for TypeToken {
    fn default() -> Self {
        DesignTokens::CHRONO_DEFAULT.typography.body
    }
}

/// Typography scale tokens matching `DESIGN.md` frontmatter.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct TypeScale {
    /// Display role token (`18px`, `1.33`, `700`, `0em`).
    pub display: TypeToken,
    /// Heading role token (`15px`, `1.33`, `700`, `0em`).
    pub heading: TypeToken,
    /// Primary table-row token (`13.5px`, `1.33`, `600`, `0em`).
    pub row_primary: TypeToken,
    /// Standard body token (`12px`, `1.33`, `400`, `0em`).
    pub body: TypeToken,
    /// Micro / tabular telemetry token (`11px`, `1.27`, `400`, `0em`).
    pub micro: TypeToken,
    /// Uppercase section/column header token (`10.5px`, `1.33`, `600`, `0.02em`).
    pub header: TypeToken,
}

impl Default for TypeScale {
    fn default() -> Self {
        DesignTokens::CHRONO_DEFAULT.typography
    }
}

/// Corner radius tokens in logical pixels (`0px` across all strict cell surfaces).
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct RadiusScale {
    /// Badge corner radius (`0px` default).
    pub badge: Pixels,
    /// Control and button corner radius (`0px` default).
    pub control: Pixels,
    /// Modal plate corner radius (`0px` default).
    pub modal: Pixels,
}

impl Default for RadiusScale {
    fn default() -> Self {
        DesignTokens::CHRONO_DEFAULT.radii
    }
}

/// Structural chrome metric tokens in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct ChromeMetrics {
    /// Standard height for modular section headers (`28px` default).
    pub section_header_height: Pixels,
    /// Standard height for flush modal footers (`34px` default).
    pub modal_footer_height: Pixels,
    /// Width of vertical active/selection indicator bars (`3px` default).
    pub indicator_bar_width: Pixels,
    /// Keyboard focus ring stroke width (`2px` default per WCAG 2.2 SC 2.4.13).
    pub focus_ring_width: Pixels,
    /// Keyboard focus ring offset (`0px` default).
    pub focus_ring_offset: Pixels,
}

impl Default for ChromeMetrics {
    fn default() -> Self {
        DesignTokens::CHRONO_DEFAULT.chrome
    }
}

/// Motion timing tokens.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct MotionMetrics {
    /// Duration in milliseconds for magnetic split-sash detent flashes (`240ms` default).
    pub detent_flash_ms: f32,
    /// Duration in milliseconds for immediate tactile micro-interactions (`100ms` default).
    pub micro_ms: u64,
    /// Duration in milliseconds for routine state transitions (`160ms` default).
    pub state_ms: u64,
    /// Duration in milliseconds for overlay and disclosure entrances (`180ms` default).
    pub overlay_ms: u64,
}

impl Default for MotionMetrics {
    fn default() -> Self {
        DesignTokens::CHRONO_DEFAULT.motion
    }
}

/// Complete, copyable design-token bundle carried by [`crate::theme::ChronoTheme`].
///
/// Marked `#[non_exhaustive]` for `0.2.x` SemVer stability; customize [`Self::CHRONO_DEFAULT`]
/// or [`Self::COMPACT`] using `const fn` `with_*` helpers.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::gpui_kit::px;
/// use chronophoto_ui::tokens::{DesignTokens, TYPE_BODY};
///
/// let tokens = DesignTokens::CHRONO_DEFAULT
///     .with_spacing(DesignTokens::COMPACT.spacing)
///     .with_chrome(
///         DesignTokens::CHRONO_DEFAULT
///             .chrome
///             .with_focus_ring_width(px(3.0)),
///     );
///
/// assert_eq!(tokens.spacing.md, px(10.0));
/// assert_eq!(tokens.chrome.focus_ring_width, px(3.0));
/// assert_eq!(tokens.typography.body.size, TYPE_BODY);
/// assert!((tokens.typography.header.letter_spacing_em - 0.02).abs() < 1e-6);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct DesignTokens {
    /// Spacing scale tokens.
    pub spacing: SpacingScale,
    /// Typography scale tokens.
    pub typography: TypeScale,
    /// Corner radius tokens.
    pub radii: RadiusScale,
    /// Structural chrome geometry tokens.
    pub chrome: ChromeMetrics,
    /// Motion timing tokens.
    pub motion: MotionMetrics,
}

impl DesignTokens {
    /// Canonical Chronophotographic Interval Plate tokens matching `DESIGN.md`.
    pub const CHRONO_DEFAULT: Self = Self {
        spacing: SpacingScale {
            xs: SPACING_XS,
            sm: SPACING_SM,
            md: SPACING_MD,
            lg: SPACING_LG,
            xl: SPACING_XL,
        },
        typography: TypeScale {
            display: TypeToken::new(TYPE_DISPLAY, 1.33, FontWeight::BOLD, 0.0),
            heading: TypeToken::new(TYPE_HEADING, 1.33, FontWeight::BOLD, 0.0),
            row_primary: TypeToken::new(TYPE_ROW_PRIMARY, 1.33, FontWeight::SEMIBOLD, 0.0),
            body: TypeToken::new(TYPE_BODY, 1.33, FontWeight::NORMAL, 0.0),
            micro: TypeToken::new(TYPE_MICRO, 1.27, FontWeight::NORMAL, 0.0),
            header: TypeToken::new(TYPE_HEADER, 1.33, FontWeight::SEMIBOLD, 0.02),
        },
        radii: RadiusScale {
            badge: RADIUS_BADGE,
            control: RADIUS_CONTROL,
            modal: RADIUS_MODAL,
        },
        chrome: ChromeMetrics {
            section_header_height: SECTION_HEADER_HEIGHT,
            modal_footer_height: MODAL_FOOTER_HEIGHT,
            indicator_bar_width: INDICATOR_BAR_WIDTH,
            focus_ring_width: FOCUS_RING_WIDTH,
            focus_ring_offset: FOCUS_RING_OFFSET,
        },
        motion: MotionMetrics {
            detent_flash_ms: DETENT_FLASH_MS,
            micro_ms: MOTION_MICRO_MS,
            state_ms: MOTION_STATE_MS,
            overlay_ms: MOTION_OVERLAY_MS,
        },
    };

    /// High-density telemetry variant with tighter spacing and chrome heights.
    pub const COMPACT: Self = Self {
        spacing: SpacingScale {
            xs: px(2.0),
            sm: px(6.0),
            md: px(10.0),
            lg: px(12.0),
            xl: px(16.0),
        },
        typography: Self::CHRONO_DEFAULT.typography,
        radii: Self::CHRONO_DEFAULT.radii,
        chrome: ChromeMetrics {
            section_header_height: px(24.0),
            modal_footer_height: px(30.0),
            indicator_bar_width: px(3.0),
            focus_ring_width: FOCUS_RING_WIDTH,
            focus_ring_offset: FOCUS_RING_OFFSET,
        },
        motion: Self::CHRONO_DEFAULT.motion,
    };
}

impl Default for DesignTokens {
    fn default() -> Self {
        Self::CHRONO_DEFAULT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_tokens_match_baseline_constants() {
        let tokens = DesignTokens::default();
        assert_eq!(tokens, DesignTokens::CHRONO_DEFAULT);
        assert_eq!(tokens.radii.badge, RADIUS_BADGE);
        assert_eq!(tokens.radii.control, RADIUS_CONTROL);
        assert_eq!(tokens.radii.modal, RADIUS_MODAL);
        assert_eq!(tokens.chrome.section_header_height, SECTION_HEADER_HEIGHT);
        assert_eq!(tokens.chrome.modal_footer_height, MODAL_FOOTER_HEIGHT);
        assert_eq!(tokens.chrome.indicator_bar_width, INDICATOR_BAR_WIDTH);
        assert_eq!(tokens.chrome.focus_ring_width, FOCUS_RING_WIDTH);
        assert_eq!(tokens.chrome.focus_ring_offset, FOCUS_RING_OFFSET);
        assert_eq!(tokens.typography.display.size, TYPE_DISPLAY);
        assert_eq!(tokens.typography.header.weight, FontWeight::SEMIBOLD);
    }

    #[test]
    fn compact_preset_tightens_chrome_and_spacing() {
        assert!(
            f32::from(DesignTokens::COMPACT.chrome.section_header_height)
                < f32::from(DesignTokens::CHRONO_DEFAULT.chrome.section_header_height)
        );
        assert!(
            f32::from(DesignTokens::COMPACT.spacing.md)
                < f32::from(DesignTokens::CHRONO_DEFAULT.spacing.md)
        );
    }
}
