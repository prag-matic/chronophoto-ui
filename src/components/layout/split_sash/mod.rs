//! Unified vertical/horizontal split resize sash with magnetic detent flash and readout pill.

mod builders;

use gpui_kit::accesskit;
use gpui_kit::base::{
    FocusableExt, InteractiveElementExt, LayoutDirection, LogicalStyledExt as _, StyledExt as _,
    TestSupportExt as _,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::{
    CloseHandler, DoubleClickHandler, GridTooltipExt as _, LayerPriority, MouseDownHandler,
    SashStepHandler, apply_interactive_focus, apply_shadow_for_palette, is_keyboard_focused,
    resolve_focus_handle, resolve_mono_font,
};
use crate::theme::ChronoAppExt;

/// Orientation of a [`SplitSash`] resize handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SashAxis {
    /// Vertical divider between left/right panes (`cursor_col_resize`).
    Vertical,
    /// Horizontal divider between top/bottom panes (`cursor_row_resize`).
    Horizontal,
}

/// Unified vertical or horizontal resize sash with magnetic detent flash and optional
/// floating pixel readout pill while dragging.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::layout::{SashAxis, SplitSash};
///
/// let sash = SplitSash::new("sidebar-sash", SashAxis::Vertical)
///     .snapped(true)
///     .on_step(|_delta, _window, _cx| {})
///     .on_reset(|_window, _cx| {})
///     .focus_ring(true);
/// let _ = sash;
/// ```
#[derive(IntoElement)]
pub struct SplitSash {
    pub(super) id: ElementId,
    pub(super) style: StyleRefinement,
    pub(super) axis: SashAxis,
    pub(super) active: bool,
    pub(super) snapped: bool,
    pub(super) detent_flash: f32,
    pub(super) readout: Option<SharedString>,
    pub(super) tooltip: Option<SharedString>,
    pub(super) tab_stop: bool,
    pub(super) focus_ring_enabled: bool,
    pub(super) focus_handle: Option<FocusHandle>,
    pub(super) on_mouse_down: Option<MouseDownHandler>,
    pub(super) on_double_click: Option<DoubleClickHandler>,
    pub(super) on_step: Option<SashStepHandler>,
    pub(super) on_reset: Option<CloseHandler>,
}

impl Styled for SplitSash {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl FocusableExt for SplitSash {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl RenderOnce for SplitSash {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let is_focused =
            self.focus_ring_enabled && is_keyboard_focused(&focus_handle, false, window);
        let is_rtl = LayoutDirection::global(cx).is_rtl();
        let detent_flash = if cx.reduce_motion() {
            0.0
        } else {
            self.detent_flash
        };

        let (palette, header_size, pill_radius, hit_size, v_inset, v_top, h_inset, h_top) = {
            let chrono = cx.chrono();
            (
                chrono.palette,
                chrono
                    .typography
                    .scale_token(chrono.tokens.typography.header),
                chrono.tokens.radii.badge,
                chrono.typography.scale(px(7.0)),
                chrono.typography.scale(px(10.0)),
                chrono.typography.scale(px(14.0)),
                chrono.typography.scale(px(16.0)),
                chrono.typography.scale(px(-24.0)),
            )
        };
        let mono = resolve_mono_font(cx);

        let hover_bg = palette.surface_hover.hsla();
        let is_detent = detent_flash > 0.05 || (self.active && self.snapped);
        let rule_thickness = if self.active || detent_flash > 0.05 || is_focused {
            2.0
        } else {
            1.0
        };
        let rule_color = if is_detent {
            palette.info.hsla()
        } else if self.active {
            palette.accent.hsla()
        } else if is_focused {
            palette.focus_ring.hsla()
        } else {
            palette.chrome_border.hsla()
        };

        let axis = self.axis;
        let orientation = match axis {
            SashAxis::Vertical => accesskit::Orientation::Vertical,
            SashAxis::Horizontal => accesskit::Orientation::Horizontal,
        };
        let on_step = self.on_step;
        let on_reset = self.on_reset;
        let has_key_handlers = on_step.is_some() || on_reset.is_some();

        let base = div()
            .id(self.id)
            .role(Role::Splitter)
            .aria_orientation(orientation)
            .flex_shrink_0()
            .flex()
            .relative()
            .hover(move |s| s.bg(hover_bg))
            .when_some(self.tooltip, |el, tip| el.grid_tooltip(tip))
            .when_some(self.on_mouse_down, |el, handler| {
                el.on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                    handler(ev, window, cx)
                })
            })
            .when_some(self.on_double_click, |el, handler| {
                el.on_double_click(move |ev, window, cx| handler(ev, window, cx))
            })
            .when(has_key_handlers, |el| {
                el.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    let step = if ev.keystroke.modifiers.shift {
                        48.0
                    } else {
                        16.0
                    };
                    let delta = match (axis, ev.keystroke.key.as_str()) {
                        (SashAxis::Vertical, "left") => Some(if is_rtl { step } else { -step }),
                        (SashAxis::Vertical, "right") => Some(if is_rtl { -step } else { step }),
                        (SashAxis::Horizontal, "up") => Some(-step),
                        (SashAxis::Horizontal, "down") => Some(step),
                        _ => None,
                    };
                    if let Some(d) = delta {
                        if let Some(ref handler) = on_step {
                            handler(d, window, cx);
                            cx.stop_propagation();
                        }
                    } else if ev.keystroke.key == "home"
                        && let Some(ref handler) = on_reset
                    {
                        handler(window, cx);
                        cx.stop_propagation();
                    }
                })
            })
            .refine_style(&self.style)
            .test_support();

        let base = apply_interactive_focus(base, &focus_handle, self.tab_stop, false, window);

        let positioned = match self.axis {
            SashAxis::Vertical => base
                .w(hit_size)
                .h_full()
                .justify_center()
                .cursor_col_resize()
                .child(div().w(px(rule_thickness)).h_full().bg(rule_color)),
            SashAxis::Horizontal => base
                .h(hit_size)
                .w_full()
                .items_center()
                .cursor_row_resize()
                .child(div().h(px(rule_thickness)).w_full().bg(rule_color)),
        };

        let pill_border = if self.snapped {
            palette.info.hsla()
        } else {
            palette.accent.hsla()
        };
        let pill_bg = palette.popover_bg.hsla();
        let pill_fg = palette.chrome_text.hsla();

        positioned.when(self.active, |el| {
            el.when_some(self.readout, |el, label| {
                let pill = apply_shadow_for_palette(
                    div()
                        .absolute()
                        .px_2()
                        .py_0p5()
                        .rounded(pill_radius)
                        .bg(pill_bg)
                        .border_1()
                        .border_color(pill_border)
                        .font_family(mono)
                        .text_size(header_size)
                        .text_color(pill_fg)
                        .whitespace_nowrap()
                        .child(label),
                    &palette,
                );
                let pill = match self.axis {
                    SashAxis::Vertical => pill.inset_s(v_inset, cx).top(v_top),
                    SashAxis::Horizontal => pill.inset_e(h_inset, cx).top(h_top),
                };
                el.child(deferred(pill).with_priority(LayerPriority::POPUP))
            })
        })
    }
}
