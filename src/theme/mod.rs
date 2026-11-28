//! GPUI global theme state (`ChronoTheme`), typography configuration, and `gpui_kit::component::Theme` synchronization.

mod sync;
mod typography;

pub use typography::ThemeTypography;

use gpui_kit::{App, Global, SharedString, WindowAppearance};

use crate::palette::{ThemeCatalog, ThemePalette};
use crate::tokens::DesignTokens;

/// GPUI [`Global`] holding the active resolved [`ThemePalette`], [`ThemeTypography`],
/// and [`DesignTokens`].
#[derive(Debug, Clone)]
pub struct ChronoTheme {
    /// Active semantic color palette.
    pub palette: ThemePalette,
    /// Active typography and UI scale settings.
    pub typography: ThemeTypography,
    /// Active spacing, type-scale, radius, and chrome metrics.
    pub tokens: DesignTokens,
}

impl Global for ChronoTheme {}

impl ChronoTheme {
    /// Constructs a [`ChronoTheme`] from a resolved palette, typography settings, and default tokens.
    pub const fn new(palette: ThemePalette, typography: ThemeTypography) -> Self {
        Self::with_tokens(palette, typography, DesignTokens::CHRONO_DEFAULT)
    }

    /// Constructs a [`ChronoTheme`] with explicit [`DesignTokens`].
    pub const fn with_tokens(
        palette: ThemePalette,
        typography: ThemeTypography,
        tokens: DesignTokens,
    ) -> Self {
        Self {
            palette,
            typography,
            tokens,
        }
    }

    /// Returns a reference to the active [`ChronoTheme`] global.
    #[inline(always)]
    pub fn global(cx: &App) -> &Self {
        cx.global::<Self>()
    }

    /// Resolves the active UI sans-serif font family from [`Self::typography`] or
    /// `gpui_kit::component::Theme`.
    pub fn resolve_sans_font(&self, cx: &App) -> SharedString {
        if let Some(ref font) = self.typography.sans_font {
            return font.clone();
        }
        if let Some(theme) = cx.try_global::<gpui_kit::component::Theme>() {
            return theme.font_family.clone();
        }
        ".SystemUIFont".into()
    }

    /// Resolves the active monospace font family from [`Self::typography`] or
    /// `gpui_kit::component::Theme`.
    pub fn resolve_mono_font(&self, cx: &App) -> SharedString {
        if let Some(ref font) = self.typography.mono_font {
            return font.clone();
        }
        if let Some(theme) = cx.try_global::<gpui_kit::component::Theme>() {
            return theme.mono_font_family.clone();
        }
        "monospace".into()
    }

    /// Applies `palette` and `typography` to [`ChronoTheme`], preserving active [`DesignTokens`]
    /// if already initialized, and synchronizes `gpui_kit::component::Theme`.
    pub fn apply(palette: ThemePalette, typography: ThemeTypography, cx: &mut App) {
        let tokens = cx
            .try_global::<Self>()
            .map(|c| c.tokens)
            .unwrap_or_default();
        Self::apply_with_tokens(palette, typography, tokens, cx);
    }

    /// Applies `palette`, `typography`, and `tokens` to [`ChronoTheme`] and synchronizes
    /// `gpui_kit::component::Theme` via `Theme::change` followed by `Theme::update`.
    pub fn apply_with_tokens(
        palette: ThemePalette,
        typography: ThemeTypography,
        tokens: DesignTokens,
        cx: &mut App,
    ) {
        cx.set_global(Self::with_tokens(palette, typography.clone(), tokens));
        sync::sync_gpui_kit_theme(palette, &typography, tokens, cx);
    }
}

/// Extension trait on [`App`] for ergonomic access to [`ChronoTheme`] and font resolution.
pub trait ChronoAppExt {
    /// Returns the active [`ChronoTheme`] global.
    fn chrono(&self) -> &ChronoTheme;

    /// Resolves the active monospace font family for element styling.
    fn chrono_mono_font(&self) -> SharedString;

    /// Resolves the active UI sans-serif font family for element styling.
    fn chrono_sans_font(&self) -> SharedString;
}

impl ChronoAppExt for App {
    #[inline(always)]
    fn chrono(&self) -> &ChronoTheme {
        ChronoTheme::global(self)
    }

    #[inline(always)]
    fn chrono_mono_font(&self) -> SharedString {
        self.chrono().resolve_mono_font(self)
    }

    #[inline(always)]
    fn chrono_sans_font(&self) -> SharedString {
        self.chrono().resolve_sans_font(self)
    }
}

/// Applies an already-resolved [`ThemePalette`] via [`ChronoTheme::apply`],
/// preserving the active [`ThemeTypography`] and [`DesignTokens`] if already initialized.
pub fn apply_palette(palette: ThemePalette, cx: &mut App) -> ThemePalette {
    let typography = cx
        .try_global::<ChronoTheme>()
        .map(|c| c.typography.clone())
        .unwrap_or_default();
    ChronoTheme::apply(palette, typography, cx);
    palette
}

/// Resolves `id` against a caller-supplied [`ThemeCatalog`] with an optional accent override
/// and applies it via [`ChronoTheme::apply`].
///
/// Preserves active [`ThemeTypography`] and [`DesignTokens`] if [`ChronoTheme`] is already initialized.
pub fn apply_theme_with_catalog(
    catalog: &ThemeCatalog<'_>,
    id: &str,
    accent_override: Option<&str>,
    os_appearance: WindowAppearance,
    mica_available: bool,
    cx: &mut App,
) -> ThemePalette {
    let palette = catalog.resolve_palette(id, accent_override, os_appearance, mica_available);
    apply_palette(palette, cx)
}

/// Resolves `id` with an optional accent override and applies it via [`ChronoTheme::apply`].
///
/// Preserves the active [`ThemeTypography`] and [`DesignTokens`] if [`ChronoTheme`] is already initialized.
pub fn apply_theme_with_accent(
    id: &str,
    accent_override: Option<&str>,
    os_appearance: WindowAppearance,
    mica_available: bool,
    cx: &mut App,
) -> ThemePalette {
    apply_theme_with_catalog(
        &ThemeCatalog::new(),
        id,
        accent_override,
        os_appearance,
        mica_available,
        cx,
    )
}

/// Resolves `id` without an accent override and applies it via [`ChronoTheme::apply`].
pub fn apply_theme(
    id: &str,
    os_appearance: WindowAppearance,
    mica_available: bool,
    cx: &mut App,
) -> ThemePalette {
    apply_theme_with_accent(id, None, os_appearance, mica_available, cx)
}
