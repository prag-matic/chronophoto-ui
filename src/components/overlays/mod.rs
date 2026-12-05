//! Modal scrims, dialog plates, flush modal footer strips, popovers, alert dialogs, and sheets.

pub mod alert_dialog;
pub mod modal_backdrop;
pub mod modal_footer;
pub mod modal_plate;
pub mod popover;
pub mod preview_card;
pub mod sheet;

pub use crate::components::shared::{GridTooltip, GridTooltipExt, Kbd, LayerPriority};
pub use alert_dialog::*;
pub use modal_backdrop::*;
pub use modal_footer::*;
pub use modal_plate::*;
pub use popover::*;
pub use preview_card::*;
pub use sheet::*;

use crate::components::navigation::GridDropdownSurface;
use gpui_kit::*;

pub(crate) fn popover_surface(
    surface_id: ElementId,
    bordered: bool,
    arrow: bool,
    flipped_top: bool,
    opacity: f32,
    accent: Hsla,
    inner: Option<AnyElement>,
) -> AnyElement {
    if bordered {
        let mut s = GridDropdownSurface::new(surface_id).p_2().opacity(opacity);
        if arrow {
            s = if flipped_top {
                s.border_b_2().border_color(accent)
            } else {
                s.border_t_2().border_color(accent)
            };
        }
        s.children(inner).into_any_element()
    } else {
        div()
            .id(surface_id)
            .opacity(opacity)
            .children(inner)
            .test_support()
            .into_any_element()
    }
}
