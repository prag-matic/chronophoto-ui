//! Semantic tone and border enums for Chronophoto components.

use gpui_kit::assets::IconName;
use gpui_kit::{FontWeight, Hsla};

use crate::palette::ThemePalette;

/// Surface polarity and semantic emphasis for Table-Grid Cell components.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum GridTone {
    /// Work-surface header/toolbar tone (`surface_header_bg`, `surface_text`, `surface_border`).
    Surface,
    /// Subtle row-inline work-surface tone (`surface_header_bg` at 45% opacity, `surface_border`).
    SurfaceSubtle,
    /// Structural chrome, navigation rail, and modal tone (`chrome_elevated`, `chrome_text`, `chrome_border`).
    #[default]
    Chrome,
    /// High-emphasis primary action cell (`accent` fill at rest, `accent_foreground` ink).
    Primary,
    /// Destructive action cell (`danger` ink at rest, `danger` fill on hover).
    Danger,
}

impl GridTone {
    /// Returns the `1px` construction-grid border color for this tone.
    pub fn border_color(self, palette: &ThemePalette) -> Hsla {
        match self {
            Self::Surface | Self::SurfaceSubtle => palette.surface_border.hsla(),
            Self::Chrome | Self::Primary | Self::Danger => palette.chrome_border.hsla(),
        }
    }

    /// Returns the resting background fill for this tone.
    pub fn rest_bg(self, palette: &ThemePalette) -> Hsla {
        match self {
            Self::Surface => palette.surface_header_bg.hsla(),
            Self::SurfaceSubtle => palette.surface_header_bg.hsla().opacity(0.45),
            Self::Chrome | Self::Danger => palette.chrome_elevated.hsla(),
            Self::Primary => palette.accent.hsla(),
        }
    }

    /// Returns the resting text/icon foreground color for this tone.
    pub fn rest_fg(self, palette: &ThemePalette) -> Hsla {
        match self {
            Self::Surface | Self::SurfaceSubtle => palette.surface_text.hsla(),
            Self::Chrome => palette.chrome_text.hsla(),
            Self::Primary => palette.accent_foreground.hsla(),
            Self::Danger => palette.danger.hsla(),
        }
    }

    /// Returns the hovered background fill for this tone.
    pub fn hover_bg(self, palette: &ThemePalette) -> Hsla {
        match self {
            Self::Surface | Self::SurfaceSubtle | Self::Chrome => palette.accent.hsla(),
            Self::Primary => palette.accent_hover.hsla(),
            Self::Danger => palette.danger.hsla(),
        }
    }

    /// Returns the hovered text/icon foreground color for this tone.
    pub fn hover_fg(self, palette: &ThemePalette) -> Hsla {
        match self {
            Self::Surface | Self::SurfaceSubtle | Self::Chrome | Self::Primary => {
                palette.accent_foreground.hsla()
            }
            Self::Danger => palette.danger_foreground.hsla(),
        }
    }

    /// Returns the recessed header/label background fill for this tone.
    pub fn header_bg(self, palette: &ThemePalette) -> Hsla {
        match self {
            Self::Surface | Self::SurfaceSubtle => palette.surface_header_bg.hsla(),
            Self::Chrome | Self::Primary | Self::Danger => palette.chrome_elevated.hsla(),
        }
    }

    /// Returns the muted header/label foreground color for this tone.
    pub fn muted_fg(self, palette: &ThemePalette) -> Hsla {
        match self {
            Self::Surface | Self::SurfaceSubtle => palette.surface_muted.hsla(),
            Self::Chrome | Self::Primary | Self::Danger => palette.chrome_muted.hsla(),
        }
    }

    /// Returns the default value-cell background fill for key-value rows of this tone.
    pub fn kv_value_bg(self, palette: &ThemePalette) -> Hsla {
        match self {
            Self::Surface | Self::SurfaceSubtle => palette.surface_bg.hsla(),
            Self::Chrome | Self::Primary | Self::Danger => Hsla::transparent_black(),
        }
    }
}

/// Which vertical `1px` cell dividers to draw on a [`crate::components::actions::GridCellButton`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CellBorder {
    /// No vertical dividers.
    #[default]
    None,
    /// `1px` logical start divider only (left in LTR, right in RTL).
    Start,
    /// `1px` logical end divider only (right in LTR, left in RTL).
    End,
    /// Both `1px` start and end dividers.
    Both,
}

impl CellBorder {
    /// Returns `true` when the logical start `1px` border should be rendered.
    pub const fn has_start(self) -> bool {
        matches!(self, Self::Start | Self::Both)
    }

    /// Returns `true` when the logical end `1px` border should be rendered.
    pub const fn has_end(self) -> bool {
        matches!(self, Self::End | Self::Both)
    }
}

/// Semantic emphasis for a stamped monospace [`crate::components::indicators::GridBadge`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum BadgeTone {
    /// Standard neutral badge (`chrome_text` on `chrome_elevated`, `chrome_border`).
    #[default]
    Neutral,
    /// Muted metadata badge (`chrome_muted` on `chrome_elevated`, `chrome_border`).
    Muted,
    /// Active / highlighted badge (`accent` ink and border).
    Accent,
    /// Verified / completed badge (`success` ink and border).
    Success,
    /// Caution / warning badge (`warning` ink and border).
    Warning,
    /// Error / mismatch badge (`danger` ink and border).
    Danger,
}

