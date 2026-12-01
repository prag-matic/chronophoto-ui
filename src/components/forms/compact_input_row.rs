//! Compact `28px` `Md` `LABEL | INPUT | TRAILING` form row.

use gpui_kit::base::{
    Disableable, FocusableExt, LogicalStyledExt, StyledExt as _, TestSupportExt as _,
};
use gpui_kit::component::input::InputState;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use super::input_box::GridInputBox;
use crate::a11y::{A11yExt as _, LiveRegion};
use crate::components::shared::{
    ControlSize, ControlSized, FocusRing, GridTooltipExt as _, resolve_mono_font,
};
use crate::theme::ChronoAppExt;

/// Compact `28px` (`ControlSize::Md`) `LABEL | INPUT | TRAILING` form row with `1px` logical
/// `border_e` divider and `-2px` [`FocusRing::outer_halo()`].
///
/// Auto-derives an [`ElementId`] from `state.entity_id()` unless overridden via `.id(...)`.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::forms::GridCompactInputRow;
/// use chronophoto_ui::gpui_kit::component::input::InputState;
///
/// # fn example(state: &Entity<InputState>) {
/// let row = GridCompactInputRow::new("FILTER", state)
///     .md()
///     .label_width(72.0)
///     .disabled(false);
/// let _ = row;
/// # }
/// ```
#[derive(IntoElement)]
pub struct GridCompactInputRow {
    id: Option<ElementId>,
    style: StyleRefinement,
    control_size: ControlSize,
    label: SharedString,
    label_width: f32,
    state: Entity<InputState>,
    disabled: bool,
    invalid: bool,
    focus_ring_enabled: bool,
    aria_description: Option<SharedString>,
    error_message: Option<SharedString>,
    trailing_action: Option<AnyElement>,
}

impl GridCompactInputRow {
    /// Creates a new [`GridCompactInputRow`] with `label` and `state`.
    pub fn new(label: impl Into<SharedString>, state: &Entity<InputState>) -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            control_size: ControlSize::Md,
            label: label.into(),
            label_width: 68.0,
            state: state.clone(),
            disabled: false,
            invalid: false,
            focus_ring_enabled: true,
            aria_description: None,
            error_message: None,
            trailing_action: None,
        }
    }

    /// Overrides the auto-derived element ID.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the fixed width in logical pixels for the left label cell (scaled by `ui_scale`,
    /// default `68.0`).
    pub fn label_width(mut self, width_px: f32) -> Self {
        self.label_width = width_px;
        self
    }

    /// Disables the input field and applies `disabled_*` palette roles.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the field as invalid (`danger` border highlight).
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Sets an accessible description (`aria_description`) for invalid or helper context.
    pub fn aria_description(mut self, description: impl Into<SharedString>) -> Self {
        self.aria_description = Some(description.into());
        self
    }

    /// Sets an inline validation error message and implies `invalid(true)`.
    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.invalid = true;
        self.error_message = Some(message.into());
        self
    }

    /// Sets an optional trailing action element (for example a browse button).
    pub fn trailing_action(mut self, action: impl IntoElement) -> Self {
        self.trailing_action = Some(action.into_any_element());
        self
    }
}

impl Styled for GridCompactInputRow {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for GridCompactInputRow {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl FocusableExt for GridCompactInputRow {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl ControlSized for GridCompactInputRow {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

impl RenderOnce for GridCompactInputRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_focused = !self.disabled && self.state.read(cx).focus_handle(cx).is_focused(window);
        let id = self
            .id
            .unwrap_or_else(|| ("compact-input-row", self.state.entity_id().as_u64()).into());
        let err_id: ElementId = (id.clone(), "error").into();
        let err_text_id: ElementId = (id.clone(), "error-text").into();

        let (palette, text_size, row_height, label_w, pad_md, pad_xs, radius) = {
            let chrono = cx.chrono();
            (
                chrono.palette,
                chrono
                    .typography
                    .scale_token(chrono.tokens.typography.micro),
                self.control_size.scaled_height(chrono),
                chrono.typography.scale(px(self.label_width)),
                chrono.tokens.spacing.md,
                chrono.tokens.spacing.xs,
                chrono.tokens.radii.control,
            )
        };
        let mono = resolve_mono_font(cx);
        let divider_col = if self.disabled {
            palette.disabled_border.hsla()
        } else {
            palette.chrome_border.hsla()
        };
        let border_col = if self.disabled {
            palette.disabled_border.hsla()
        } else if self.invalid {
            palette.danger.hsla()
        } else {
            divider_col
        };
        let label_fg = if self.disabled {
            palette.disabled_text.hsla()
        } else if self.invalid {
            palette.danger.hsla()
        } else {
            palette.chrome_muted.hsla()
        };
        let bg = if self.disabled {
            palette.disabled_bg.hsla()
        } else {
            palette.input_bg.hsla()
        };
        let desc = self.aria_description.or_else(|| self.error_message.clone());

        let row = div()
            .id(id)
            .when_some(desc, |el, d| el.aria_description(d))
            .relative()
            .w_full()
            .h(row_height)
            .bg(bg)
            .border_1()
            .border_color(border_col)
            .rounded(radius)
            .flex_row_dir(cx)
            .items_stretch()
            .child(
                div()
                    .w(label_w)
                    .flex_shrink_0()
                    .px(pad_md)
                    .bg(if self.disabled {
                        palette.disabled_bg.hsla()
                    } else {
                        palette.chrome_elevated.hsla()
                    })
                    .border_e(px(1.0), cx)
                    .border_color(divider_col)
                    .flex()
                    .items_center()
                    .font_family(mono.clone())
                    .text_size(text_size)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(label_fg)
                    .child(div().min_w_0().truncate().child(self.label)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px(pad_xs)
                    .flex()
                    .items_center()
                    .child(
                        GridInputBox::new(&self.state)
                            .framed(false)
                            .disabled(self.disabled),
                    ),
            )
            .when_some(self.trailing_action, |el, action| el.child(action))
            .when(!self.disabled, |el| {
                el.child(
                    FocusRing::outer_halo()
                        .focused(is_focused)
                        .focus_ring(self.focus_ring_enabled)
                        .radius(radius),
                )
            })
            .refine_style(&self.style)
            .a11y_disabled(self.disabled)
            .test_support();

        if let Some(err) = self.error_message {
            let err_tip = err.clone();
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(pad_xs)
                .child(row)
                .child(
                    LiveRegion::polite(err_id)
                        .label(err.clone())
                        .min_w_0()
                        .font_family(mono)
                        .text_size(text_size)
                        .text_color(palette.danger.hsla())
                        .child(
                            div()
                                .id(err_text_id)
                                .min_w_0()
                                .truncate()
                                .grid_tooltip(err_tip)
                                .child(err),
                        ),
                )
                .into_any_element()
        } else {
            row.into_any_element()
        }
    }
}
