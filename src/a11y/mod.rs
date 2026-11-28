//! Unconditional accessibility primitives (`A11yNode`, `A11yExt`, `LiveRegion`,
//! `Announcer`, and `AnnouncerHost`).

mod live;
mod node;

#[cfg(test)]
mod tests;

pub use gpui_kit::accesskit::Live;
pub use live::*;
pub use node::*;
