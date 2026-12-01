//! Labeled form field container with required indicator, helper description, and live error.

use gpui_kit::base::{LogicalStyledExt, StyledExt as _, TestSupportExt as _};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::a11y::LiveRegion;
use crate::components::shared::resolve_mono_font;
use crate::theme::ChronoAppExt;

/// Labeled form field wrapper supporting `Axis::Vertical` (stacked) and `Axis::Horizontal`
/// (side-by-side with `ui_scale`-scaled `label_width`), optional `*` required mark,
/// helper description, and a [`LiveRegion::polite`] validation error message.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::gpui_kit::Axis;
/// use chronophoto_ui::components::forms::FormField;
///
/// let field = FormField::new("API KEY")
///     .id("api-key-field")
///     .axis(Axis::Horizontal)
///     .label_width(140.0)
///     .required(true)
///     .description("Used for remote sync.")
///     .error("Key cannot be empty")
///     .child(div().child("Control slot"));
/// let _ = field;
/// ```
#[derive(IntoElement)]
pub struct FormField {
    id: Option<ElementId>,
    style: StyleRefinement,
    label: SharedString,
    axis: Axis,
    label_width: f32,
    required: bool,
    invalid: bool,
    description: Option<SharedString>,
    error: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl FormField {
    /// Creates a new [`FormField`] with `label` (defaults to `Axis::Vertical`, `label_width = 140.0`).
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            label: label.into(),
            axis: Axis::Vertical,
            label_width: 140.0,
            required: false,
            invalid: false,
            description: None,
            error: None,
            children: Vec::new(),
        }
    }

    /// Assigns an optional element ID (enabling `test-support` snapshots).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the label/control layout axis (`Axis::Vertical` or `Axis::Horizontal`).
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// Sets the label column width in logical pixels for `Axis::Horizontal` (scaled by `ui_scale`,
    /// default `140.0`).
    pub fn label_width(mut self, width_px: f32) -> Self {
        self.label_width = width_px;
        self
    }

    /// Displays a `danger`-colored `*` required indicator beside the label.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Marks the field as invalid (`danger` label accent).
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Sets helper description text rendered beneath the control.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets a validation error rendered inside [`LiveRegion::polite`] and implies `invalid(true)`.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.invalid = true;
        self.error = Some(error.into());
        self
    }
}

impl Styled for FormField {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for FormField {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for FormField {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (palette, micro_token, label_size, body_size, label_w, gap_xs, gap_sm) = {
            let chrono = cx.chrono();
            let micro = chrono.tokens.typography.micro;
            let body = chrono.tokens.typography.body;
            (
                chrono.palette,
                micro,
                chrono.typography.scale_token(micro),
                chrono.typography.scale_token(body),
                chrono.typography.scale(px(self.label_width)),
                chrono.tokens.spacing.xs,
                chrono.tokens.spacing.sm,
            )
        };
        let mono = resolve_mono_font(cx);
        let label_fg = if self.invalid {
            palette.danger.hsla()
        } else {
            palette.chrome_text.hsla()
        };
        let err_id = self.id.clone().map_or_else(
            || ElementId::Name(format!("form-field-error-{}", self.label).into()),
            |id| (id, "error").into(),
        );

        let label_el = div()
            .when(self.axis == Axis::Horizontal, |el| {
                el.w(label_w).flex_shrink_0().pt(gap_xs)
            })
            .flex_row_dir(cx)
            .items_center()
            .gap(gap_xs)
            .font_family(mono.clone())
            .text_size(label_size)
            .line_height(relative(micro_token.line_height))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(label_fg)
            .child(div().min_w_0().child(self.label))
            .when(self.required, |el| {
                el.child(div().text_color(palette.danger.hsla()).child("*"))
            });

        let body_el = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(gap_xs)
            .children(self.children)
            .when_some(self.description, |el, desc| {
                el.child(
                    div()
                        .min_w_0()
                        .font_family(mono.clone())
                        .text_size(body_size)
                        .text_color(palette.chrome_muted.hsla())
                        .child(desc),
                )
            })
            .when_some(self.error, |el, err| {
                el.child(
                    LiveRegion::polite(err_id)
                        .label(err.clone())
                        .min_w_0()
                        .font_family(mono)
                        .text_size(label_size)
                        .text_color(palette.danger.hsla())
                        .child(err),
                )
            });

        let root = match self.axis {
            Axis::Vertical => div().w_full().flex().flex_col().gap(gap_xs),
            Axis::Horizontal => div().w_full().flex_row_dir(cx).items_start().gap(gap_sm),
        }
        .child(label_el)
        .child(body_el)
        .refine_style(&self.style);

        if let Some(id) = self.id {
            root.id(id).test_support().into_any_element()
        } else {
            root.into_any_element()
        }
    }
}
