//! Circular or square status indicator dot primitive with optional non-color text/tooltip cue.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::resolve_mono_font;
use crate::theme::ChronoAppExt;

/// Square or circular status indicator mark with optional text label and tooltip.
#[derive(IntoElement)]
pub struct GridStatusDot {
    id: ElementId,
    color: Hsla,
    size_px: f32,
    round: bool,
    label: Option<SharedString>,
    tooltip: Option<SharedString>,
}

impl GridStatusDot {
    /// Creates a new [`GridStatusDot`] with the given `color` (default `8px`, `0px` square cell).
    pub fn new(color: Hsla) -> Self {
        Self {
            id: "status-dot".into(),
            color,
            size_px: 8.0,
            round: false,
            label: None,
            tooltip: None,
        }
    }

    /// Overrides the element ID (useful when multiple dots carry tooltips).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the dot width and height in logical pixels (default `8.0`).
    pub fn size(mut self, size_px: f32) -> Self {
        self.size_px = size_px;
        self
    }

    /// Sets whether the dot is circular (`true`) or square (`false`).
    pub fn round(mut self, round: bool) -> Self {
        self.round = round;
        self
    }

    /// Attaches an inline text label beside the dot so status is not conveyed by color alone.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets a hover tooltip describing the status.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }
}

impl RenderOnce for GridStatusDot {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dot = div()
            .w(px(self.size_px))
            .h(px(self.size_px))
            .flex_shrink_0()
            .bg(self.color);
        let dot = if self.round {
            dot.rounded(px(self.size_px / 2.0))
        } else {
            dot
        };

        if self.label.is_none() && self.tooltip.is_none() {
            return dot.into_any_element();
        }

        let chrono = cx.chrono();
        let text_size = chrono.typography.scale(chrono.tokens.typography.micro.size);
        let text_col = chrono.palette.chrome_text.hsla();
        let mono = resolve_mono_font(cx);

        div()
            .id(self.id)
            .min_w_0()
            .flex()
            .items_center()
            .gap_1p5()
            .when_some(self.tooltip, |el, tip| {
                el.tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            })
            .child(dot)
            .when_some(self.label, |el, text| {
                el.child(
                    div()
                        .min_w_0()
                        .font_family(mono)
                        .text_size(text_size)
                        .text_color(text_col)
                        .truncate()
                        .child(text),
                )
            })
            .into_any_element()
    }
}
