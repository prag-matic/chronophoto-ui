//! Two-column `LABEL | VALUE` grid row primitive.

use gpui_kit::base::{LogicalStyledExt, StyledExt as _, TestSupportExt as _};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::{GridTone, resolve_mono_font};
use crate::theme::ChronoAppExt;

/// Two-column `LABEL | VALUE` grid row with `1px` outer and logical divider rules.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::layout::GridKvRow;
///
/// let row = GridKvRow::new("PRESET", div().child("Chronophotographic"))
///     .id("kv-preset")
///     .label_width(140.0)
///     .w_full();
/// let _ = row;
/// ```
#[derive(IntoElement)]
pub struct GridKvRow {
    id: Option<ElementId>,
    style: StyleRefinement,
    label: SharedString,
    label_width: f32,
    value: AnyElement,
    tone: GridTone,
    value_bg: Option<Hsla>,
    flush_top: bool,
}

impl GridKvRow {
    /// Creates a new [`GridKvRow`] with `label` and `value` element.
    pub fn new(label: impl Into<SharedString>, value: impl IntoElement) -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            label: label.into(),
            label_width: 140.0,
            value: value.into_any_element(),
            tone: GridTone::Chrome,
            value_bg: None,
            flush_top: false,
        }
    }

    /// Assigns an optional element ID (enabling `test-support` snapshots).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the fixed width in logical pixels for the left label column (default `140.0`).
    pub fn label_width(mut self, width_px: f32) -> Self {
        self.label_width = width_px;
        self
    }

    /// Sets the surface polarity tone.
    pub fn tone(mut self, tone: GridTone) -> Self {
        self.tone = tone;
        self
    }

    /// Overrides the right-hand value cell background fill.
    pub fn value_bg(mut self, bg: Hsla) -> Self {
        self.value_bg = Some(bg);
        self
    }

    /// Omits the top `1px` border when stacking rows flush without vertical gap.
    pub fn flush_top(mut self, flush_top: bool) -> Self {
        self.flush_top = flush_top;
        self
    }
}

impl Styled for GridKvRow {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for GridKvRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let micro_token = chrono.tokens.typography.micro;
        let text_size = chrono.typography.scale_token(micro_token);
        let row_min_h = chrono.typography.scale(px(32.0));
        let label_width = chrono.typography.scale(px(self.label_width));
        let h_pad = chrono.tokens.spacing.md;
        let v_pad = chrono.tokens.spacing.xs;
        let mono = resolve_mono_font(cx);

        let border_col = self.tone.border_color(palette);
        let label_bg = self.tone.header_bg(palette);
        let label_fg = self.tone.muted_fg(palette);
        let value_bg = self
            .value_bg
            .unwrap_or_else(|| self.tone.kv_value_bg(palette));

        let root = div()
            .min_h(row_min_h)
            .w_full()
            .border_b_1()
            .border_s(px(1.0), cx)
            .border_e(px(1.0), cx)
            .when(!self.flush_top, |el| el.border_t_1())
            .border_color(border_col)
            .flex_row_dir(cx)
            .items_stretch()
            .child(
                div()
                    .w(label_width)
                    .flex_shrink_0()
                    .px(h_pad)
                    .py(v_pad)
                    .bg(label_bg)
                    .border_e(px(1.0), cx)
                    .border_color(border_col)
                    .flex()
                    .items_center()
                    .font_family(mono)
                    .text_size(text_size)
                    .line_height(relative(micro_token.line_height))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(label_fg)
                    .child(div().min_w_0().child(self.label)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px(h_pad)
                    .py(v_pad)
                    .bg(value_bg)
                    .flex_row_dir(cx)
                    .items_center()
                    .child(self.value),
            )
            .refine_style(&self.style);

        if let Some(id) = self.id {
            root.id(id).test_support().into_any_element()
        } else {
            root.into_any_element()
        }
    }
}
