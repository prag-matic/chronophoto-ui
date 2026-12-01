//! Chronophotographic Interval Plate design system for GPUI and GPUI Kit.

#![deny(missing_docs)]

pub use gpui_kit;
#[doc(hidden)]
pub use gpui_kit as gpui;

pub mod a11y;
pub mod assets;
pub mod components;
pub mod motion;
pub mod palette;
pub mod platform;
pub mod prelude;
pub mod root;
pub mod theme;
pub mod tokens;

#[cfg(feature = "components-feedback")]
pub use root::ChronoToastExt;
pub use root::{ChronoRootPlugin, init};
