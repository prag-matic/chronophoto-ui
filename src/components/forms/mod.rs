//! Text input wrappers, form field containers, and core form controls.

pub mod calendar;
pub mod calendar_date;
pub mod calendar_header;
pub mod checkbox;
pub mod combobox;
pub mod compact_input_row;
pub mod compact_slider;
pub mod date_picker;
pub mod form_field;
pub mod input_box;
pub mod number_input;
pub mod radio_group;
pub mod select;
pub mod select_option;
pub mod slider;
pub mod switch;
pub mod textarea;
pub mod time_field;
pub mod time_value;
pub mod timeline_scrubber;

#[cfg(all(test, feature = "test-support"))]
mod picker_tests;
#[cfg(all(test, feature = "test-support"))]
mod temporal_tests;
#[cfg(all(test, feature = "test-support"))]
mod time_field_tests;

pub use calendar::*;
pub use calendar_date::*;
pub use checkbox::*;
pub use combobox::*;
pub use compact_input_row::*;
pub use compact_slider::*;
pub use date_picker::*;
pub use form_field::*;
pub use input_box::*;
pub use number_input::*;
pub use radio_group::*;
pub use select::*;
pub use select_option::*;
pub use slider::*;
pub use switch::*;
pub use textarea::*;
pub use time_field::*;
pub use time_value::*;
pub use timeline_scrubber::*;

use gpui_kit::*;

pub(crate) fn control_label_col(
    mono: SharedString,
    body_size: Pixels,
    micro_size: Pixels,
    label_fg: Hsla,
    muted_fg: Hsla,
    label: Option<SharedString>,
    description: Option<SharedString>,
) -> Div {
    let mut col = div().flex_1().min_w_0().flex().flex_col();
    if let Some(text) = label {
        col = col.child(
            div()
                .font_family(mono.clone())
                .text_size(body_size)
                .text_color(label_fg)
                .child(text),
        );
    }
    if let Some(desc) = description {
        col = col.child(
            div()
                .font_family(mono)
                .text_size(micro_size)
                .text_color(muted_fg)
                .child(desc),
        );
    }
    col
}

pub(crate) fn checkbox_colors(
    palette: &crate::palette::ThemePalette,
    disabled: bool,
    t_active: f32,
) -> (Hsla, Hsla, Hsla, Hsla) {
    if disabled {
        return (
            palette.disabled_bg.hsla(),
            palette.disabled_border.hsla(),
            palette.disabled_text.hsla(),
            palette.disabled_text.hsla(),
        );
    }
    (
        crate::motion::blend_hsla(palette.input_bg.hsla(), palette.accent.hsla(), t_active),
        crate::motion::blend_hsla(
            palette.chrome_border.hsla(),
            palette.accent.hsla(),
            t_active,
        ),
        palette.accent_foreground.hsla(),
        palette.chrome_text.hsla(),
    )
}
