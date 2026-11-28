//! Authoring prelude for building Chronophoto-native UI elements in both
//! downstream applications and `chronophoto-ui` itself.
//!
//! Prototype new elements against `use chronophoto_ui::prelude::*;` so they can
//! later be promoted directly into `src/components/<category>/<element>.rs`
//! with minimal or zero import edits.

pub use crate::a11y::{
    A11yExt, A11yNode, Announcement, Announcer, AnnouncerHost, Live, LiveRegion,
};
pub use crate::components::shared::{
    AlertTone, BadgeTone, CellBorder, ClickHandler, CloseHandler, DoubleClickHandler, GridTone,
    MouseDownHandler, NavRowTone, SashResetHandler, SashStepHandler, resolve_mono_font,
    resolve_sans_font,
};
pub use crate::palette::{PaletteTone, RgbaHex, ThemeBackdrop, ThemePalette};
pub use crate::root::{ChronoRootPlugin, init};
pub use crate::theme::{
    ChronoAppExt, ChronoTheme, ThemeTypography, apply_theme, apply_theme_with_accent,
    apply_theme_with_catalog,
};
pub use crate::tokens::{
    ChromeMetrics, DETENT_FLASH_MS, DesignTokens, FOCUS_RING_OFFSET, FOCUS_RING_WIDTH,
    INDICATOR_BAR_WIDTH, MODAL_FOOTER_HEIGHT, MotionMetrics, RADIUS_BADGE, RADIUS_CONTROL,
    RADIUS_MODAL, RadiusScale, SECTION_HEADER_HEIGHT, SPACING_LG, SPACING_MD, SPACING_SM,
    SPACING_XL, SPACING_XS, SpacingScale, TYPE_BODY, TYPE_DISPLAY, TYPE_HEADER, TYPE_HEADING,
    TYPE_MICRO, TYPE_ROW_PRIMARY, TypeScale, TypeToken,
};
pub use gpui_kit::assets::{IconName, IconNamed};
pub use gpui_kit::component::Icon;
pub use gpui_kit::component::tooltip::Tooltip;
pub use gpui_kit::prelude::FluentBuilder;
pub use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, Entity, FocusHandle, FontWeight, Hsla,
    InteractiveElement, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, ParentElement,
    Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window,
    WindowAppearance, div, px, relative, svg,
};
