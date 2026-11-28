//! Compact `30px` `LABEL | INPUT | TRAILING` form row.

use gpui_kit::component::input::InputState;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use super::input_box::GridInputBox;
use crate::components::shared::resolve_mono_font;
use crate::theme::ChronoAppExt;

/// Compact `30px` `LABEL | INPUT | TRAILING` form row with `1px` `chrome_border` framing.
#[derive(IntoElement)]
pub struct GridCompactInputRow {
    label: SharedString,
    label_width: f32,
    state: Entity<InputState>,
    disabled: bool,
    invalid: bool,
    error_message: Option<SharedString>,
    trailing_action: Option<AnyElement>,
}

impl GridCompactInputRow {
    /// Creates a new [`GridCompactInputRow`] with `label` and `state`.
    pub fn new(label: impl Into<SharedString>, state: &Entity<InputState>) -> Self {
        Self {
            label: label.into(),
            label_width: 68.0,
            state: state.clone(),
            disabled: false,
            invalid: false,
            error_message: None,
            trailing_action: None,
        }
    }

    /// Sets the fixed width in logical pixels for the left label cell (default `68.0`).
    pub fn label_width(mut self, width_px: f32) -> Self {
        self.label_width = width_px;
        self
    }

    /// Disables the input field and dims the row.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the field as invalid (`danger` border highlight).
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Sets an inline validation error message and implies `invalid(true)`.
    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.invalid = true;
        self.error_message = Some(message.into());
        self
    }

    /// Sets an optional trailing action element (for example a browse button).
    pub fn trailing_action(mut self, action: impl IntoElement) -> Self {
        self.trailing_action = Some(action.into_any_element());
        self
    }
}

impl RenderOnce for GridCompactInputRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let text_size = chrono.typography.scale(chrono.tokens.typography.micro.size);
        let row_height = chrono
            .typography
            .scale(chrono.tokens.chrome.section_header_height + px(2.0));
        let pad_md = chrono.tokens.spacing.md;
        let pad_xs = chrono.tokens.spacing.xs;
        let mono = resolve_mono_font(cx);
        let divider_col = palette.chrome_border.hsla();
        let border_col = if self.invalid {
            palette.danger.hsla()
        } else {
            divider_col
        };
        let label_fg = if self.invalid {
            palette.danger.hsla()
        } else {
            palette.chrome_muted.hsla()
        };

        let row = div()
            .w_full()
            .h(row_height)
            .bg(palette.input_bg.hsla())
            .border_1()
            .border_color(border_col)
            .when(self.disabled, |el| el.opacity(0.6))
            .flex()
            .items_center()
            .child(
                div()
                    .w(px(self.label_width))
                    .flex_shrink_0()
                    .h_full()
                    .px(pad_md)
                    .bg(palette.chrome_elevated.hsla())
                    .border_r_1()
                    .border_color(divider_col)
                    .flex()
                    .items_center()
                    .font_family(mono.clone())
                    .text_size(text_size)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(label_fg)
                    .child(div().min_w_0().truncate().child(self.label)),
            )
            .child(
                div().flex_1().min_w_0().px(pad_xs).child(
                    GridInputBox::new(&self.state)
                        .framed(false)
                        .disabled(self.disabled),
                ),
            )
            .when_some(self.trailing_action, |el, action| el.child(action));

        if let Some(err) = self.error_message {
            let err_tip = err.clone();
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap_1()
                .child(row)
                .child(
                    div()
                        .id("compact-input-error")
                        .min_w_0()
                        .font_family(mono)
                        .text_size(text_size)
                        .text_color(palette.danger.hsla())
                        .truncate()
                        .tooltip(move |window, cx| Tooltip::new(err_tip.clone()).build(window, cx))
                        .child(err),
                )
                .into_any_element()
        } else {
            row.into_any_element()
        }
    }
}
