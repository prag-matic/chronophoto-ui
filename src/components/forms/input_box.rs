//! Monospace `Input` container primitive with `1px` `chrome_border` framing and `-2px` focus halo.

use gpui_kit::base::{Disableable, FocusableExt, StyledExt as _, TestSupportExt as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::a11y::A11yExt as _;
use crate::components::shared::{ControlSize, ControlSized, FocusRing, resolve_mono_font};
use crate::theme::ChronoAppExt;

/// Monospace `Input` container (default `ControlSize::Md = 28px`) with `1px` `chrome_border`
/// framing (`input_bg`) and `-2px` [`FocusRing::outer_halo()`] by default, or borderless
/// (`framed(false)`) when embedded inside [`crate::components::forms::GridCompactInputRow`].
///
/// Auto-derives an [`ElementId`] from `state.entity_id()` unless overridden via `.id(...)`.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::forms::GridInputBox;
/// use chronophoto_ui::gpui_kit::component::input::InputState;
///
/// # fn example(state: &Entity<InputState>) {
/// let input = GridInputBox::new(state)
///     .md()
///     .invalid(true)
///     .aria_description("Expected an ISO-8601 date");
/// let _ = input;
/// # }
/// ```
#[derive(IntoElement)]
pub struct GridInputBox {
    id: Option<ElementId>,
    style: StyleRefinement,
    control_size: ControlSize,
    state: Entity<InputState>,
    disabled: bool,
    invalid: bool,
    framed: bool,
    focus_ring_enabled: bool,
    aria_description: Option<SharedString>,
}

impl GridInputBox {
    /// Creates a new framed [`GridInputBox`] bound to `state`.
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            control_size: ControlSize::Md,
            state: state.clone(),
            disabled: false,
            invalid: false,
            framed: true,
            focus_ring_enabled: true,
            aria_description: None,
        }
    }

    /// Overrides the auto-derived element ID (default `("input-box", state.entity_id().as_u64())`).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Disables text editing and applies `disabled_*` palette roles.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Highlights the input border in `danger` when `framed` is `true`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Sets an accessible description (`aria_description`), such as an invalid validation hint.
    pub fn aria_description(mut self, description: impl Into<SharedString>) -> Self {
        self.aria_description = Some(description.into());
        self
    }

    /// Controls whether the `1px` outer border and `input_bg` fill are rendered (default `true`).
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }
}

impl Styled for GridInputBox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for GridInputBox {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl FocusableExt for GridInputBox {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl ControlSized for GridInputBox {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

impl RenderOnce for GridInputBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_focused = !self.disabled && self.state.read(cx).focus_handle(cx).is_focused(window);
        let id = self
            .id
            .unwrap_or_else(|| ("input-box", self.state.entity_id().as_u64()).into());

        let (palette, text_size, row_height, h_pad, radius) = {
            let chrono = cx.chrono();
            (
                chrono.palette,
                chrono.typography.scale_token(chrono.tokens.typography.body),
                self.control_size.scaled_height(chrono),
                chrono.tokens.spacing.sm,
                chrono.tokens.radii.control,
            )
        };
        let border_col = if self.disabled {
            palette.disabled_border.hsla()
        } else if self.invalid {
            palette.danger.hsla()
        } else {
            palette.chrome_border.hsla()
        };
        let bg = if self.disabled {
            palette.disabled_bg.hsla()
        } else {
            palette.input_bg.hsla()
        };
        let mono = resolve_mono_font(cx);

        div()
            .id(id)
            .when_some(self.aria_description, |el, desc| el.aria_description(desc))
            .relative()
            .w_full()
            .min_w_0()
            .when(self.framed, |el| {
                el.w_full()
                    .h(row_height)
                    .px(h_pad)
                    .bg(bg)
                    .border_1()
                    .border_color(border_col)
                    .rounded(radius)
                    .flex()
                    .items_center()
            })
            .font_family(mono)
            .text_size(text_size)
            .when(self.disabled, |el| {
                el.text_color(palette.disabled_text.hsla())
            })
            .child(
                Input::new(&self.state)
                    .appearance(false)
                    .disabled(self.disabled),
            )
            .when(self.framed && !self.disabled, |el| {
                el.child(
                    FocusRing::outer_halo()
                        .focused(is_focused)
                        .focus_ring(self.focus_ring_enabled)
                        .radius(radius),
                )
            })
            .refine_style(&self.style)
            .a11y_disabled(self.disabled)
            .test_support()
    }
}
