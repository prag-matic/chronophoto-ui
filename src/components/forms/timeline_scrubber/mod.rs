//! Horizontal media/instrument [`TimelineScrubber`] with cue markers, loop range, and hover preview.

mod builders;

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::base::{Disableable, ElementExt as _, FocusableExt, LayoutDirection, StyledExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::a11y::A11yExt as _;
use crate::components::shared::{GridTone, apply_interactive_focus, resolve_focus_handle};
use crate::theme::ChronoAppExt;

use builders::{ScrubberInteraction, ratio_from_pos};
pub use builders::{TimelineHoverPoint, TimelineMarker};

type SeekHandler = Rc<dyn Fn(f64, &mut Window, &mut App)>;
type HoverHandler = Rc<dyn Fn(Option<TimelineHoverPoint>, &mut Window, &mut App)>;

/// `0px`-radius horizontal timeline scrubber (`24px` hit height) with chapter/cue markers,
/// A-B loop range highlight, buffered progress, and hover-preview coordinates.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::forms::{TimelineMarker, TimelineScrubber};
///
/// let scrubber = TimelineScrubber::new("media-timeline")
///     .progress(0.35)
///     .buffered(0.6)
///     .loop_range(Some((0.2, 0.5)))
///     .markers(vec![TimelineMarker::new(0.25).label("Chapter 2")])
///     .on_seek(|_pos, _, _| {});
/// let _ = scrubber;
/// ```
#[derive(IntoElement)]
pub struct TimelineScrubber {
    pub(super) id: ElementId,
    pub(super) style: StyleRefinement,
    pub(super) progress: f64,
    pub(super) buffered: Option<f64>,
    pub(super) loop_range: Option<(f64, f64)>,
    pub(super) markers: Vec<TimelineMarker>,
    pub(super) step: f64,
    pub(super) disabled: bool,
    pub(super) focus_ring_enabled: bool,
    pub(super) accessibility_label: Option<SharedString>,
    pub(super) focus_handle: Option<FocusHandle>,
    pub(super) on_seek: Option<SeekHandler>,
    pub(super) on_hover: Option<HoverHandler>,
}

impl Styled for TimelineScrubber {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for TimelineScrubber {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl FocusableExt for TimelineScrubber {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl RenderOnce for TimelineScrubber {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let state = window.use_keyed_state((self.id.clone(), "scrubber-state"), cx, |_, _| {
            Rc::new(RefCell::new(ScrubberInteraction::default()))
        });
        let state_ref = state.read(cx).clone();
        let is_active = {
            let st = state_ref.borrow();
            st.hovered || st.dragging
        };

        let chrono = cx.chrono();
        let palette = chrono.palette;
        let hit_h = chrono.typography.scale(px(24.0));
        let track_h = chrono
            .typography
            .scale(if is_active { px(6.0) } else { px(4.0) });
        let thumb_sz = chrono
            .typography
            .scale(if is_active { px(12.0) } else { px(8.0) });
        let marker_w = chrono.typography.scale(px(2.0));

        let progress = self.progress.clamp(0.0, 1.0);
        let buffered = self.buffered.map(|b| b.clamp(0.0, 1.0));
        let loop_range = self.loop_range.map(|(a, b)| {
            let lo = a.clamp(0.0, 1.0);
            let hi = b.clamp(0.0, 1.0);
            (lo.min(hi), lo.max(hi))
        });

        let fill_col = if self.disabled {
            palette.disabled_text.hsla()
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

        let on_seek = self.on_seek;
        let on_hover = self.on_hover;
        let step = self.step;
        let disabled = self.disabled;

        let track_bar = div()
            .w_full()
            .h(track_h)
            .bg(palette.track_bg.hsla())
            .border_1()
            .border_color(border_col)
            .relative()
            .when_some(buffered, |el, buf| {
                el.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .when(!rtl, |el| el.left_0())
                        .when(rtl, |el| el.right_0())
                        .w(relative(buf as f32))
                        .bg(palette.chrome_hover.hsla()),
                )
            })
            .when_some(loop_range, |el, (lo, hi)| {
                let width = (hi - lo).max(0.0) as f32;
                el.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .when(!rtl, |el| el.left(relative(lo as f32)))
                        .when(rtl, |el| el.right(relative(lo as f32)))
                        .w(relative(width))
                        .bg(palette.info.hsla().opacity(0.45)),
                )
            })
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .when(!rtl, |el| el.left_0())
                    .when(rtl, |el| el.right_0())
                    .w(relative(progress as f32))
                    .bg(fill_col),
            )
            .children(self.markers.into_iter().map(|marker| {
                let pos = marker.position.clamp(0.0, 1.0) as f32;
                let col = match marker.tone {
                    GridTone::Danger => palette.danger.hsla(),
                    GridTone::Primary => palette.accent.hsla(),
                    _ => palette.chrome_muted.hsla(),
                };
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .w(marker_w)
                    .when(!rtl, |el| el.left(relative(pos)).ml(-marker_w * 0.5))
                    .when(rtl, |el| el.right(relative(pos)).mr(-marker_w * 0.5))
                    .bg(col)
            }));

        let el = div()
            .id(self.id.clone())
            .track_focus(&focus_handle)
            .h(hit_h)
            .w_full()
            .min_w(chrono.typography.scale(px(80.0)))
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
                let cb_down = on_seek.clone();
                let fh_down = focus_handle.clone();
                let st_move = state_ref.clone();
                let cb_move = on_seek.clone();
                let hv_move = on_hover.clone();
                let st_up = state_ref.clone();
                let st_out = state_ref.clone();
                let st_hover = state_ref.clone();
                let hv_out = on_hover.clone();
                let cb_key = on_seek.clone();
                el.on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                    fh_down.focus(window, cx);
                    let bounds = {
                        let mut st = st_down.borrow_mut();
                        st.dragging = true;
                        st.bounds
                    };
                    let (ratio, _) = ratio_from_pos(bounds, ev.position.x, rtl);
                    if let Some(cb) = &cb_down {
                        cb(ratio, window, cx);
                    }
                })
                .on_mouse_move(move |ev, window, cx| {
                    let (dragging, bounds) = {
                        let st = st_move.borrow();
                        (st.dragging, st.bounds)
                    };
                    let (ratio, local_x) = ratio_from_pos(bounds, ev.position.x, rtl);
                    if dragging && let Some(cb) = &cb_move {
                        cb(ratio, window, cx);
                    }
                    if let Some(hv) = &hv_move {
                        hv(Some(TimelineHoverPoint { ratio, local_x }), window, cx);
                    }
                })
                .on_hover(move |hovered, window, cx| {
                    st_hover.borrow_mut().hovered = *hovered;
                    if !*hovered && let Some(hv) = &hv_out {
                        hv(None, window, cx);
                    }
                })
                .on_mouse_up(MouseButton::Left, move |_, _, _| {
                    st_up.borrow_mut().dragging = false;
                })
                .on_mouse_up_out(MouseButton::Left, move |_, _, _| {
                    st_out.borrow_mut().dragging = false;
                })
                .on_key_down(move |ev, window, cx| {
                    let next = match ev.keystroke.key.as_str() {
                        "left" | "down" => Some((progress - step).clamp(0.0, 1.0)),
                        "right" | "up" => Some((progress + step).clamp(0.0, 1.0)),
                        "home" => Some(0.0),
                        "end" => Some(1.0),
                        _ => None,
                    };
                    if let Some(v) = next
                        && let Some(cb) = &cb_key
                    {
                        cb(v, window, cx);
                    }
                })
            })
            .child(track_bar)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .w(thumb_sz)
                    .when(!rtl, |el| {
                        el.left(relative(progress as f32)).ml(-thumb_sz * 0.5)
                    })
                    .when(rtl, |el| {
                        el.right(relative(progress as f32)).mr(-thumb_sz * 0.5)
                    })
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(div().w(thumb_sz).h(thumb_sz).bg(thumb_col)),
            );

        apply_interactive_focus(el, &focus_handle, self.focus_ring_enabled, disabled, window)
            .a11y_disabled(disabled)
            .refine_style(&self.style)
    }
}
