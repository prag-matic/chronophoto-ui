//! Control sizing tokens (`ControlSize`) and the [`ControlSized`] builder trait.

use gpui_kit::{Pixels, px};

use crate::theme::ChronoTheme;
use crate::tokens::{DesignTokens, TypeToken};

/// Minimum WCAG 2.2 SC 2.5.8 target size floor (`24px`) for interactive controls.
pub const INTERACTIVE_TARGET_FLOOR: Pixels = px(24.0);

/// Uniform density preset for interactive and layout controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ControlSize {
    /// Dense compact control (`24px` interactive floor).
    Sm,
    /// Default control height (`28px` standard, `24px` under `DesignTokens::COMPACT`).
    #[default]
    Md,
    /// Spacious control height (`34px` standard, `30px` under `DesignTokens::COMPACT`).
    Lg,
}

impl ControlSize {
    /// Resolves the unscaled logical pixel height from `tokens`, clamped to the `24px`
    /// interactive hit-target floor.
    pub fn height(self, tokens: &DesignTokens) -> Pixels {
        let raw = match self {
            Self::Sm => tokens.chrome.section_header_height - px(4.0),
            Self::Md => tokens.chrome.section_header_height,
            Self::Lg => tokens.chrome.modal_footer_height,
        };
        raw.max(INTERACTIVE_TARGET_FLOOR)
    }

    /// Resolves the `ui_scale`-adjusted height from `chrono`, enforcing the scaled `24px`
    /// interactive floor.
    pub fn scaled_height(self, chrono: &ChronoTheme) -> Pixels {
        chrono.typography.scale(self.height(&chrono.tokens))
    }

    /// Resolves the horizontal padding token for this control size.
    pub const fn horizontal_padding(self, tokens: &DesignTokens) -> Pixels {
        match self {
            Self::Sm => tokens.spacing.sm,
            Self::Md => tokens.spacing.md,
            Self::Lg => tokens.spacing.lg,
        }
    }

    /// Resolves the [`TypeToken`] paired with this control size.
    pub const fn type_token(self, tokens: &DesignTokens) -> TypeToken {
        match self {
            Self::Sm | Self::Md => tokens.typography.micro,
            Self::Lg => tokens.typography.body,
        }
    }

    /// Resolves the logical icon size for this control size.
    pub const fn icon_size(self) -> Pixels {
        match self {
            Self::Sm => px(12.0),
            Self::Md => px(14.0),
            Self::Lg => px(16.0),
        }
    }

    /// Resolves the height for non-interactive status pills/badges (`20px` for `Sm`).
    pub fn badge_height(self, tokens: &DesignTokens) -> Pixels {
        match self {
            Self::Sm => (tokens.chrome.section_header_height - px(8.0)).max(px(20.0)),
            Self::Md => tokens.chrome.section_header_height - px(4.0),
            Self::Lg => tokens.chrome.section_header_height,
        }
    }
}

/// Uniform control density trait implemented by sized components.
///
/// Uses `.control_size(...)`, `.sm()`, `.md()`, and `.lg()` to avoid colliding with
/// `gpui_kit::Styled::size` or `GridStatusDot::size`.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
///
/// struct SampleControl(ControlSize);
///
/// impl ControlSized for SampleControl {
///     fn control_size(mut self, size: ControlSize) -> Self {
///         self.0 = size;
///         self
///     }
/// }
///
/// assert_eq!(SampleControl(ControlSize::Md).sm().0, ControlSize::Sm);
/// assert_eq!(SampleControl(ControlSize::Sm).lg().0, ControlSize::Lg);
/// assert_eq!(
///     ControlSize::Sm.height(&DesignTokens::COMPACT),
///     px(24.0)
/// );
/// ```
pub trait ControlSized: Sized {
    /// Sets the [`ControlSize`] density variant.
    fn control_size(self, size: ControlSize) -> Self;

    /// Selects [`ControlSize::Sm`].
    fn sm(self) -> Self {
        self.control_size(ControlSize::Sm)
    }

    /// Selects [`ControlSize::Md`].
    fn md(self) -> Self {
        self.control_size(ControlSize::Md)
    }

    /// Selects [`ControlSize::Lg`].
    fn lg(self) -> Self {
        self.control_size(ControlSize::Lg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_size_maps_design_tokens_with_24px_floor() {
        assert_eq!(ControlSize::default(), ControlSize::Md);

        let def = &DesignTokens::CHRONO_DEFAULT;
        assert_eq!(ControlSize::Sm.height(def), px(24.0));
        assert_eq!(ControlSize::Md.height(def), px(28.0));
        assert_eq!(ControlSize::Lg.height(def), px(34.0));

        let compact = &DesignTokens::COMPACT;
        assert_eq!(ControlSize::Sm.height(compact), px(24.0));
        assert_eq!(ControlSize::Md.height(compact), px(24.0));
        assert_eq!(ControlSize::Lg.height(compact), px(30.0));

        assert_eq!(ControlSize::Sm.badge_height(def), px(20.0));
        assert_eq!(ControlSize::Sm.badge_height(compact), px(20.0));
    }
}
