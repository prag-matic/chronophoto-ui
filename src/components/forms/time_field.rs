//! Segmented wall-clock time editor (`TimeField`) with `Role::SpinButton`
//! segments, 12h/24h cycles, seconds/milliseconds, and numeric entry.

use std::rc::Rc;

use gpui_kit::base::{Disableable, LayoutDirection, LogicalStyledExt as _, StyledExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::time_value::{
    HourCycle, TimeEditState, TimePrecision, TimeSegment, TimeValue, handle_segment_key,
};
use crate::a11y::A11yExt as _;
use crate::components::shared::{
    ControlSize, ControlSized, FocusRing, apply_interactive_focus, resolve_focus_handle,
    resolve_mono_font,
};
use crate::theme::ChronoAppExt;

type TimeChangeHandler = Rc<dyn Fn(TimeValue, &mut Window, &mut App)>;

/// Segmented time input (`Role::SpinButton` per segment) supporting 12h/24h,
/// minute/second/millisecond precision, `ArrowUp`/`ArrowDown` stepping, and
/// direct numeric typing.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::forms::{HourCycle, TimeField, TimePrecision, TimeValue};
///
/// let tf = TimeField::new("exposure-time")
///     .hour_cycle(HourCycle::H23)
///     .precision(TimePrecision::Millisecond)
///     .value(TimeValue::hms_ms(14, 30, 5, 120));
/// assert_eq!(tf.current_value().millis, 120);
/// ```
#[derive(IntoElement)]
pub struct TimeField {
    id: ElementId,
    style: StyleRefinement,
    control_size: ControlSize,
    hour_cycle: HourCycle,
    precision: TimePrecision,
    value: TimeValue,
    disabled: bool,
    invalid: bool,
    on_change: Option<TimeChangeHandler>,
}

impl TimeField {
    /// Creates a new [`TimeField`] with the given element `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            control_size: ControlSize::Md,
            hour_cycle: HourCycle::H23,
            precision: TimePrecision::Minute,
            value: TimeValue::default(),
            disabled: false,
            invalid: false,
            on_change: None,
        }
    }

    /// Sets the 12-hour or 24-hour clock cycle.
    pub fn hour_cycle(mut self, cycle: HourCycle) -> Self {
        self.hour_cycle = cycle;
        self
    }

    /// Sets the displayed segment precision (`Minute`, `Second`, `Millisecond`).
    pub fn precision(mut self, precision: TimePrecision) -> Self {
        self.precision = precision;
        self
    }

    /// Sets the controlled [`TimeValue`].
    pub fn value(mut self, value: TimeValue) -> Self {
        self.value = value;
        self
    }

    /// Returns the current [`TimeValue`].
    pub fn current_value(&self) -> TimeValue {
        self.value
    }

    /// Marks the field as invalid (`danger` border for `FormField` integration).
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Registers a callback invoked when any segment changes.
    pub fn on_change(
        mut self,
        handler: impl Fn(TimeValue, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for TimeField {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for TimeField {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl ControlSized for TimeField {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

impl RenderOnce for TimeField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = cx.chrono().palette;
        let chrono = cx.chrono();
        let height = self.control_size.scaled_height(chrono);
        let h_pad = chrono.tokens.spacing.sm;
        let seg_pad = chrono.tokens.spacing.xs;
        let text_size = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let radius = chrono.tokens.radii.control;
        let mono = resolve_mono_font(cx);
        let rtl = LayoutDirection::global(cx).is_rtl();

        let edit_state = window.use_keyed_state((self.id.clone(), "edit"), cx, |_, _| {
            TimeEditState::default()
        });
        let pending_focus = edit_state.update(cx, |st, _| st.pending_focus.take());
        if let Some(seg) = pending_focus {
            let seg_id: ElementId = (self.id.clone(), seg.id_suffix()).into();
            resolve_focus_handle(&seg_id, None, window, cx).focus(window, cx);
        }

        let border = if self.disabled {
            palette.disabled_border.hsla()
        } else if self.invalid {
            palette.danger.hsla()
        } else {
            palette.surface_border.hsla()
        };
        let bg = if self.disabled {
            palette.disabled_bg.hsla()
        } else {
            palette.surface_bg.hsla()
        };
        let fg = if self.disabled {
            palette.disabled_text.hsla()
        } else {
            palette.surface_text.hsla()
        };

        let segments = TimeValue::segments(self.precision, self.hour_cycle);
        let mut container = div()
            .id(self.id.clone())
            .role(Role::Group)
            .h(height)
            .min_h(height)
            .px(h_pad)
            .rounded(radius)
            .border_1()
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .flex_row_dir(cx)
            .items_center()
            .gap(px(2.0))
            .font_family(mono)
            .text_size(text_size);

        for (i, &seg) in segments.iter().enumerate() {
            if i > 0 {
                let sep = match seg {
                    TimeSegment::Millisecond => ".",
                    TimeSegment::Period => " ",
                    _ => ":",
                };
                container =
                    container.child(div().text_color(palette.chrome_muted.hsla()).child(sep));
            }

            let seg_id: ElementId = (self.id.clone(), seg.id_suffix()).into();
            let focus_handle = resolve_focus_handle(&seg_id, None, window, cx);
            let is_focused = !self.disabled && focus_handle.is_focused(window);
            let (min_v, max_v) = TimeValue::bounds(seg, self.hour_cycle);
            let cur_v = self.value.get(seg, self.hour_cycle);
            let display = self.value.format_seg(seg, self.hour_cycle);

            let prev_seg = i.checked_sub(1).and_then(|j| segments.get(j).copied());
            let next_seg = segments.get(i + 1).copied();
            let value = self.value;
            let cycle = self.hour_cycle;
            let on_change = self.on_change.clone();
            let es_key = edit_state.clone();
            let es_click = edit_state.clone();

            let el = div()
                .id(seg_id)
                .role(Role::SpinButton)
                .aria_label(seg.a11y_label())
                .aria_numeric_value(cur_v as f64)
                .aria_min_numeric_value(min_v as f64)
                .aria_max_numeric_value(max_v as f64)
                .relative()
                .h_full()
                .min_h(height)
                .px(seg_pad)
                .flex()
                .items_center()
                .justify_center()
                .when(is_focused, |e| {
                    e.bg(palette.surface_selected.hsla())
                        .text_color(palette.accent.hsla())
                })
                .when(!self.disabled, |e| {
                    e.cursor_pointer()
                        .on_click(move |_, _, cx| {
                            es_click.update(cx, |st, _| {
                                st.pending_buf = None;
                                st.pending_digits = 0;
                            });
                        })
                        .on_key_down(move |ev, window, cx| {
                            handle_segment_key(
                                ev, seg, value, cycle, prev_seg, next_seg, rtl, &es_key,
                                &on_change, window, cx,
                            );
                        })
                })
                .child(display)
                .when(!self.disabled, |e| {
                    e.child(FocusRing::rail().focused(is_focused))
                })
                .a11y_disabled(self.disabled)
                .test_support();

            container = container.child(apply_interactive_focus(
                el,
                &focus_handle,
                true,
                self.disabled,
                window,
            ));
        }

        container.refine_style(&self.style)
    }
}
