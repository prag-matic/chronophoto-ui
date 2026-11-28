//! Shared tone roles, event callback aliases, and theme helpers used across component modules.

pub mod helpers;
pub mod tones;
#[cfg(test)]
mod tones_tests;

pub use helpers::*;
pub use tones::*;
