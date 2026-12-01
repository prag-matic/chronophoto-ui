//! Text input wrappers, form field containers, and core form controls.

pub mod checkbox;
pub mod combobox;
pub mod compact_input_row;
pub mod form_field;
pub mod input_box;
pub mod number_input;
pub mod radio_group;
pub mod select;
pub mod select_option;
pub mod slider;
pub mod switch;
pub mod textarea;

#[cfg(all(test, feature = "test-support"))]
mod picker_tests;

pub use checkbox::*;
pub use combobox::*;
pub use compact_input_row::*;
pub use form_field::*;
pub use input_box::*;
pub use number_input::*;
pub use radio_group::*;
pub use select::*;
pub use select_option::*;
pub use slider::*;
pub use switch::*;
pub use textarea::*;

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
