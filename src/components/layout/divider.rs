//! Hairline, dashed, or labeled [`Divider`] rule.

use gpui_kit::base::{LayoutDirection, LogicalStyledExt, StyledExt as _};
use gpui_kit::*;

use crate::components::shared::resolve_mono_font;
use crate::theme::ChronoAppExt;

/// Stroke style for [`Divider`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DividerStyle {
    /// Solid `1px` `chrome_border` hairline.
    #[default]
    Hairline,
    /// Dashed `1px` separator.
    Dashed,
}

/// Structural rule (`Horizontal` or `Vertical`), hairline/dashed, with optional centered label.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::components::layout::{Divider, DividerStyle};
///
/// let div_rule = Divider::new().label("OR").divider_style(DividerStyle::Dashed);
/// let _ = div_rule;
/// ```
#[derive(IntoElement)]
pub struct Divider {
    style: StyleRefinement,
    axis: Axis,
    divider_style: DividerStyle,
    label: Option<SharedString>,
}

impl Divider {
    /// Creates a horizontal hairline [`Divider`].
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            axis: Axis::Horizontal,
            divider_style: DividerStyle::Hairline,
            label: None,
        }
    }

    /// Sets the rule axis (`Horizontal` default or `Vertical`).
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// Sets [`DividerStyle::Hairline`] or [`DividerStyle::Dashed`].
    pub fn divider_style(mut self, divider_style: DividerStyle) -> Self {
        self.divider_style = divider_style;
        self
    }

    /// Places a centered mono label flanked by rules (horizontal only).
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Default for Divider {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Divider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Divider {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = chrono.palette;
        let line_col = palette.chrome_border.hsla();
        let is_dashed = self.divider_style == DividerStyle::Dashed;

        let rtl = LayoutDirection::global(cx).is_rtl();
        if self.axis == Axis::Vertical {
            let mut v = div().w(px(1.0)).h_full().border_color(line_col);
            v = if rtl { v.border_r_1() } else { v.border_l_1() };
            if is_dashed {
                v = v.border_dashed();
            }
            return v.refine_style(&self.style).into_any_element();
        }

        if let Some(label) = self.label {
            let mono = resolve_mono_font(cx);
            let micro = chrono
                .typography
                .scale_token(chrono.tokens.typography.micro);
            let mut left = div()
                .flex_1()
                .h(px(1.0))
                .border_t_1()
                .border_color(line_col);
            let mut right = div()
                .flex_1()
                .h(px(1.0))
                .border_t_1()
                .border_color(line_col);
            if is_dashed {
                left = left.border_dashed();
                right = right.border_dashed();
            }
            return div()
                .w_full()
                .flex_row_dir(cx)
                .items_center()
                .gap(chrono.tokens.spacing.sm)
                .child(left)
                .child(
                    div()
                        .font_family(mono)
                        .text_size(micro)
                        .text_color(palette.chrome_muted.hsla())
                        .child(label),
                )
                .child(right)
                .refine_style(&self.style)
                .into_any_element();
        }

        let mut h = div()
            .w_full()
            .h(px(1.0))
            .border_t_1()
            .border_color(line_col);
        if is_dashed {
            h = h.border_dashed();
        }
        h.refine_style(&self.style).into_any_element()
    }
}
