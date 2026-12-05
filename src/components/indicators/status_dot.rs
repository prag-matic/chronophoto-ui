//! Circular or square status indicator dot primitive with optional non-color text/tooltip cue.

use std::time::Duration;

use gpui_kit::base::{LogicalStyledExt as _, StyledExt as _, TestSupportExt as _};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::{GridTooltipExt as _, resolve_mono_font};
use crate::theme::ChronoAppExt;

/// Square or circular status indicator mark with optional text label and tooltip.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::indicators::GridStatusDot;
///
/// let dot = GridStatusDot::new(gpui_kit::green())
///     .id("link-status")
///     .size(10.0)
///     .label("ONLINE")
///     .mr_2();
/// let _ = dot;
/// ```
#[derive(IntoElement)]
pub struct GridStatusDot {
    id: Option<ElementId>,
    style: StyleRefinement,
    color: Hsla,
    size_px: f32,
    round: bool,
    live: bool,
    label: Option<SharedString>,
    tooltip: Option<SharedString>,
}

impl GridStatusDot {
    /// Creates a new [`GridStatusDot`] with the given `color` (default `8px`, `0px` square cell).
    pub fn new(color: Hsla) -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            color,
            size_px: 8.0,
            round: false,
            live: false,
            label: None,
            tooltip: None,
        }
    }

    /// Assigns an optional element ID (useful when multiple dots carry tooltips or test assertions).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the dot width and height in logical pixels (default `8.0`), scaled by `ui_scale`.
    pub fn size(mut self, size_px: f32) -> Self {
        self.size_px = size_px;
        self
    }

    /// Sets whether the dot is circular (`true`) or square (`false`).
    pub fn round(mut self, round: bool) -> Self {
        self.round = round;
        self
    }

    /// Enables a subtle live telemetry pulse ring (suppressed under `cx.reduce_motion()`).
    pub fn live(mut self, live: bool) -> Self {
        self.live = live;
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

impl Styled for GridStatusDot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for GridStatusDot {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (dot_size, text_size, text_col) = {
            let chrono = cx.chrono();
            (
                chrono.typography.scale(px(self.size_px)),
                chrono
                    .typography
                    .scale_token(chrono.tokens.typography.micro),
                chrono.palette.chrome_text.hsla(),
            )
        };
        let pulse_ring = (self.live && !cx.reduce_motion()).then(|| {
            let pulse_id: ElementId = (
                self.id.clone().unwrap_or_else(|| "status-dot".into()),
                "live-pulse",
            )
                .into();
            let col = self.color;
            let round = self.round;
            div()
                .absolute()
                .inset_0()
                .border_1()
                .when(round, |el| el.rounded(dot_size))
                .with_animation(
                    pulse_id,
                    Animation::new(Duration::from_millis(1800)).repeat(),
                    move |el, delta| {
                        let expand = px(-3.0 * delta);
                        let alpha = (1.0 - delta).powi(2) * 0.75;
                        el.inset(expand).border_color(col.opacity(alpha))
                    },
                )
        });
        let dot = div()
            .relative()
            .w(dot_size)
            .h(dot_size)
            .flex_shrink_0()
            .bg(self.color)
            .when(self.round, |el| el.rounded(dot_size * 0.5))
            .when_some(pulse_ring, |el, ring| el.child(ring));

        if self.label.is_none() && self.tooltip.is_none() {
            let styled = dot.refine_style(&self.style);
            return match self.id {
                Some(id) => styled.id(id).test_support().into_any_element(),
                None => styled.into_any_element(),
            };
        }

        let mono = resolve_mono_font(cx);
        let has_explicit_id = self.id.is_some();
        let row = div()
            .id(self.id.unwrap_or_else(|| "status-dot".into()))
            .min_w_0()
            .flex_row_dir(cx)
            .items_center()
            .gap_1p5()
            .when_some(self.tooltip, |el, tip| el.grid_tooltip(tip))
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
            .refine_style(&self.style);

        if has_explicit_id {
            row.test_support().into_any_element()
        } else {
            row.into_any_element()
        }
    }
}
