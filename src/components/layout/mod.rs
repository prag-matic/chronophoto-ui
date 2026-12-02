//! Structural layout headers, key-value rows, brand plates, split sashes, resizable panes,
//! toolbars, status bars, dividers, empty states, and window title bars.

pub mod brand_plate;
pub mod card;
pub mod divider;
pub mod empty_state;
pub mod group_box;
pub mod kv_row;
pub mod resizable;
pub mod section_header;
pub mod split_sash;
pub mod status_bar;
pub mod title_bar;
pub mod toolbar;

pub use brand_plate::*;
pub use card::*;
pub use divider::*;
pub use empty_state::*;
pub use group_box::*;
pub use kv_row::*;
pub use resizable::*;
pub use section_header::*;
pub use split_sash::*;
pub use status_bar::*;
pub use title_bar::*;
pub use toolbar::*;

#[cfg(all(test, feature = "test-support"))]
mod container_tests;
