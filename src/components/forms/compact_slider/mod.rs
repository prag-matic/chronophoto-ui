//! Compact inline horizontal fader [`CompactSlider`] for dense toolbars and transport strips.

mod builders;

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::base::{Disableable, ElementExt as _, FocusableExt, LayoutDirection, StyledExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::a11y::A11yExt as _;
use crate::components::shared::{FocusRing, apply_interactive_focus, resolve_focus_handle};
use crate::theme::ChronoAppExt;

type ChangeHandler = Rc<dyn Fn(f64, &mut Window, &mut App)>;

#[derive(Default)]
struct CompactSliderInteraction {
    dragging: bool,
    bounds: Bounds<Pixels>,
}

/// Compact `0px` inline horizontal fader (`24px` hit height, `4px` track, `6px` needle thumb)
/// with optional overdrive threshold zone, mouse-wheel stepping, and double-click reset.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::forms::CompactSlider;
///
/// let vol = CompactSlider::new("volume-fader")
///     .min(0.0)
///     .max(1.5)
///     .value(0.8)
///     .default_value(1.0)
///     .threshold(1.0)
///     .accessibility_label("Volume");
/// let _ = vol;
/// ```
#[derive(IntoElement)]
pub struct CompactSlider {
    pub(super) id: ElementId,
    pub(super) style: StyleRefinement,
    pub(super) min: f64,
    pub(super) max: f64,
    pub(super) value: f64,
    pub(super) step: f64,
    pub(super) default_value: Option<f64>,
    pub(super) threshold: Option<f64>,
    pub(super) disabled: bool,
    pub(super) focus_ring_enabled: bool,
    pub(super) accessibility_label: Option<SharedString>,
    pub(super) focus_handle: Option<FocusHandle>,
    pub(super) on_change: Option<ChangeHandler>,
}

impl Styled for CompactSlider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for CompactSlider {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl FocusableExt for CompactSlider {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

fn ratio_from_x(bounds: Bounds<Pixels>, x: Pixels, rtl: bool) -> f64 {
    let w = f32::from(bounds.size.width).max(1.0);
    let raw = ((f32::from(x) - f32::from(bounds.origin.x)) / w).clamp(0.0, 1.0) as f64;
    if rtl { 1.0 - raw } else { raw }
}

impl RenderOnce for CompactSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let state = window.use_keyed_state((self.id.clone(), "interaction"), cx, |_, _| {
            Rc::new(RefCell::new(CompactSliderInteraction::default()))
        });
        let state_ref = state.read(cx).clone();

        let chrono = cx.chrono();
        let palette = chrono.palette;
        let hit_h = chrono.typography.scale(px(24.0));
        let track_h = chrono.typography.scale(px(4.0));
        let thumb_w = chrono.typography.scale(px(6.0));
        let thumb_h = chrono.typography.scale(px(14.0));

        let min = self.min;
        let max = if self.max > min { self.max } else { min + 1.0 };
        let span = max - min;
        let value = self.value.clamp(min, max);
        let pct = ((value - min) / span).clamp(0.0, 1.0) as f32;
        let over_threshold = self.threshold.is_some_and(|t| value > t);

        let fill_col = if self.disabled {
            palette.disabled_text.hsla()
        } else if over_threshold {
            palette.warning.hsla()
        } else {
            palette.accent.hsla()
        };
        let thumb_col = if self.disabled {
            palette.disabled_text.hsla()
        } else {
            palette.chrome_text.hsla()
        };
        let border_col = if self.disabled {
            palette.disabled_border.hsla()
        } else {
            palette.chrome_border.hsla()
        };

        let on_change = self.on_change;
        let step = self.step;
        let default_val = self.default_value;
        let disabled = self.disabled;

        let el = div()
            .id(self.id.clone())
            .track_focus(&focus_handle)
            .h(hit_h)
            .min_w(chrono.typography.scale(px(48.0)))
            .relative()
            .flex()
            .items_center()
            .cursor(if disabled {
                CursorStyle::Arrow
            } else {
                CursorStyle::PointingHand
            })
            .on_prepaint({
                let st = state_ref.clone();
                move |bounds, _, _| {
                    st.borrow_mut().bounds = bounds;
                }
            })
            .when(!disabled, |el| {
                let st_down = state_ref.clone();
                let cb_down = on_change.clone();
                let fh_down = focus_handle.clone();
                let st_move = state_ref.clone();
                let cb_move = on_change.clone();
                let st_up = state_ref.clone();
                let st_out = state_ref.clone();
                let cb_wheel = on_change.clone();
                let cb_key = on_change.clone();
                el.on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                    fh_down.focus(window, cx);
                    if ev.click_count >= 2
                        && let Some(def) = default_val
                    {
                        if let Some(cb) = &cb_down {
                            cb(def.clamp(min, max), window, cx);
                        }
                        return;
                    }
                    let bounds = {
                        let mut st = st_down.borrow_mut();
                        st.dragging = true;
                        st.bounds
                    };
                    let next = min + ratio_from_x(bounds, ev.position.x, rtl) * span;
                    if let Some(cb) = &cb_down {
                        cb(next, window, cx);
                    }
                })
                .on_mouse_move(move |ev, window, cx| {
                    let (dragging, bounds) = {
                        let st = st_move.borrow();
                        (st.dragging, st.bounds)
                    };
                    if dragging && let Some(cb) = &cb_move {
                        let next = min + ratio_from_x(bounds, ev.position.x, rtl) * span;
                        cb(next, window, cx);
                    }
                })
                .on_mouse_up(MouseButton::Left, move |_, _, _| {
                    st_up.borrow_mut().dragging = false;
                })
                .on_mouse_up_out(MouseButton::Left, move |_, _, _| {
                    st_out.borrow_mut().dragging = false;
                })
                .on_scroll(move |ev, window, cx| {
                    let delta_y = f32::from(ev.delta.pixel_delta(px(16.0)).y);
                    let dir = if delta_y > 0.0 { 1.0 } else { -1.0 };
                    let next = (value + step * dir).clamp(min, max);
                    if let Some(cb) = &cb_wheel {
                        cb(next, window, cx);
                    }
                })
                .on_key_down(move |ev, window, cx| {
                    let next = match ev.keystroke.key.as_str() {
                        "left" | "down" => Some((value - step).clamp(min, max)),
                        "right" | "up" => Some((value + step).clamp(min, max)),
                        "home" => Some(min),
                        "end" => Some(max),
                        _ => None,
                    };
                    if let Some(v) = next
                        && let Some(cb) = &cb_key
                    {
                        cb(v, window, cx);
                    }
                })
            })
            .child(
                div()
                    .w_full()
                    .h(track_h)
                    .bg(palette.track_bg.hsla())
                    .border_1()
                    .border_color(border_col)
                    .relative()
                    .child(
                        div()
                            .h_full()
                            .w(relative(pct))
                            .when(rtl, |el| el.ml_auto())
                            .bg(fill_col),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .w(thumb_w)
                    .when(!rtl, |el| el.left(relative(pct)).ml(-thumb_w * 0.5))
                    .when(rtl, |el| el.right(relative(pct)).mr(-thumb_w * 0.5))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(div().w(thumb_w).h(thumb_h).bg(thumb_col)),
            );

        let _ = FocusRing::outer_halo();
        apply_interactive_focus(el, &focus_handle, self.focus_ring_enabled, disabled, window)
            .a11y_disabled(disabled)
            .refine_style(&self.style)
    }
}
