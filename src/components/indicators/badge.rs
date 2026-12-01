//! Stamped monospace status badge component.

use gpui_kit::base::{LogicalStyledExt as _, StyledExt as _, TestSupportExt as _};
use gpui_kit::*;

use crate::components::shared::{BadgeTone, resolve_mono_font};
use crate::theme::ChronoAppExt;

/// Stamped monospace badge (`0px` sharp cell, `1px` border, `TypeToken::micro` monospace)
/// for status tags, protocol labels, and verification verdicts.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::indicators::GridBadge;
///
/// let badge = GridBadge::new("WARN")
///     .id("status-warn")
///     .tone(BadgeTone::Warning)
///     .px_2();
/// let _ = badge;
/// ```
#[derive(IntoElement)]
pub struct GridBadge {
    id: Option<ElementId>,
    style: StyleRefinement,
    label: SharedString,
    tone: BadgeTone,
}

impl GridBadge {
    /// Creates a new [`GridBadge`] with the given `label` and [`BadgeTone::Neutral`].
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            label: label.into(),
            tone: BadgeTone::Neutral,
        }
    }

    /// Assigns an optional [`ElementId`] for test observation or state keying.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the semantic badge tone (including [`BadgeTone::Warning`]).
    pub fn tone(mut self, tone: BadgeTone) -> Self {
        self.tone = tone;
        self
    }

    /// Renders this badge as a full-height flush cell bounded only by a logical start `1px` `border_col` rule.
    pub fn into_flush_cell(self, border_col: Hsla, cx: &App) -> AnyElement {
        let (palette, text_size, line_h, h_pad) = {
            let chrono = cx.chrono();
            let micro = chrono.tokens.typography.micro;
            (
                chrono.palette,
                chrono.typography.scale_token(micro),
                micro.line_height,
                chrono.tokens.spacing.md,
            )
        };
        let mono = resolve_mono_font(cx);

        let base = div()
            .h_full()
            .flex_shrink_0()
            .px(h_pad)
            .bg(palette.chrome_elevated.hsla())
            .border_s(px(1.0), cx)
            .border_color(border_col)
            .flex()
            .items_center()
            .font_family(mono)
            .text_size(text_size)
            .line_height(relative(line_h))
            .font_weight(self.tone.font_weight())
            .text_color(self.tone.text_color(&palette))
            .child(self.label)
            .refine_style(&self.style);

        match self.id {
            Some(id) => base.id(id).test_support().into_any_element(),
            None => base.into_any_element(),
        }
    }
}

impl Styled for GridBadge {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for GridBadge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let micro = chrono.tokens.typography.micro;
        let text_size = chrono.typography.scale_token(micro);
        let radius = chrono.tokens.radii.badge;
        let h_pad = chrono.tokens.spacing.sm;
        let v_pad = chrono.tokens.spacing.xs * 0.5;
        let mono = resolve_mono_font(cx);

        let base = div()
            .px(h_pad)
            .py(v_pad)
            .max_w_full()
            .min_w_0()
            .rounded(radius)
            .bg(palette.chrome_elevated.hsla())
            .border_1()
            .border_color(self.tone.border_color(palette))
            .font_family(mono)
            .text_size(text_size)
            .line_height(relative(micro.line_height))
            .font_weight(self.tone.font_weight())
            .text_color(self.tone.text_color(palette))
            .truncate()
            .child(self.label)
            .refine_style(&self.style);

        match self.id {
            Some(id) => base.id(id).test_support().into_any_element(),
            None => base.into_any_element(),
        }
    }
}
