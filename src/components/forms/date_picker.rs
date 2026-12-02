//! Controlled date picker (`DatePicker`) composing a form trigger with an
//! anchored [`Calendar`] popover and [`FormField`](super::FormField) error styling.

use std::collections::BTreeSet;
use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::{Disableable, LogicalStyledExt as _, StyledExt as _};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::calendar::Calendar;
use super::calendar_date::{CalendarDate, CalendarSelection};
use crate::a11y::A11yExt as _;
use crate::components::navigation::GridDropdownSurface;
use crate::components::shared::{
    ControlSize, ControlSized, FocusRing, LayerPriority, apply_interactive_focus,
    resolve_focus_handle, resolve_mono_font,
};
use crate::theme::ChronoAppExt;

type DateChangeHandler = Rc<dyn Fn(CalendarSelection, &mut Window, &mut App)>;

/// Form trigger with an anchored [`Calendar`] popover (`LayerPriority::POPUP`),
/// `Escape`/outside-click dismissal, `ControlSized` density, and validation state.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::forms::{CalendarDate, CalendarSelection, DatePicker};
///
/// let dp = DatePicker::new("shoot-date")
///     .value(CalendarSelection::Single(Some(CalendarDate::new(2026, 12, 2))))
///     .invalid(false);
/// assert_eq!(dp.selection().start(), Some(CalendarDate::new(2026, 12, 2)));
/// ```
#[derive(IntoElement)]
pub struct DatePicker {
    id: ElementId,
    style: StyleRefinement,
    control_size: ControlSize,
    value: CalendarSelection,
    placeholder: SharedString,
    min_date: Option<CalendarDate>,
    max_date: Option<CalendarDate>,
    disabled_dates: BTreeSet<CalendarDate>,
    disabled: bool,
    invalid: bool,
    on_change: Option<DateChangeHandler>,
}

