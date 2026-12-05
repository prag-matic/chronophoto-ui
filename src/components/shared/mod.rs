//! Shared tone roles, sizing, layer priorities, focus primitives, tooltips, and theme helpers.

pub mod dynamic_popup;
pub mod focus;
pub mod helpers;
pub mod kbd;
pub mod layer;
pub mod roving_focus;
pub mod sizing;
pub mod tones;
pub mod tooltip;

#[cfg(all(test, feature = "test-support"))]
mod roving_focus_tests;
#[cfg(all(test, feature = "test-support"))]
mod shared_tests;
#[cfg(test)]
mod tones_tests;

#[allow(unused_imports)]
pub(crate) use dynamic_popup::DynamicPopup;
pub use focus::FocusRing;
pub use focus::FocusRingStyle;
#[cfg(any(
    feature = "components-actions",
    feature = "components-forms",
    feature = "components-navigation",
    feature = "components-layout",
    feature = "components-overlays"
))]
#[allow(unused_imports)]
pub(crate) use focus::{
    apply_interactive_focus, focus_ring_color, focus_ring_overlay, is_keyboard_focused,
    resolve_focus_handle,
};
pub use helpers::*;
pub use kbd::*;
pub use layer::*;
pub use roving_focus::*;
pub use sizing::*;
pub use tones::*;
pub use tooltip::*;
