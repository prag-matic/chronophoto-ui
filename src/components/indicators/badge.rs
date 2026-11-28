//! Stamped monospace status badge component.

use gpui_kit::*;

use crate::components::shared::{BadgeTone, resolve_mono_font};
use crate::theme::ChronoAppExt;

/// Stamped monospace badge (`0px` sharp cell, `1px` border, `11px` monospace) for status tags,
/// protocol labels, and verification verdicts.
#[derive(IntoElement)]
pub struct GridBadge {
    label: SharedString,
    tone: BadgeTone,
}

impl GridBadge {
    /// Creates a new [`GridBadge`] with the given `label` and [`BadgeTone::Neutral`].
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            tone: BadgeTone::Neutral,
        }
    }

    /// Sets the semantic badge tone.
    pub fn tone(mut self, tone: BadgeTone) -> Self {
        self.tone = tone;
        self
    }

    /// Renders this badge as a full-height flush cell bounded only by a left `1px` `border_col` rule.
    pub fn into_flush_cell(self, border_col: Hsla, cx: &App) -> AnyElement {
        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let text_size = chrono.typography.scale(chrono.tokens.typography.micro.size);
        let h_pad = chrono.tokens.spacing.md;
        let mono = resolve_mono_font(cx);

        div()
            .h_full()
            .flex_shrink_0()
            .px(h_pad)
            .bg(palette.chrome_elevated.hsla())
            .border_l_1()
            .border_color(border_col)
            .flex()
            .items_center()
            .font_family(mono)
            .text_size(text_size)
            .font_weight(self.tone.font_weight())
            .text_color(self.tone.text_color(palette))
            .child(self.label)
            .into_any_element()
    }
}

impl RenderOnce for GridBadge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let text_size = chrono.typography.scale(chrono.tokens.typography.micro.size);
        let radius = chrono.tokens.radii.badge;
        let h_pad = chrono.tokens.spacing.sm;
        let v_pad = chrono.tokens.spacing.xs * 0.5;
        let mono = resolve_mono_font(cx);

        div()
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
            .line_height(relative(1.27))
            .font_weight(self.tone.font_weight())
            .text_color(self.tone.text_color(palette))
            .truncate()
            .child(self.label)
    }
}
