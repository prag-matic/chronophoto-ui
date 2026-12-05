//! `0px` square-well checkbox wrapping `gpui_base::Checkbox` with `Indeterminate` support.

use std::rc::Rc;

use gpui_kit::assets::IconName;
pub use gpui_kit::base::CheckboxState;
use gpui_kit::base::{
    Checkbox as BaseCheckbox, Disableable, FocusableExt, LogicalStyledExt, Selectable,
    StyledExt as _,
};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::{FocusRing, resolve_focus_handle, resolve_mono_font};
use crate::motion::{chrono_spring, chrono_transition};
use crate::theme::ChronoAppExt;

/// Callback invoked when a [`Checkbox`] changes its [`CheckboxState`].
pub type CheckboxChangeHandler = Rc<dyn Fn(CheckboxState, &mut Window, &mut App)>;

/// `0px` recessed-well checkbox (`16×16` scaled by `ui_scale`) with [`CheckboxState::Indeterminate`]
/// `8×2px` calibration bar, `-2px` outer focus halo, optional label/description, and trailing slot.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::forms::{Checkbox, CheckboxState};
///
/// let cb = Checkbox::new("autosave")
///     .state(CheckboxState::Indeterminate)
///     .label("Auto-save")
///     .description("Writes changes immediately.");
/// let _ = cb;
/// ```
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    style: StyleRefinement,
    state: CheckboxState,
    disabled: bool,
    focus_ring_enabled: bool,
    tab_stop: bool,
    label: Option<SharedString>,
    description: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    trailing: Option<AnyElement>,
    focus_handle: Option<FocusHandle>,
    on_change: Option<CheckboxChangeHandler>,
}

impl Checkbox {
    /// Creates a new [`Checkbox`] with `id` (defaults to [`CheckboxState::Unchecked`]).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            state: CheckboxState::Unchecked,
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

    /// Sets the controlled [`CheckboxState`].
    pub fn state(mut self, state: CheckboxState) -> Self {
        self.state = state;
        self
    }

    /// Sets whether the checkbox is checked (clearing indeterminate).
    pub fn checked(mut self, checked: bool) -> Self {
        self.state = if checked {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        };
        self
    }

    /// Sets or clears [`CheckboxState::Indeterminate`].
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        if indeterminate {
            self.state = CheckboxState::Indeterminate;
        } else if self.state == CheckboxState::Indeterminate {
            self.state = CheckboxState::Unchecked;
        }
        self
    }

    /// Sets an optional inline label beside the checkbox well.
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

    /// Sets whether this checkbox participates in `Tab` focus traversal (default `true`).
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    /// Binds a caller-owned [`FocusHandle`] instead of allocating keyed focus state.
    pub fn track_focus(mut self, focus_handle: &FocusHandle) -> Self {
        self.focus_handle = Some(focus_handle.clone());
        self
    }

    /// Registers a callback invoked with the next [`CheckboxState`] when toggled.
    pub fn on_change(
        mut self,
        handler: impl Fn(CheckboxState, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for Checkbox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for Checkbox {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Selectable for Checkbox {
    fn selected(self, selected: bool) -> Self {
        self.checked(selected)
    }

    fn is_selected(&self) -> bool {
        self.state == CheckboxState::Checked
    }
}

impl FocusableExt for Checkbox {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let is_focused = !self.disabled && focus_handle.is_focused(window);
        let aria_label = self.accessibility_label.or_else(|| self.label.clone());

        let micro_ms = cx.chrono().tokens.motion.micro_ms;
        let is_active = self.state != CheckboxState::Unchecked;
        let active_target = if is_active { 1.0 } else { 0.0 };
        let t_active = chrono_transition(
            (self.id.clone(), "active"),
            active_target,
            micro_ms,
            window,
            cx,
        );
        let mark_scale = chrono_spring(
            (self.id.clone(), "mark"),
            active_target,
            micro_ms,
            window,
            cx,
        );

        let chrono = cx.chrono();
        let palette = chrono.palette;
        let body_size = chrono.typography.scale_token(chrono.tokens.typography.body);
        let micro_size = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let well_size = chrono.typography.scale(px(16.0));
        let icon_size = chrono.typography.scale(px(12.0));
        let bar_w = chrono.typography.scale(px(8.0));
        let bar_h = chrono.typography.scale(px(2.0));
        let (well_bg, well_border, mark_fg, label_fg) =
            super::checkbox_colors(&palette, self.disabled, t_active);

        let (hover_bg, hover_border) = match is_active {
            true => (palette.accent_hover.hsla(), palette.accent_hover.hsla()),
            false => (palette.surface_hover.hsla(), palette.accent.hsla()),
        };
        let well = div()
            .relative()
            .w(well_size)
            .h(well_size)
            .flex_shrink_0()
            .bg(well_bg)
            .border_1()
            .border_color(well_border)
            .when(!self.disabled, |el| {
                el.group_hover("checkbox", move |s| {
                    s.bg(hover_bg).border_color(hover_border)
                })
            })
            .flex()
            .items_center()
            .justify_center()
            .when(self.state == CheckboxState::Checked, |el| {
                el.child(
                    Icon::new(IconName::Check)
                        .size(icon_size * mark_scale.max(0.1))
                        .text_color(mark_fg.opacity(mark_scale)),
                )
            })
            .when(self.state == CheckboxState::Indeterminate, |el| {
                el.child(
                    div()
                        .w(bar_w * mark_scale)
                        .h(bar_h)
                        .bg(mark_fg.opacity(mark_scale)),
                )
            })
            .when(!self.disabled, |el| {
                el.child(
                    FocusRing::outer_halo()
                        .id((self.id.clone(), "focus"))
                        .focused(is_focused)
                        .focus_ring(self.focus_ring_enabled),
                )
            });

        let has_desc = self.description.is_some();
        let checkbox = BaseCheckbox::new(self.id)
            .group("checkbox")
            .state(self.state)
            .disabled(self.disabled)
            .tab_stop(self.tab_stop)
            .track_focus(&focus_handle)
            .when_some(aria_label, |el, l| el.accessibility_label(l))
            .when_some(self.on_change, |el, handler| {
                el.on_change(move |next, _ev, window, cx| handler(next, window, cx))
            })
            .flex_row_dir(cx)
            .when_else(has_desc, |el| el.items_start(), |el| el.items_center())
            .gap(chrono.tokens.spacing.sm)
            .when(!self.disabled, |el| el.cursor_pointer())
            .when(self.disabled, |el| el.cursor_default())
            .child(div().when(has_desc, |el| el.pt(bar_h)).child(well))
            .when(self.label.is_some() || self.description.is_some(), |el| {
                el.child(super::control_label_col(
                    resolve_mono_font(cx),
                    body_size,
                    micro_size,
                    label_fg,
                    palette.chrome_muted.hsla(),
                    self.label,
                    self.description,
                ))
            })
            .when_some(self.trailing, |el, trailing| el.child(trailing))
            .min_h(px(24.0))
            .refine_style(&self.style);
        RenderOnce::render(checkbox, window, cx)
    }
}
