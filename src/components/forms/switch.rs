//! `0px` shutter-housing toggle switch wrapping `gpui_base::Switch` with `spring` shuttle.

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{
    Disableable, FocusableExt, LogicalStyledExt, Selectable, Spring, StyledExt as _,
    Switch as BaseSwitch, spring,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::{FocusRing, resolve_focus_handle, resolve_mono_font};
use crate::theme::ChronoAppExt;

/// Callback invoked when a [`Switch`] changes its boolean state.
pub type SwitchChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// `0px` shutter-housing switch (`36×18` scaled by `ui_scale`) with a `14×12` `spring`-animated
/// shuttle (`2×6px` detent notch, instant under `cx.reduce_motion()`), `-2px` outer focus halo,
/// optional label/description, and trailing slot.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::forms::Switch;
///
/// let sw = Switch::new("reduce-motion")
///     .checked(true)
///     .label("Reduce motion")
///     .description("Disables spring and fade animations.");
/// assert!(sw.is_selected());
/// ```
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    style: StyleRefinement,
    checked: bool,
    disabled: bool,
    focus_ring_enabled: bool,
    tab_stop: bool,
    label: Option<SharedString>,
    description: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    trailing: Option<AnyElement>,
    focus_handle: Option<FocusHandle>,
    on_change: Option<SwitchChangeHandler>,
}

impl Switch {
    /// Creates a new [`Switch`] with `id` (defaults to unchecked).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            checked: false,
            disabled: false,
            focus_ring_enabled: true,
            tab_stop: true,
            label: None,
            description: None,
            accessibility_label: None,
            trailing: None,
            focus_handle: None,
            on_change: None,
        }
    }

    /// Sets whether the switch is on (`checked`).
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Sets an optional inline label beside the switch housing.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets an optional muted helper description below the label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets an optional trailing element (for example a `GridBadge`).
    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_any_element());
        self
    }

    /// Sets an explicit accessibility label (defaults to `label`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Disables pointer and keyboard activation and applies `disabled_*` palette roles.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets whether this switch participates in `Tab` focus traversal (default `true`).
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    /// Binds a caller-owned [`FocusHandle`] instead of allocating keyed focus state.
    pub fn track_focus(mut self, focus_handle: &FocusHandle) -> Self {
        self.focus_handle = Some(focus_handle.clone());
        self
    }

    /// Registers a callback invoked with the next boolean state when toggled.
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for Switch {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for Switch {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Selectable for Switch {
    fn selected(self, selected: bool) -> Self {
        self.checked(selected)
    }

    fn is_selected(&self) -> bool {
        self.checked
    }
}

impl FocusableExt for Switch {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let is_focused = !self.disabled && focus_handle.is_focused(window);
        let aria_label = self.accessibility_label.or_else(|| self.label.clone());

        let target = if self.checked { 1.0_f32 } else { 0.0_f32 };
        let pos = if cx.reduce_motion() {
            target
        } else {
            spring(
                (self.id.clone(), "shuttle"),
                target,
                Spring::new(Duration::from_millis(160)),
                window,
                cx,
            )
            .clamp(0.0, 1.0)
        };

        let mono = resolve_mono_font(cx);
        let chrono = cx.chrono();
        let palette = chrono.palette;
        let body_size = chrono.typography.scale_token(chrono.tokens.typography.body);
        let micro_size = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let track_w = chrono.typography.scale(px(36.0));
        let track_h = chrono.typography.scale(px(18.0));
        let shuttle_w = chrono.typography.scale(px(14.0));
        let shuttle_h = chrono.typography.scale(px(12.0));
        let inset = chrono.typography.scale(px(2.0));
        let (track_bg, track_border, shuttle_bg, notch_bg, label_fg) = if self.disabled {
            (
                palette.disabled_bg.hsla(),
                palette.disabled_border.hsla(),
                palette.disabled_text.hsla(),
                palette.input_bg.hsla(),
                palette.disabled_text.hsla(),
            )
        } else if self.checked {
            (
                palette.accent.hsla(),
                palette.accent.hsla(),
                palette.accent_foreground.hsla(),
                palette.accent.hsla(),
                palette.chrome_text.hsla(),
            )
        } else {
            (
                palette.input_bg.hsla(),
                palette.chrome_border.hsla(),
                palette.chrome_text.hsla(),
                palette.input_bg.hsla(),
                palette.chrome_text.hsla(),
            )
        };
        let inner_w = track_w - px(2.0);
        let inner_h = track_h - px(2.0);
        let travel = (inner_w - shuttle_w - inset * 2.0).max(px(0.0));
        let shuttle_start = inset + travel * pos;
        let shuttle_top = ((inner_h - shuttle_h) * 0.5).max(px(0.0));

        let (hover_bg, hover_border) = match self.checked {
            true => (palette.accent_hover.hsla(), palette.accent_hover.hsla()),
            false => (palette.surface_hover.hsla(), palette.accent.hsla()),
        };

        let housing = div()
            .relative()
            .w(track_w)
            .h(track_h)
            .flex_shrink_0()
            .bg(track_bg)
            .border_1()
            .border_color(track_border)
            .when(!self.disabled, |el| {
                el.group_hover("switch", move |s| s.bg(hover_bg).border_color(hover_border))
            })
            .flex()
            .items_center()
            .child(
                div()
                    .absolute()
                    .top(shuttle_top)
                    .inset_s(shuttle_start, cx)
                    .w(shuttle_w)
                    .h(shuttle_h)
                    .bg(shuttle_bg)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .w(chrono.typography.scale(px(2.0)))
                            .h(chrono.typography.scale(px(6.0)))
                            .bg(notch_bg),
                    ),
            )
            .when(!self.disabled, |el| {
                el.child(
                    FocusRing::outer_halo()
                        .focused(is_focused)
                        .focus_ring(self.focus_ring_enabled),
                )
            });

        let switch = BaseSwitch::new(self.id)
            .group("switch")
            .checked(self.checked)
            .disabled(self.disabled)
            .tab_stop(self.tab_stop)
            .track_focus(&focus_handle)
            .when_some(aria_label, |el, l| el.accessibility_label(l))
            .when_some(self.on_change, |el, handler| {
                el.on_change(move |next, _ev, window, cx| handler(next, window, cx))
            })
            .flex_row_dir(cx)
            .items_center()
            .gap(chrono.tokens.spacing.sm)
            .min_h(px(24.0))
            .when(!self.disabled, |el| el.cursor_pointer())
            .when(self.disabled, |el| el.cursor_default())
            .child(housing)
            .when(self.label.is_some() || self.description.is_some(), |el| {
                el.child(super::control_label_col(
                    mono,
                    body_size,
                    micro_size,
                    label_fg,
                    palette.chrome_muted.hsla(),
                    self.label,
                    self.description,
                ))
            })
            .when_some(self.trailing, |el, trailing| el.child(trailing))
            .refine_style(&self.style);
        RenderOnce::render(switch, window, cx)
    }
}
