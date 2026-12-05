//! Outer modal card shell with padded body and optional flush footer.

use std::time::Duration;

use gpui_kit::base::{StyledExt as _, TestSupportExt as _};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::apply_shadow_for_palette;
use crate::theme::ChronoAppExt;

/// Outer plate shell for in-window modals with `ui_scale`-scaled width capped by
/// `.max_w_full()`, [`crate::components::shared::shadow_for_palette`] elevation, padded body
/// content, and an optional flush full-bleed footer.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::overlays::ModalPlate;
///
/// let plate = ModalPlate::new(px(440.0))
///     .id("confirm-plate")
///     .child(div().child("Body content"));
/// let _ = plate;
/// ```
#[derive(IntoElement)]
pub struct ModalPlate {
    id: Option<ElementId>,
    style: StyleRefinement,
    width: Pixels,
    border_color: Option<Hsla>,
    body: Vec<AnyElement>,
    footer: Option<AnyElement>,
}

impl ModalPlate {
    /// Creates a new [`ModalPlate`] with the given `width` (scaled by `ui_scale` on render).
    pub fn new(width: Pixels) -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            width,
            border_color: None,
            body: Vec::new(),
            footer: None,
        }
    }

    /// Assigns an optional element ID (enabling `test-support` snapshots).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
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

impl Styled for ModalPlate {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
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
        let palette = chrono.palette;
        let scaled_width = chrono.typography.scale(self.width);
        let radius = chrono.tokens.radii.modal;
        let body_pad = chrono.tokens.spacing.xl;
        let body_gap = chrono.tokens.spacing.md;
        let border_col = self
            .border_color
            .unwrap_or_else(|| palette.chrome_border.hsla());

        let root = apply_shadow_for_palette(
            div()
                .w(scaled_width)
                .max_w_full()
                .max_h_full()
                .bg(palette.modal_bg.hsla())
                .border_1()
                .border_color(border_col)
                .rounded(radius)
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
                .refine_style(&self.style),
            &palette,
        );

        let overlay_ms = chrono.tokens.motion.overlay_ms;
        if let Some(id) = self.id {
            let el = root.id(id.clone()).test_support();
            if cx.reduce_motion() {
                el.into_any_element()
            } else {
                el.with_animation(
                    (id, "enter"),
                    Animation::new(Duration::from_millis(overlay_ms)),
                    |el, delta| {
                        let ease = 1.0 - (1.0 - delta).powi(3);
                        el.opacity(0.85 + 0.15 * ease).mt(px((1.0 - ease) * 6.0))
                    },
                )
                .into_any_element()
            }
        } else {
            root.into_any_element()
        }
    }
}