impl BadgeTone {
    /// Returns the border color for this badge tone.
    pub fn border_color(self, palette: &ThemePalette) -> Hsla {
        match self {
            Self::Neutral | Self::Muted => palette.chrome_border.hsla(),
            Self::Accent => palette.accent.hsla(),
            Self::Success => palette.success.hsla(),
            Self::Warning => palette.warning.hsla(),
            Self::Danger => palette.danger.hsla(),
        }
    }

    /// Returns the text color for this badge tone.
    pub fn text_color(self, palette: &ThemePalette) -> Hsla {
        match self {
            Self::Neutral => palette.chrome_text.hsla(),
            Self::Muted => palette.chrome_muted.hsla(),
            Self::Accent => palette.accent.hsla(),
            Self::Success => palette.success.hsla(),
            Self::Warning => palette.warning.hsla(),
            Self::Danger => palette.danger.hsla(),
        }
    }

    /// Returns the font weight for this badge tone.
    pub const fn font_weight(self) -> FontWeight {
        match self {
            Self::Neutral | Self::Muted => FontWeight::MEDIUM,
            Self::Accent | Self::Success | Self::Warning | Self::Danger => FontWeight::SEMIBOLD,
        }
    }
}

/// Surface polarity for a vertical navigation row in [`crate::components::navigation::GridNavRow`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum NavRowTone {
    /// Chrome rail (`chrome_elevated` selected and hovered).
    #[default]
    Chrome,
    /// Work-surface selection rail (`surface_selected` selected, `surface_hover` hovered).
    SurfaceSelection,
}

impl NavRowTone {
    /// Returns the background fill when the navigation row is selected.
    pub fn selected_bg(self, palette: &ThemePalette) -> Hsla {
        match self {
            Self::Chrome => palette.chrome_elevated.hsla(),
            Self::SurfaceSelection => palette.surface_selected.hsla(),
        }
    }

    /// Returns the background fill when the navigation row is hovered.
    pub fn hover_bg(self, palette: &ThemePalette) -> Hsla {
        palette.surface_hover.hsla()
    }

    /// Returns the foreground text color for this navigation tone and selection state.
    pub fn text_color(self, palette: &ThemePalette, selected: bool) -> Hsla {
        match (self, selected) {
            (Self::Chrome, true) => palette.chrome_text.hsla(),
            (Self::Chrome, false) => palette.chrome_muted.hsla(),
            (Self::SurfaceSelection, true) => palette.surface_text.hsla(),
            (Self::SurfaceSelection, false) => palette.surface_muted.hsla(),
        }
    }

    /// Returns the muted icon color for unselected rows of this navigation tone.
    pub fn muted_icon_color(self, palette: &ThemePalette) -> Hsla {
        if matches!(self, Self::Chrome) {
            palette.chrome_muted.hsla()
        } else {
            palette.surface_muted.hsla()
        }
    }

    /// Returns the row divider border color for this navigation tone.
    pub fn border_color(self, palette: &ThemePalette) -> Hsla {
        if matches!(self, Self::Chrome) {
            palette.chrome_border.hsla()
        } else {
            palette.surface_border.hsla()
        }
    }
}

/// Semantic emphasis for an [`crate::components::indicators::AlertBanner`] strip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum AlertTone {
    /// Error / failure diagnostic strip (`danger`).
    #[default]
    Danger,
    /// Caution / warning diagnostic strip (`warning`).
    Warning,
    /// Positive confirmation strip (`success`).
    Success,
    /// Informational diagnostic strip (`info`).
    Info,
    /// Highlighted notice strip (`accent`).
    Accent,
}

impl AlertTone {
    /// Returns the translucent strip background fill.
    pub fn surface_bg(self, palette: &ThemePalette) -> Hsla {
        match self {
            Self::Danger => palette.danger_surface(),
            Self::Warning => palette.warning_surface(),
            Self::Success => palette.success.hsla().opacity(0.14),
            Self::Info => palette.info.hsla().opacity(0.14),
            Self::Accent => palette.accent.hsla().opacity(0.14),
        }
    }

    /// Returns the border and icon accent color for this alert tone.
    pub fn accent_color(self, palette: &ThemePalette) -> Hsla {
        match self {
            Self::Danger => palette.danger.hsla(),
            Self::Warning => palette.warning.hsla(),
            Self::Success => palette.success.hsla(),
            Self::Info => palette.info.hsla(),
            Self::Accent => palette.accent.hsla(),
        }
    }

    /// Returns the resting background fill for an action cell inside this alert strip.
    pub fn action_rest_bg(self, palette: &ThemePalette) -> Hsla {
        self.accent_color(palette).opacity(0.08)
    }

    /// Returns the hovered background fill for an action cell inside this alert strip.
    pub fn action_hover_bg(self, palette: &ThemePalette) -> Hsla {
        self.accent_color(palette).opacity(0.18)
    }

    /// Returns the default Lucide icon for this alert tone.
    pub const fn default_icon(self) -> IconName {
        match self {
            Self::Danger | Self::Warning => IconName::TriangleAlert,
            Self::Success => IconName::CircleCheck,
            Self::Info | Self::Accent => IconName::Info,
        }
    }
}
