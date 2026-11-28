//! Unified vertical/horizontal split resize sash with magnetic detent flash and readout pill.

use gpui_kit::base::InteractiveElementExt;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::{
    DoubleClickHandler, MouseDownHandler, SashResetHandler, SashStepHandler,
    apply_interactive_focus, is_keyboard_focused, resolve_focus_handle, resolve_mono_font,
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
#[derive(IntoElement)]
pub struct SplitSash {
    id: ElementId,
    axis: SashAxis,
    active: bool,
    snapped: bool,
    detent_flash: f32,
    readout: Option<SharedString>,
    tooltip: Option<SharedString>,
    tab_stop: bool,
    focus_handle: Option<FocusHandle>,
    on_mouse_down: Option<MouseDownHandler>,
    on_double_click: Option<DoubleClickHandler>,
    on_step: Option<SashStepHandler>,
    on_reset: Option<SashResetHandler>,
}

impl SplitSash {
    /// Creates a new [`SplitSash`] with `id` and `axis`.
    pub fn new(id: impl Into<ElementId>, axis: SashAxis) -> Self {
        Self {
            id: id.into(),
            axis,
            active: false,
            snapped: false,
            detent_flash: 0.0,
            readout: None,
            tooltip: None,
            tab_stop: true,
            focus_handle: None,
            on_mouse_down: None,
            on_double_click: None,
            on_step: None,
            on_reset: None,
        }
    }

    /// Marks the sash as actively dragged.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Marks the sash as snapped to its default detent.
    pub fn snapped(mut self, snapped: bool) -> Self {
        self.snapped = snapped;
        self
    }

    /// Sets the normalized `[0.0..=1.0]` magnetic detent flash intensity.
    pub fn detent_flash(mut self, intensity: f32) -> Self {
        self.detent_flash = intensity;
        self
    }

    /// Sets the floating readout pill label shown while `active` is `true`.
    pub fn readout(mut self, label: impl Into<SharedString>) -> Self {
        self.readout = Some(label.into());
        self
    }

    /// Sets an optional floating readout pill label.
    pub fn maybe_readout(mut self, label: Option<impl Into<SharedString>>) -> Self {
        self.readout = label.map(Into::into);
        self
    }

    /// Registers a left-button mouse-down handler to begin dragging.
    pub fn on_mouse_down(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_mouse_down = Some(Box::new(handler));
        self
    }

    /// Registers a double-click handler to snap/reset the pane size.
    pub fn on_double_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_double_click = Some(Box::new(handler));
        self
    }

    /// Sets an optional hover tooltip string.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Sets whether this sash participates in `Tab` focus traversal (default `true`).
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    /// Binds a caller-owned [`FocusHandle`] instead of allocating keyed focus state.
    pub fn track_focus(mut self, focus_handle: &FocusHandle) -> Self {
        self.focus_handle = Some(focus_handle.clone());
        self
    }

    /// Registers a keyboard resize step callback (`delta` is `-16px`/`+16px`, or `±48px` with `Shift`,
    /// negative for Left/Up and positive for Right/Down).
    pub fn on_step(mut self, handler: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_step = Some(Box::new(handler));
        self
    }

    /// Registers a keyboard reset callback invoked when `Home` is pressed while focused.
    pub fn on_reset(mut self, handler: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_reset = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for SplitSash {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let is_focused = is_keyboard_focused(&focus_handle, false, window);

        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let header_size = chrono
            .typography
            .scale(chrono.tokens.typography.header.size);
        let pill_radius = chrono.tokens.radii.badge;
        let mono = resolve_mono_font(cx);

        let hover_bg = palette.surface_hover.hsla();
        let is_detent = self.detent_flash > 0.05 || (self.active && self.snapped);
        let rule_thickness = if self.active || self.detent_flash > 0.05 || is_focused {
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
        let on_step = self.on_step;
        let on_reset = self.on_reset;
        let has_key_handlers = on_step.is_some() || on_reset.is_some();

        let base = div()
            .id(self.id)
            .role(Role::Splitter)
            .flex_shrink_0()
            .flex()
            .relative()
            .hover(move |s| s.bg(hover_bg))
            .when_some(self.tooltip, |el, tip| {
                el.tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            })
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
                        (SashAxis::Vertical, "left") | (SashAxis::Horizontal, "up") => Some(-step),
                        (SashAxis::Vertical, "right") | (SashAxis::Horizontal, "down") => {
                            Some(step)
                        }
                        _ => None,
                    };
                    if let Some(d) = delta {
                        if let Some(ref handler) = on_step {
                            handler(&d, window, cx);
                            cx.stop_propagation();
                        }
                    } else if ev.keystroke.key == "home"
                        && let Some(ref handler) = on_reset
                    {
                        handler(&(), window, cx);
                        cx.stop_propagation();
                    }
                })
            });

        let base = apply_interactive_focus(base, &focus_handle, self.tab_stop, false, window);

        let positioned = match self.axis {
            SashAxis::Vertical => base
                .w(px(7.0))
                .h_full()
                .justify_center()
                .cursor_col_resize()
                .child(div().w(px(rule_thickness)).h_full().bg(rule_color)),
            SashAxis::Horizontal => base
                .h(px(7.0))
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
                let pill = div()
                    .absolute()
                    .px_2()
                    .py_0p5()
                    .rounded(pill_radius)
                    .bg(pill_bg)
                    .border_1()
                    .border_color(pill_border)
                    .shadow_md()
                    .font_family(mono)
                    .text_size(header_size)
                    .text_color(pill_fg)
                    .whitespace_nowrap()
                    .child(label);
                let pill = match self.axis {
                    SashAxis::Vertical => pill.left(px(10.0)).top(px(14.0)),
                    SashAxis::Horizontal => pill.right(px(16.0)).top(px(-24.0)),
                };
                el.child(deferred(pill).with_priority(10))
            })
        })
    }
}
