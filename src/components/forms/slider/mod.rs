//! Full-height Lab Telemetry Fader `Slider` (single and dual-thumb `Range`).

mod builders;

use std::rc::Rc;

pub use gpui_kit::base::slider::{SliderEvent, SliderScale, SliderState, SliderValue};
use gpui_kit::base::{
    Disableable, FocusableExt, InteractiveElementExt, LayoutDirection, LogicalStyledExt,
    Slider as BaseSlider, SliderIndicator, SliderThumb, SliderTrack, StyledExt as _,
    TestSupportExt as _,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::a11y::A11yExt as _;
use crate::components::shared::{
    ControlSize, ControlSized, FocusRing, resolve_focus_handle, resolve_mono_font,
};
use crate::theme::ChronoAppExt;

type ValueFormatter = Rc<dyn Fn(&SliderValue) -> SharedString>;

/// Full-height Lab Telemetry Fader (`24`/`28`/`34px`) with `6px` needle thumb(s), embedded
/// label + `[ value ]` readout, `-2px` outer focus halo, `double-click` reset, `Shift`/`Alt`
/// stepping, and dual `Role::Slider` thumbs in `Range` mode.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::forms::{Slider, SliderState};
///
/// # fn example(state: &Entity<SliderState>) {
/// let slider = Slider::new(state)
///     .label("EXPOSURE")
///     .default_value(0.0)
///     .md();
/// let _ = slider;
/// # }
/// ```
#[derive(IntoElement)]
pub struct Slider {
    pub(super) id: Option<ElementId>,
    pub(super) style: StyleRefinement,
    pub(super) control_size: ControlSize,
    pub(super) state: Entity<SliderState>,
    pub(super) label: Option<SharedString>,
    pub(super) default_value: Option<SliderValue>,
    pub(super) format_value: Option<ValueFormatter>,
    pub(super) disabled: bool,
    pub(super) focus_ring_enabled: bool,
    pub(super) accessibility_label: Option<SharedString>,
    pub(super) focus_handle: Option<FocusHandle>,
}

impl Styled for Slider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for Slider {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl FocusableExt for Slider {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl ControlSized for Slider {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

fn default_format_value(val: &SliderValue) -> SharedString {
    match *val {
        SliderValue::Single(v) => format!("[ {v:.1} ]").into(),
        SliderValue::Range(a, b) => format!("[ {a:.1} .. {b:.1} ]").into(),
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self
            .id
            .unwrap_or_else(|| ("chrono-slider", self.state.entity_id().as_u64()).into());
        let focus_handle = resolve_focus_handle(&id, self.focus_handle.as_ref(), window, cx);
        let is_focused = !self.disabled && focus_handle.is_focused(window);
        let aria_label = self.accessibility_label.or_else(|| self.label.clone());
        let rtl = LayoutDirection::global(cx).is_rtl();

        let (val, pct, is_range) = {
            let s = self.state.read(cx);
            let v = s.value();
            (v, s.percentage(), matches!(v, SliderValue::Range(_, _)))
        };
        let readout = self
            .format_value
            .as_ref()
            .map_or_else(|| default_format_value(&val), |f| f(&val));

        let mono = resolve_mono_font(cx);
        let chrono = cx.chrono();
        let palette = chrono.palette;
        let height = self.control_size.scaled_height(chrono);
        let text_size = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let needle_w = chrono.typography.scale(px(6.0));
        let h_pad = chrono.tokens.spacing.sm;
        let radius = chrono.tokens.radii.control;

        let border_col = if self.disabled {
            palette.disabled_border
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
        let fill_bg = if self.disabled {
            palette.disabled_border
        } else {
            palette.surface_selected
        }
        .hsla();
        let needle_bg = if self.disabled {
            palette.disabled_text
        } else {
            palette.accent
        }
        .hsla();
        let fg = if self.disabled {
            palette.disabled_text
        } else {
            palette.chrome_text
        }
        .hsla();

        let start_frac = crate::motion::chrono_spring(
            (id.clone(), "start-frac"),
            pct.start.clamp(0.0, 1.0),
            90,
            window,
            cx,
        );
        let end_frac = crate::motion::chrono_spring(
            (id.clone(), "end-frac"),
            pct.end.clamp(0.0, 1.0),
            90,
            window,
            cx,
        );
        let span_frac = (end_frac - start_frac).clamp(0.0, 1.0);
        let state_for_keys = self.state.clone();
        let state_for_dbl = self.state.clone();

        let end_thumb = SliderThumb::new(&self.state)
            .disabled(self.disabled)
            .start(false)
            .when(is_range, |el| {
                el.role(Role::Slider).aria_numeric_value(val.end() as f64)
            })
            .absolute()
            .top_0()
            .bottom_0()
            .inset_s(relative(end_frac), cx)
            .when_else(
                rtl,
                |el| el.mr(needle_w * -0.5),
                |el| el.ml(needle_w * -0.5),
            )
            .w(needle_w)
            .bg(needle_bg);

        let track = SliderTrack::new(&self.state)
            .disabled(self.disabled)
            .relative()
            .w_full()
            .h_full()
            .child(
                SliderIndicator::new(&self.state)
                    .relative()
                    .w_full()
                    .h_full()
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .inset_s(relative(start_frac), cx)
                            .w(relative(span_frac))
                            .bg(fill_bg),
                    )
                    .when(is_range, |el| {
                        el.child(
                            SliderThumb::new(&self.state)
                                .disabled(self.disabled)
                                .start(true)
                                .role(Role::Slider)
                                .aria_numeric_value(val.start() as f64)
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .inset_s(relative(start_frac), cx)
                                .when_else(
                                    rtl,
                                    |el| el.mr(needle_w * -0.5),
                                    |el| el.ml(needle_w * -0.5),
                                )
                                .w(needle_w)
                                .bg(needle_bg),
                        )
                    })
                    .child(end_thumb),
            );

        let slider = BaseSlider::new(&self.state)
            .disabled(self.disabled)
            .track_focus(&focus_handle)
            .when_some(aria_label, |el, l| el.accessibility_label(l))
            .relative()
            .w_full()
            .h(height)
            .bg(bg)
            .border_1()
            .border_color(border_col)
            .rounded(radius)
            .child(track)
            .child(
                div()
                    .id((id.clone(), "readout-overlay"))
                    .absolute()
                    .inset_0()
                    .px(h_pad)
                    .flex_row_dir(cx)
                    .items_center()
                    .justify_between()
                    .font_family(mono)
                    .text_size(text_size)
                    .text_color(fg)
                    .child(div().min_w_0().truncate().children(self.label))
                    .child(div().flex_shrink_0().child(readout)),
            );

        div()
            .id(id)
            .relative()
            .w_full()
            .h(height)
            .when(!self.disabled, |el| {
                el.cursor_ew_resize()
                    .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                        if builders::handle_modifier_step(&state_for_keys, ev, rtl, window, cx) {
                            cx.stop_propagation();
                        }
                    })
                    .when_some(self.default_value, |el, def| {
                        el.on_double_click(move |_, window, cx| {
                            state_for_dbl.update(cx, |s, cx| s.set_value(def, window, cx));
                        })
                    })
            })
            .child(slider)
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
