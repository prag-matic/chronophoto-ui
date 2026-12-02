//! Interactive calendar grid (`Calendar`) supporting single-date and range
//! selection, min/max bounds, disabled dates, WAI-ARIA `Role::Grid` keyboard
//! navigation, `ControlSized`, and RTL mirroring.

use std::collections::BTreeSet;
use std::rc::Rc;

use gpui_kit::base::{LayoutDirection, LogicalStyledExt as _, StyledExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::calendar_date::{CalendarDate, CalendarSelection, month_grid_days};
use super::calendar_header::{CalendarViewState, render_calendar_header, render_weekday_row};
use crate::a11y::A11yExt as _;
use crate::components::shared::{
    ControlSize, ControlSized, FocusRing, apply_interactive_focus, resolve_focus_handle,
    resolve_mono_font,
};
use crate::theme::ChronoAppExt;

type CalendarChangeHandler = Rc<dyn Fn(CalendarSelection, &mut Window, &mut App)>;

/// Interactive `0px` construction-grid calendar (`Role::Grid`) with single-date
/// and range selection, min/max bounds, disabled dates, and keyboard navigation.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::forms::{Calendar, CalendarDate, CalendarSelection};
///
/// let cal = Calendar::new("dob-cal")
///     .value(CalendarSelection::Single(Some(CalendarDate::new(2026, 12, 2))));
/// assert_eq!(cal.selection().start(), Some(CalendarDate::new(2026, 12, 2)));
/// ```
#[derive(IntoElement)]
pub struct Calendar {
    id: ElementId,
    style: StyleRefinement,
    control_size: ControlSize,
    value: CalendarSelection,
    min_date: Option<CalendarDate>,
    max_date: Option<CalendarDate>,
    disabled_dates: BTreeSet<CalendarDate>,
    on_change: Option<CalendarChangeHandler>,
}

impl Calendar {
    /// Creates a new [`Calendar`] with the given element `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            control_size: ControlSize::Md,
            value: CalendarSelection::Single(None),
            min_date: None,
            max_date: None,
            disabled_dates: BTreeSet::new(),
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

    /// Marks multiple dates as disabled.
    pub fn disabled_dates(mut self, dates: impl IntoIterator<Item = CalendarDate>) -> Self {
        self.disabled_dates.extend(dates);
        self
    }

    /// Registers a callback invoked when selection changes.
    pub fn on_change(
        mut self,
        handler: impl Fn(CalendarSelection, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    fn is_disabled(&self, date: CalendarDate) -> bool {
        self.min_date.is_some_and(|m| date < m)
            || self.max_date.is_some_and(|m| date > m)
            || self.disabled_dates.contains(&date)
    }
}

impl Styled for Calendar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ControlSized for Calendar {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

impl RenderOnce for Calendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = cx.chrono().palette;
        let chrono = cx.chrono();
        let cell_size = self.control_size.scaled_height(chrono).max(px(24.0));
        let gap = chrono.tokens.spacing.xs;
        let text_size = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let icon_size = chrono.typography.scale(px(12.0));
        let radius = chrono.tokens.radii.control;
        let mono = resolve_mono_font(cx);
        let rtl = LayoutDirection::global(cx).is_rtl();

        let initial = self.value.start().unwrap_or(CalendarDate::new(2026, 12, 1));
        let view_state = window.use_keyed_state((self.id.clone(), "cal-view"), cx, |_, _| {
            CalendarViewState {
                year: initial.year,
                month: initial.month,
                focused: initial,
                pending_focus: None,
            }
        });
        let cur = view_state.update(cx, |st, _| {
            let snap = st.clone();
            st.pending_focus = None;
            snap
        });
        if let Some(target) = cur.pending_focus {
            let target_id: ElementId = (self.id.clone(), format!("day-{}", target.to_iso())).into();
            resolve_focus_handle(&target_id, None, window, cx).focus(window, cx);
        }
        let days = month_grid_days(cur.year, cur.month);

        let header = render_calendar_header(
            &self.id,
            &cur,
            &view_state,
            cell_size,
            gap,
            icon_size,
            text_size,
            &mono,
            &palette,
            rtl,
            window,
            cx,
        );
        let weekday_row =
            render_weekday_row(cell_size, text_size, &mono, palette.chrome_muted.hsla(), cx);

        let mut grid = div().flex().flex_col().child(weekday_row);
        for week in days.chunks(7) {
            let mut row = div().flex_row_dir(cx);
            for &date in week {
                let disabled = self.is_disabled(date);
                let selected = self.value.is_selected(date);
                let in_range = self.value.is_in_range(date);
                let outside_month = date.month != cur.month;
                let day_id: ElementId = (self.id.clone(), format!("day-{}", date.to_iso())).into();
                let focus_handle = resolve_focus_handle(&day_id, None, window, cx);
                let is_focused = focus_handle.is_focused(window);
                let is_tab_stop = date == cur.focused;

                let (bg, fg) = if disabled {
                    (palette.disabled_bg.hsla(), palette.disabled_text.hsla())
                } else if selected {
                    (palette.accent.hsla(), palette.accent_foreground.hsla())
                } else if in_range {
                    (palette.surface_selected.hsla(), palette.accent.hsla())
                } else if outside_month {
                    (palette.surface_bg.hsla(), palette.chrome_muted.hsla())
                } else {
                    (palette.surface_bg.hsla(), palette.surface_text.hsla())
                };

                let on_change_click = self.on_change.clone();
                let on_change_key = self.on_change.clone();
                let current_val = self.value;
                let vs_click = view_state.clone();
                let vs_key = view_state.clone();

                let cell = div()
                    .id(day_id)
                    .role(Role::GridCell)
                    .aria_label(date.to_iso())
                    .aria_selected(selected)
                    .relative()
                    .w(cell_size)
                    .h(cell_size)
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_family(mono.clone())
                    .text_size(text_size)
                    .bg(bg)
                    .text_color(fg)
                    .on_key_down(move |ev, window, cx| {
                        let k = ev.keystroke.key.as_str();
                        let step_dir = if rtl { -1 } else { 1 };
                        let next_focus = match k {
                            "left" => Some(date.add_days(-step_dir)),
                            "right" => Some(date.add_days(step_dir)),
                            "up" => Some(date.add_days(-7)),
                            "down" => Some(date.add_days(7)),
                            "home" => Some(date.add_days(-(date.weekday() as i32))),
                            "end" => Some(date.add_days(6 - date.weekday() as i32)),
                            "pageup" => Some(date.add_months(-1)),
                            "pagedown" => Some(date.add_months(1)),
                            _ => None,
                        };
                        if let Some(target) = next_focus {
                            cx.stop_propagation();
                            vs_key.update(cx, |st, _| {
                                st.year = target.year;
                                st.month = target.month;
                                st.focused = target;
                                st.pending_focus = Some(target);
                            });
                            window.refresh();
                        } else if !disabled && (k == "enter" || k == "space") {
                            cx.stop_propagation();
                            if let Some(ref f) = on_change_key {
                                f(current_val.select(date), window, cx);
                            }
                        }
                    })
                    .when(!disabled, |el| {
                        el.cursor_pointer()
                            .when(!selected, |e| {
                                e.hover(move |s| s.bg(palette.surface_selected.hsla()))
                            })
                            .on_click(move |_, window, cx| {
                                vs_click.update(cx, |st, _| st.focused = date);
                                if let Some(ref f) = on_change_click {
                                    f(current_val.select(date), window, cx);
                                }
                            })
                    })
                    .when(disabled, |el| {
                        el.cursor_default()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    })
                    .child(format!("{:02}", date.day))
                    .child(FocusRing::rail().focused(is_focused))
                    .a11y_disabled(disabled)
                    .test_support();

                let cell = apply_interactive_focus(cell, &focus_handle, is_tab_stop, false, window);
                row = row.child(cell);
            }
            grid = grid.child(row);
        }

        div()
            .id(self.id)
            .role(Role::Grid)
            .p(gap)
            .rounded(radius)
            .border_1()
            .border_color(palette.surface_border.hsla())
            .bg(palette.surface_bg.hsla())
            .flex()
            .flex_col()
            .child(header)
            .child(grid)
            .test_support()
            .refine_style(&self.style)
    }
}
