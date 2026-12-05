//! `const fn` customization helpers for [`DesignTokens`] and token scale structs.

use gpui_kit::{FontWeight, Pixels};

use super::style::{
    ChromeMetrics, DesignTokens, MotionMetrics, RadiusScale, SpacingScale, TypeScale, TypeToken,
};

macro_rules! token_setters {
    ($ty:ty, $(($method:ident, $field:ident, $field_ty:ty)),* $(,)?) => {
        impl $ty {
            $(
                #[doc = concat!("Returns a copy of this token group with [`Self::", stringify!($field), "`] set to `value`.")]
                pub const fn $method(mut self, value: $field_ty) -> Self {
                    self.$field = value;
                    self
                }
            )*
        }
    };
}

impl TypeToken {
    /// Constructs a [`TypeToken`] from explicit size, line-height multiplier, weight, and tracking.
    pub const fn new(
        size: Pixels,
        line_height: f32,
        weight: FontWeight,
        letter_spacing_em: f32,
    ) -> Self {
        Self {
            size,
            line_height,
            weight,
            letter_spacing_em,
        }
    }
}

token_setters!(
    TypeToken,
    (with_size, size, Pixels),
    (with_line_height, line_height, f32),
    (with_weight, weight, FontWeight),
    (with_letter_spacing_em, letter_spacing_em, f32),
);

token_setters!(
    SpacingScale,
    (with_xs, xs, Pixels),
    (with_sm, sm, Pixels),
    (with_md, md, Pixels),
    (with_lg, lg, Pixels),
    (with_xl, xl, Pixels),
);

token_setters!(
    TypeScale,
    (with_display, display, TypeToken),
    (with_heading, heading, TypeToken),
    (with_row_primary, row_primary, TypeToken),
    (with_body, body, TypeToken),
    (with_micro, micro, TypeToken),
    (with_header, header, TypeToken),
);

token_setters!(
    RadiusScale,
    (with_badge, badge, Pixels),
    (with_control, control, Pixels),
    (with_modal, modal, Pixels),
);

token_setters!(
    ChromeMetrics,
    (with_section_header_height, section_header_height, Pixels),
    (with_modal_footer_height, modal_footer_height, Pixels),
    (with_indicator_bar_width, indicator_bar_width, Pixels),
    (with_focus_ring_width, focus_ring_width, Pixels),
    (with_focus_ring_offset, focus_ring_offset, Pixels),
);

token_setters!(
    MotionMetrics,
    (with_detent_flash_ms, detent_flash_ms, f32),
    (with_micro_ms, micro_ms, u64),
    (with_state_ms, state_ms, u64),
    (with_overlay_ms, overlay_ms, u64),
);

token_setters!(
    DesignTokens,
    (with_spacing, spacing, SpacingScale),
    (with_typography, typography, TypeScale),
    (with_radii, radii, RadiusScale),
    (with_chrome, chrome, ChromeMetrics),
    (with_motion, motion, MotionMetrics),
);
