//! Domain-free motion primitives for transient pulses, scalar interpolation,
//! and panel/scroll animations.

pub mod micro;
pub mod panel;
#[cfg(test)]
mod panel_tests;
pub mod pulse;
pub mod scalar;

pub use micro::*;
pub use panel::*;
pub use pulse::*;
pub use scalar::*;
