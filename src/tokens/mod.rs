//! Pure-Rust design tokens for spacing, typography scale, radii, structural chrome,
//! and extensible [`DesignTokens`] bundles.

mod builders;
pub mod style;

#[cfg(test)]
mod drift_tests;

pub use style::*;

use gpui_kit::{Pixels, px};

/// Extra-small spacing token (`4px`).
pub const SPACING_XS: Pixels = px(4.0);
/// Small spacing token (`8px`).
pub const SPACING_SM: Pixels = px(8.0);
/// Medium spacing token (`12px`).
pub const SPACING_MD: Pixels = px(12.0);
/// Large spacing token (`16px`).
pub const SPACING_LG: Pixels = px(16.0);
/// Extra-large spacing token (`20px`).
pub const SPACING_XL: Pixels = px(20.0);

/// Display role font size (`18px`).
pub const TYPE_DISPLAY: Pixels = px(18.0);
/// Heading role font size (`15px`).
pub const TYPE_HEADING: Pixels = px(15.0);
/// Primary table-row font size (`13.5px`).
pub const TYPE_ROW_PRIMARY: Pixels = px(13.5);
/// Standard body font size (`12px`).
pub const TYPE_BODY: Pixels = px(12.0);
/// Micro / tabular telemetry font size (`11px`).
pub const TYPE_MICRO: Pixels = px(11.0);
/// Uppercase section/column header font size (`10.5px`).
pub const TYPE_HEADER: Pixels = px(10.5);

/// Corner radius for compact badges and tags (`0px` sharp instrument cells).
pub const RADIUS_BADGE: Pixels = px(0.0);
/// Corner radius for buttons, inputs, and controls (`0px` sharp instrument cells).
pub const RADIUS_CONTROL: Pixels = px(0.0);
/// Corner radius for modal plates (`0px` sharp instrument plates).
pub const RADIUS_MODAL: Pixels = px(0.0);

/// Standard height for modular section and table headers (`28px`).
pub const SECTION_HEADER_HEIGHT: Pixels = px(28.0);
/// Standard height for flush modal footer action strips (`34px`).
pub const MODAL_FOOTER_HEIGHT: Pixels = px(34.0);
/// Width of the vertical selection indicator bar (`3px`).
pub const INDICATOR_BAR_WIDTH: Pixels = px(3.0);
/// Keyboard focus ring stroke width (`2px` per WCAG 2.2 SC 2.4.13).
pub const FOCUS_RING_WIDTH: Pixels = px(2.0);
/// Keyboard focus ring offset (`0px`).
pub const FOCUS_RING_OFFSET: Pixels = px(0.0);

/// Duration in milliseconds for magnetic split-sash detent flashes.
pub const DETENT_FLASH_MS: f32 = 240.0;
/// Duration in milliseconds for immediate tactile micro-interactions (focus lock, checkbox, detent).
pub const MOTION_MICRO_MS: u64 = 100;
/// Duration in milliseconds for routine state transitions (switch shuttle, segmented bar, nav rail).
pub const MOTION_STATE_MS: u64 = 160;
/// Duration in milliseconds for overlay and disclosure entrances (modal, alert, accordion).
pub const MOTION_OVERLAY_MS: u64 = 180;
