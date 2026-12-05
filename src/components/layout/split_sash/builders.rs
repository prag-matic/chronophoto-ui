use std::rc::Rc;

use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use super::{SashAxis, SplitSash};
use crate::theme::ChronoAppExt;

/// Visual state for [`render_sash_handle`] shared by [`SplitSash`] and [`super::super::ResizablePaneGroup`].
#[derive(Clone, Copy)]
pub(crate) struct SashHandleVisual<'a> {
    pub(crate) axis: SashAxis,
    pub(crate) recessed: bool,
    pub(crate) hovered: bool,
    pub(crate) active: bool,
    pub(crate) detent: bool,
    pub(crate) focused: bool,
    pub(crate) hover_group: Option<&'a str>,
}

/// Renders the unified Chronophoto resize handle: optional `1px`/`2px` hairline plus a centered
/// `3px × 28px` thumb pill on hover, focus, drag, or magnetic detent.
pub(crate) fn render_sash_handle(visual: SashHandleVisual<'_>, cx: &App) -> Div {
    let chrono = cx.chrono();
    let palette = chrono.palette;
    let is_vert = visual.axis == SashAxis::Vertical;
    let show_pill = visual.hovered || visual.active || visual.detent || visual.focused;
    let rule_col = if visual.recessed {
        gpui_kit::transparent_black()
    } else {
        palette.chrome_border.hsla()
    };
    let pill_w = chrono.typography.scale(px(3.0));
    let pill_len = chrono.typography.scale(px(28.0));
    let pill_col = if visual.detent {
        palette.info.hsla()
    } else if visual.active {
        palette.accent.hsla()
    } else if visual.focused {
        palette.focus_ring.hsla()
    } else {
        palette.chrome_muted.hsla()
    };

    div()
        .relative()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .when(!visual.recessed, |el| {
            el.child(
                div()
                    .when(is_vert, |el| el.w(px(1.0)).h_full())
                    .when(!is_vert, |el| el.h(px(1.0)).w_full())
                    .bg(rule_col),
            )
        })
        .when(show_pill || visual.hover_group.is_some(), |el| {
            let mut pill = div()
                .absolute()
                .when(is_vert, |e| e.w(pill_w).h(pill_len))
                .when(!is_vert, |e| e.h(pill_w).w(pill_len))
                .bg(pill_col);
            if !show_pill && let Some(group) = visual.hover_group {
                pill = pill.opacity(0.0).group_hover(group, |s| s.opacity(1.0));
            }
            el.child(pill)
        })
}

impl SplitSash {
    /// Creates a new [`SplitSash`] with `id` and `axis`.
    pub fn new(id: impl Into<ElementId>, axis: SashAxis) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            axis,
            active: false,
            snapped: false,
            recessed: false,
            detent_flash: 0.0,
            readout: None,
            tooltip: None,
            tab_stop: true,
            focus_ring_enabled: true,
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

    /// Hides the resting `1px` hairline so the sash sits cleanly inside a [`crate::components::layout::PaneBay`] gutter.
    pub fn recessed(mut self, recessed: bool) -> Self {
        self.recessed = recessed;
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
        self.on_mouse_down = Some(Rc::new(handler));
        self
    }

    /// Registers a double-click handler to snap/reset the pane size.
    pub fn on_double_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_double_click = Some(Rc::new(handler));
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
    /// inverted for `SashAxis::Vertical` in RTL).
    pub fn on_step(mut self, handler: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_step = Some(Rc::new(handler));
        self
    }

    /// Registers a keyboard reset callback invoked when `Home` is pressed while focused.
    pub fn on_reset(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_reset = Some(Rc::new(handler));
        self
    }
}
