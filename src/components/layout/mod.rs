//! Structural layout headers, key-value rows, brand plates, split sashes, resizable panes,
//! toolbars, status bars, dividers, empty states, and window title bars.

pub mod brand_plate;
pub mod card;
pub mod divider;
pub mod empty_state;
pub mod group_box;
pub mod kv_row;
pub mod pane_bay;
pub mod resizable;
pub mod section_header;
pub mod split_sash;
pub mod status_bar;
pub mod title_bar;
pub mod title_bar_pill;
pub mod toolbar;
pub mod viewport_slot;

pub use brand_plate::*;
pub use card::*;
pub use divider::*;
pub use empty_state::*;
pub use group_box::*;
pub use kv_row::*;
pub use pane_bay::*;
pub use resizable::*;
pub use section_header::*;
pub use split_sash::*;
pub use status_bar::*;
pub use title_bar::*;
pub use title_bar_pill::*;
pub use toolbar::*;
pub use viewport_slot::*;

#[cfg(all(test, feature = "test-support"))]
mod container_tests;
#[cfg(all(test, feature = "test-support"))]
mod gutter_bay_tests;
