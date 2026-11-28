//! Outer modal card shell with padded body and optional flush footer.

use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::theme::ChronoAppExt;

/// Outer plate shell for in-window modals with padded body content and an optional flush
/// full-bleed footer.
#[derive(IntoElement)]
pub struct ModalPlate {
    width: Pixels,
    border_color: Option<Hsla>,
    body: Vec<AnyElement>,
    footer: Option<AnyElement>,
}

impl ModalPlate {
    /// Creates a new [`ModalPlate`] with the given `width`.
    pub fn new(width: Pixels) -> Self {
        Self {
            width,
            border_color: None,
            body: Vec::new(),
            footer: None,
        }
    }

    /// Overrides the `1px` outer border color (defaults to `chrome_border`).
    pub fn border_color(mut self, color: Hsla) -> Self {
        self.border_color = Some(color);
        self
    }

    /// Sets the flush footer element rendered below the padded body.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }
}

impl ParentElement for ModalPlate {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

impl RenderOnce for ModalPlate {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let radius = chrono.tokens.radii.modal;
        let body_pad = chrono.tokens.spacing.xl;
        let body_gap = chrono.tokens.spacing.md;
        let border_col = self
            .border_color
            .unwrap_or_else(|| palette.chrome_border.hsla());
        div()
            .w(self.width)
            .max_w_full()
            .max_h_full()
            .bg(palette.modal_bg.hsla())
            .border_1()
            .border_color(border_col)
            .rounded(radius)
            .shadow_lg()
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("modal-plate-body")
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p(body_pad)
                    .flex()
                    .flex_col()
                    .gap(body_gap)
                    .children(self.body),
            )
            .when_some(self.footer, |el, footer| {
                el.child(
                    div()
                        .flex_shrink_0()
                        .bg(palette.chrome_bg.hsla())
                        .child(footer),
                )
            })
    }
}
