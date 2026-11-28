//! Monospace `Input` container primitive with `1px` `chrome_border` framing by default.

use gpui_kit::component::input::{Input, InputState};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::resolve_mono_font;
use crate::theme::ChronoAppExt;

/// Monospace `Input` container with `1px` `chrome_border` framing (`input_bg`) by default,
/// or borderless (`framed(false)`) when embedded inside a composite container such as
/// [`crate::components::forms::GridCompactInputRow`].
#[derive(IntoElement)]
pub struct GridInputBox {
    state: Entity<InputState>,
    disabled: bool,
    invalid: bool,
    framed: bool,
}

impl GridInputBox {
    /// Creates a new framed [`GridInputBox`] bound to `state`.
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            disabled: false,
            invalid: false,
            framed: true,
        }
    }

    /// Disables text editing and dims the input presentation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Highlights the input border in `danger` when `framed` is `true`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Controls whether the `1px` outer border and `input_bg` fill are rendered (default `true`).
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }
}

impl RenderOnce for GridInputBox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let text_size = chrono.typography.scale(chrono.tokens.typography.body.size);
        let row_height = chrono
            .typography
            .scale(chrono.tokens.chrome.section_header_height + px(2.0));
        let h_pad = chrono.tokens.spacing.sm;
        let border_col = if self.invalid {
            palette.danger.hsla()
        } else {
            palette.chrome_border.hsla()
        };
        let mono = resolve_mono_font(cx);

        div()
            .flex_1()
            .min_w_0()
            .when(self.framed, |el| {
                el.w_full()
                    .h(row_height)
                    .px(h_pad)
                    .bg(palette.input_bg.hsla())
                    .border_1()
                    .border_color(border_col)
                    .flex()
                    .items_center()
                    .when(self.disabled, |el| el.opacity(0.6))
            })
            .font_family(mono)
            .text_size(text_size)
            .child(
                Input::new(&self.state)
                    .appearance(false)
                    .disabled(self.disabled),
            )
    }
}