impl DatePicker {
    /// Creates a new [`DatePicker`] with the given element `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            control_size: ControlSize::Md,
            value: CalendarSelection::Single(None),
            placeholder: "YYYY-MM-DD".into(),
            min_date: None,
            max_date: None,
            disabled_dates: BTreeSet::new(),
            disabled: false,
            invalid: false,
            on_change: None,
        }
    }

    /// Sets the controlled [`CalendarSelection`].
    pub fn value(mut self, value: CalendarSelection) -> Self {
        self.value = value;
        self
    }

    /// Returns the current [`CalendarSelection`].
    pub fn selection(&self) -> CalendarSelection {
        self.value
    }

    /// Sets placeholder text shown when no date is selected.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets the minimum selectable date (inclusive).
    pub fn min_date(mut self, min: CalendarDate) -> Self {
        self.min_date = Some(min);
        self
    }

    /// Sets the maximum selectable date (inclusive).
    pub fn max_date(mut self, max: CalendarDate) -> Self {
        self.max_date = Some(max);
        self
    }

    /// Marks an individual date as disabled.
    pub fn disabled_date(mut self, date: CalendarDate) -> Self {
        self.disabled_dates.insert(date);
        self
    }

    /// Marks the picker as invalid (`danger` border for `FormField` integration).
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Registers a callback invoked when the selection changes.
    pub fn on_change(
        mut self,
        handler: impl Fn(CalendarSelection, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for DatePicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for DatePicker {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl ControlSized for DatePicker {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = cx.chrono().palette;
        let chrono = cx.chrono();
        let height = self.control_size.scaled_height(chrono);
        let h_pad = self.control_size.horizontal_padding(&chrono.tokens);
        let icon_size = chrono.typography.scale(self.control_size.icon_size());
        let text_size = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let radius = chrono.tokens.radii.control;
        let gap = chrono.tokens.spacing.sm;
        let mono = resolve_mono_font(cx);

        let open_state = window.use_keyed_state((self.id.clone(), "open"), cx, |_, _| false);
        let is_open = !self.disabled && *open_state.read(cx);
        let focus_handle = resolve_focus_handle(&self.id, None, window, cx);
        let is_focused = !self.disabled && focus_handle.is_focused(window);

        let (label_text, is_placeholder) = self.value.display_text(&self.placeholder);
        let (bg, fg, border) = if self.disabled {
            (
                palette.disabled_bg.hsla(),
                palette.disabled_text.hsla(),
                palette.disabled_border.hsla(),
            )
        } else {
            let border = if self.invalid {
                palette.danger.hsla()
            } else if is_open {
                palette.accent.hsla()
            } else {
                palette.surface_border.hsla()
            };
            let fg = if is_placeholder {
                palette.chrome_muted.hsla()
            } else {
                palette.surface_text.hsla()
            };
            (palette.surface_bg.hsla(), fg, border)
        };

        let hover_bg = palette.surface_hover.hsla();
        let hover_border = [palette.accent, palette.danger][usize::from(self.invalid)].hsla();
        let (toggle_open, key_open, pop_esc, out_open) = (
            open_state.clone(),
            open_state.clone(),
            open_state.clone(),
            open_state.clone(),
        );
        let trigger = div()
            .id(self.id.clone())
            .role(Role::Button)
            .aria_label(label_text.clone())
            .aria_expanded(is_open)
            .relative()
            .h(height)
            .min_h(height)
            .px(h_pad)
            .gap(gap)
            .rounded(radius)
            .border_1()
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .flex_row_dir(cx)
            .items_center()
            .justify_between()
            .font_family(mono)
            .text_size(text_size)
            .when(!self.disabled, |el| {
                el.cursor_pointer()
                    .hover(move |s| s.bg(hover_bg).border_color(hover_border))
                    .on_click(move |_, _, cx| toggle_open.update(cx, |v, _| *v = !*v))
                    .on_key_down(move |ev, _, cx| {
                        if ev.keystroke.key == "escape" {
                            key_open.update(cx, |v, _| *v = false);
                        }
                    })
            })
            .when(self.disabled, |el| {
                el.cursor_default()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            })
            .child(div().min_w_0().truncate().child(label_text))
            .child(
                Icon::new(IconName::Calendar)
                    .size(icon_size)
                    .flex_shrink_0(),
            )
            .when(!self.disabled, |el| {
                el.child(FocusRing::outer_halo().focused(is_focused).radius(radius))
            })
            .a11y_disabled(self.disabled)
            .test_support();
        let trigger = apply_interactive_focus(trigger, &focus_handle, true, self.disabled, window);

        let (cal_id, surf_id, pop_wrap_id): (ElementId, ElementId, ElementId) = (
            (self.id.clone(), "cal").into(),
            (self.id.clone(), "surface").into(),
            (self.id, "pop-wrap").into(),
        );
        let on_change = self.on_change;
        let close_on_select = open_state;
        let (value, min_date, max_date, disabled_dates, control_size) = (
            self.value,
            self.min_date,
            self.max_date,
            self.disabled_dates,
            self.control_size,
        );

        div()
            .relative()
            .child(trigger)
            .when(is_open, |el| {
                let cal = Calendar::new(cal_id)
                    .control_size(control_size)
                    .value(value)
                    .disabled_dates(disabled_dates)
                    .when_some(min_date, |c, m| c.min_date(m))
                    .when_some(max_date, |c, m| c.max_date(m))
                    .on_change(move |next, window, cx| {
                        let should_close = matches!(
                            next,
                            CalendarSelection::Single(Some(_))
                                | CalendarSelection::Range(Some(_), Some(_))
                        );
                        if should_close {
                            close_on_select.update(cx, |v, _| *v = false);
                        }
                        if let Some(ref f) = on_change {
                            f(next, window, cx);
                        }
                    });

                el.child(
                    anchored().child(
                        deferred(
                            div()
                                .id(pop_wrap_id)
                                .on_key_down(move |ev, _, cx| {
                                    if ev.keystroke.key == "escape" {
                                        pop_esc.update(cx, |v, _| *v = false);
                                    }
                                })
                                .on_mouse_down_out(move |_, _, cx| {
                                    out_open.update(cx, |v, _| *v = false);
                                })
                                .child(GridDropdownSurface::new(surf_id).p(px(0.0)).child(cal)),
                        )
                        .with_priority(LayerPriority::POPUP),
                    ),
                )
            })
            .refine_style(&self.style)
    }
}
