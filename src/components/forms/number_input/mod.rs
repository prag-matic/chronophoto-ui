//! Numeric spinbutton `NumberInput` (`Role::SpinButton`) with logical `-`/`+` steppers.

mod builders;

use gpui_kit::base::{
    Disableable, FocusableExt, LogicalStyledExt, NumberInput as BaseNumberInput, StepAction,
    StyledExt as _, TestSupportExt as _,
};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::a11y::A11yExt as _;
use crate::components::shared::{ControlSize, ControlSized, FocusRing, resolve_mono_font};
use crate::theme::ChronoAppExt;

/// Numeric spinbutton (`Role::SpinButton`, default `ControlSize::Md = 28px`) wrapping
/// `gpui_base::NumberInput` + `Input` with logical `-`/`+` steppers (`border_e`/`border_s`),
/// optional `.unit(...)` suffix, `Shift`/`Alt` modifiers, and `-2px` outer focus halo.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::forms::NumberInput;
/// use chronophoto_ui::gpui_kit::component::input::InputState;
///
/// # fn example(state: &Entity<InputState>) {
/// let spin = NumberInput::new(state)
///     .step(0.5)
///     .min(0.0)
///     .max(100.0)
///     .unit("ms")
///     .md();
/// let _ = spin;
/// # }
/// ```
#[derive(IntoElement)]
pub struct NumberInput {
    pub(super) id: Option<ElementId>,
    pub(super) style: StyleRefinement,
    pub(super) control_size: ControlSize,
    pub(super) state: Entity<InputState>,
    pub(super) step: f64,
    pub(super) min: Option<f64>,
    pub(super) max: Option<f64>,
    pub(super) unit: Option<SharedString>,
    pub(super) disabled: bool,
    pub(super) invalid: bool,
    pub(super) focus_ring_enabled: bool,
    pub(super) accessibility_label: Option<SharedString>,
    pub(super) aria_description: Option<SharedString>,
}

impl Styled for NumberInput {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for NumberInput {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl FocusableExt for NumberInput {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl ControlSized for NumberInput {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

fn apply_step(
    state: &Entity<InputState>,
    delta: f64,
    min: Option<f64>,
    max: Option<f64>,
    window: &mut Window,
    cx: &mut App,
) {
    state.update(cx, |s, cx| {
        let cur = s.value().trim().parse::<f64>().unwrap_or(0.0);
        let mut next = cur + delta;
        if let Some(lo) = min {
            next = next.max(lo);
        }
        if let Some(hi) = max {
            next = next.min(hi);
        }
        let formatted = if (next - next.round()).abs() < 1e-6 {
            format!("{}", next.round() as i64)
        } else {
            format!("{next:.2}")
        };
        s.set_value(formatted, window, cx);
        s.focus(window, cx);
    });
}

impl RenderOnce for NumberInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self
            .id
            .unwrap_or_else(|| ("number-input", self.state.entity_id().as_u64()).into());
        let is_focused = !self.disabled && self.state.read(cx).focus_handle(cx).is_focused(window);
        let mono = resolve_mono_font(cx);

        let chrono = cx.chrono();
        let palette = chrono.palette;
        let height = self.control_size.scaled_height(chrono);
        let text_size = chrono.typography.scale_token(chrono.tokens.typography.body);
        let micro_size = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let radius = chrono.tokens.radii.control;
        let h_pad = chrono.tokens.spacing.xs;

        let border_col = if self.disabled {
            palette.disabled_border
        } else if self.invalid {
            palette.danger
        } else {
            palette.chrome_border
        }
        .hsla();
        let bg = if self.disabled {
            palette.disabled_bg
        } else {
            palette.input_bg
        }
        .hsla();
        let btn_fg = if self.disabled {
            palette.disabled_text
        } else {
            palette.chrome_text
        }
        .hsla();
        let hover_bg = palette.surface_hover.hsla();
        let hover_fg = palette.accent.hsla();
        let active_bg = palette.surface_selected.hsla();

        let (step_base, min_v, max_v) = (self.step, self.min, self.max);
        let state_btn = self.state.clone();
        let state_key = self.state.clone();
        let dec_btn = div()
            .id((id.clone(), "dec"))
            .w(height)
            .h_full()
            .flex_shrink_0()
            .border_e(px(1.0), cx)
            .border_color(border_col)
            .flex()
            .items_center()
            .justify_center()
            .font_family(mono.clone())
            .text_size(text_size)
            .text_color(btn_fg)
            .when(!self.disabled, |el| {
                el.cursor_pointer()
                    .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                    .active(move |s| s.bg(active_bg))
            })
            .child("-");
        let inc_btn = div()
            .id((id.clone(), "inc"))
            .w(height)
            .h_full()
            .flex_shrink_0()
            .border_s(px(1.0), cx)
            .border_color(border_col)
            .flex()
            .items_center()
            .justify_center()
            .font_family(mono.clone())
            .text_size(text_size)
            .text_color(btn_fg)
            .when(!self.disabled, |el| {
                el.cursor_pointer()
                    .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                    .active(move |s| s.bg(active_bg))
            })
            .child("+");

        let unit_el = self.unit.map(|u| {
            div()
                .flex_shrink_0()
                .pe(h_pad, cx)
                .font_family(mono.clone())
                .text_size(micro_size)
                .text_color(palette.chrome_muted.hsla())
                .child(u)
        });

        let inner = BaseNumberInput::new(&self.state)
            .disabled(self.disabled)
            .when_some(self.accessibility_label.clone(), |el, l| {
                el.accessibility_label(l)
            })
            .on_step(move |action, window, cx| {
                let sign = match action {
                    StepAction::Increment => 1.0,
                    StepAction::Decrement => -1.0,
                };
                apply_step(&state_btn, step_base * sign, min_v, max_v, window, cx);
            })
            .decrement_button(move |b| b.child(dec_btn))
            .increment_button(move |b| b.child(inc_btn))
            .input(
                div()
                    .flex_1()
                    .min_w_0()
                    .px(h_pad)
                    .flex_row_dir(cx)
                    .items_center()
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
                    .when_some(unit_el, |el, u| el.child(u)),
            )
            .h_full()
            .w_full();

        div()
            .id(id)
            .role(Role::SpinButton)
            .when_some(self.accessibility_label, |el, l| el.aria_label(l))
            .when_some(self.aria_description, |el, d| el.aria_description(d))
            .relative()
            .w_full()
            .h(height)
            .bg(bg)
            .border_1()
            .border_color(border_col)
            .rounded(radius)
            .when(!self.disabled, |el| {
                el.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    let sign = match ev.keystroke.key.as_str() {
                        "up" => 1.0,
                        "down" => -1.0,
                        _ => return,
                    };
                    let mult = if ev.keystroke.modifiers.shift {
                        10.0
                    } else if ev.keystroke.modifiers.alt {
                        0.1
                    } else {
                        1.0
                    };
                    apply_step(
                        &state_key,
                        step_base * mult * sign,
                        min_v,
                        max_v,
                        window,
                        cx,
                    );
                    cx.stop_propagation();
                })
            })
            .child(inner)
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
            .test_support()
    }
}
