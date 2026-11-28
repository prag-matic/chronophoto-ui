//! Core semantic palette, preset, backdrop, and accent override types.

use gpui_kit::{Hsla, WindowBackgroundAppearance};

use super::color::RgbaHex;

/// Light/dark polarity for a [`ThemePalette`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteTone {
    /// Dark surface palette.
    Dark,
    /// Light surface palette.
    Light,
}

/// Window backdrop material requested for a [`ThemePalette`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeBackdrop {
    /// Standard opaque surface (`DWMSBT_NONE`).
    Opaque,
    /// Windows 11 Mica material (`DWMSBT_MAINWINDOW`).
    Mica,
    /// Windows 11 Mica Alt material (`DWMSBT_TABBEDWINDOW`).
    MicaAlt,
}

impl ThemeBackdrop {
    /// Converts this backdrop material into GPUI's [`WindowBackgroundAppearance`].
    pub const fn to_window_background(self) -> WindowBackgroundAppearance {
        match self {
            Self::Opaque => WindowBackgroundAppearance::Opaque,
            Self::Mica => WindowBackgroundAppearance::MicaBackdrop,
            Self::MicaAlt => WindowBackgroundAppearance::MicaAltBackdrop,
        }
    }
}

/// Polarity badge displayed on theme preset cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeBadge {
    /// Forced dark theme.
    Dark,
    /// Forced light theme.
    Light,
    /// Follows OS Dark/Light appearance.
    Auto,
}

/// User-facing theme preset metadata shown in theme pickers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemePreset {
    /// Stable persisted identifier.
    pub id: &'static str,
    /// Human-readable display name.
    pub name: &'static str,
    /// Short description shown under the theme name.
    pub description: &'static str,
    /// Polarity badge (`Dark`, `Light`, or `Auto`).
    pub badge: ThemeBadge,
    /// Three opaque `0xRRGGBB` preview swatches.
    pub swatches: [u32; 3],
    /// Whether this preset requests a Windows 11 Mica backdrop.
    pub is_mica: bool,
}

/// Complete domain- and polarity-neutral semantic color palette.
///
/// Marked `#[non_exhaustive]` for `0.2.x` SemVer stability; customize built-in presets via
/// `const fn` [`ThemePalette::with_accent`] and `with_*` helpers.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::palette::{ACCENT_PRESETS, CHRONOPHOTOGRAPHIC, RgbaHex, ThemePalette};
///
/// let custom: ThemePalette = CHRONOPHOTOGRAPHIC
///     .with_id("lab-amber")
///     .with_name("Lab Amber")
///     .with_warning(RgbaHex::rgb(0xFBBF24))
///     .with_accent(&ACCENT_PRESETS[1]);
///
/// assert_eq!(custom.id, "lab-amber");
/// assert_eq!(custom.warning, RgbaHex::rgb(0xFBBF24));
/// assert_eq!(custom.accent, RgbaHex::rgb(ACCENT_PRESETS[1].accent));
/// let _warning_tint = custom.warning_surface();
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ThemePalette {
    /// Stable persisted identifier.
    pub id: &'static str,
    /// Human-readable display name.
    pub name: &'static str,
    /// Short description shown under the theme name.
    pub description: &'static str,
    /// Window backdrop material (`Opaque`, `Mica`, or `MicaAlt`).
    pub backdrop: ThemeBackdrop,
    /// Light/dark mode passed to `gpui_kit::component::Theme`.
    pub tone: PaletteTone,
    /// Custom titlebar fill (`0%` transparent in Mica mode; `chrome_bg` in Opaque mode).
    pub titlebar_bg: RgbaHex,
    /// Structural chrome, navigation rail, and bottom inspector background.
    pub chrome_bg: RgbaHex,
    /// Raised chrome surface for cards, badges, and secondary buttons.
    pub chrome_elevated: RgbaHex,
    /// Hovered chrome surface for buttons, rail rows, and header cells.
    pub chrome_hover: RgbaHex,
    /// Hairline rule inside chrome, inspector, and modal surfaces.
    pub chrome_border: RgbaHex,
    /// Primary text on chrome, titlebar, inspector, and modals.
    pub chrome_text: RgbaHex,
    /// Secondary/muted metadata text on chrome and inspector surfaces.
    pub chrome_muted: RgbaHex,
    /// Main work surface and toolbar background.
    pub surface_bg: RgbaHex,
    /// Recessed modular section/table header background.
    pub surface_header_bg: RgbaHex,
    /// Selected row or item background on the work surface.
    pub surface_selected: RgbaHex,
    /// Hovered row or button background on the work surface.
    pub surface_hover: RgbaHex,
    /// Construction-grid row and column rule on the work surface.
    pub surface_border: RgbaHex,
    /// Primary ink on the work surface.
    pub surface_text: RgbaHex,
    /// Secondary ink on the work surface.
    pub surface_muted: RgbaHex,
    /// Text input field surface background.
    pub input_bg: RgbaHex,
    /// Deep recessed progress/meter track background.
    pub track_bg: RgbaHex,
    /// Backdrop scrim painted behind in-window modal dialogs.
    pub modal_scrim: RgbaHex,
    /// Surface background for in-window modal cards.
    pub modal_bg: RgbaHex,
    /// Surface background for context menus and popovers.
    pub popover_bg: RgbaHex,
    /// Primary accent color (active selection, primary CTAs, live indicators).
    pub accent: RgbaHex,
    /// Primary CTA hover tint.
    pub accent_hover: RgbaHex,
    /// Primary CTA active/pressed tint.
    pub accent_active: RgbaHex,
    /// Foreground text/icon color on primary accent surfaces.
    pub accent_foreground: RgbaHex,
    /// Informational / secondary telemetry status color.
    pub info: RgbaHex,
    /// Success / completed state indicator color.
    pub success: RgbaHex,
    /// Warning / caution state indicator color (independent of accent overrides).
    pub warning: RgbaHex,
    /// High-contrast foreground ink on filled warning surfaces.
    pub warning_foreground: RgbaHex,
    /// Danger / error state indicator color.
    pub danger: RgbaHex,
    /// High-contrast foreground ink on filled danger surfaces.
    pub danger_foreground: RgbaHex,
    /// Disabled control background surface.
    pub disabled_bg: RgbaHex,
    /// Disabled control text and icon foreground.
    pub disabled_text: RgbaHex,
    /// Disabled control hairline border.
    pub disabled_border: RgbaHex,
    /// Focus ring outline color.
    pub focus_ring: RgbaHex,
    /// Elevation shadow color (`0x00000000` disables shadows in High Contrast).
    pub shadow: RgbaHex,
}

impl ThemePalette {
    /// Translucent danger surface tint for alert banners and inline diagnostics.
    pub fn danger_surface(&self) -> Hsla {
        self.danger.hsla().opacity(0.14)
    }

    /// Translucent warning surface tint for caution banners and inline diagnostics.
    pub fn warning_surface(&self) -> Hsla {
        self.warning.hsla().opacity(0.14)
    }
}

/// Optional accent override preset layered over a [`ThemePalette`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccentPreset {
    /// Persisted override identifier.
    pub id: &'static str,
    /// Human-readable display name.
    pub name: &'static str,
    /// Primary accent color (`0xRRGGBB`).
    pub accent: u32,
    /// Hover tint (`0xRRGGBB`).
    pub accent_hover: u32,
    /// Active/pressed tint (`0xRRGGBB`).
    pub accent_active: u32,
    /// Foreground ink on primary accent fills (`0xRRGGBB`).
    pub accent_foreground: u32,
    /// Focus ring outline color (`0xRRGGBB`).
    pub focus_ring: u32,
}
