//! Modal scrims, dialog plates, flush modal footer strips, and shared overlay components.

pub mod modal_backdrop;
pub mod modal_footer;
pub mod modal_plate;

pub use crate::components::shared::{GridTooltip, GridTooltipExt, Kbd, LayerPriority};
pub use modal_backdrop::*;
pub use modal_footer::*;
pub use modal_plate::*;
