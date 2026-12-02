//! Header and weekday-row helpers for [`super::Calendar`].

use gpui_kit::assets::IconName;
use gpui_kit::base::{LogicalStyledExt as _, TestSupportExt as _};
use gpui_kit::component::Icon;
use gpui_kit::*;

use super::calendar_date::{CalendarDate, month_label};
use crate::components::shared::{FocusRing, apply_interactive_focus, resolve_focus_handle};
use crate::palette::ThemePalette;

#[derive(Clone)]
pub(super) struct CalendarViewState {
    pub(super) year: i32,
    pub(super) month: u8,
    pub(super) focused: CalendarDate,
    pub(super) pending_focus: Option<CalendarDate>,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_calendar_header(
    id: &ElementId,
    cur: &CalendarViewState,
    view_state: &Entity<CalendarViewState>,
    cell_size: Pixels,
    gap: Pixels,
    icon_size: Pixels,
    text_size: Pixels,
    mono: &SharedString,
    palette: &ThemePalette,
    rtl: bool,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let border_col = palette.surface_border.hsla();
    let prev_icon = if rtl {
        IconName::ChevronRight
    } else {
        IconName::ChevronLeft
    };
    let next_icon = if rtl {
        IconName::ChevronLeft
    } else {
        IconName::ChevronRight
    };
    let prev_btn = calendar_nav_btn(
        id,
        "prev-month",
        "Previous month",
        -1,
        prev_icon,
        cell_size,
        icon_size,
        border_col,
        view_state,
        window,
        cx,
    );
    let next_btn = calendar_nav_btn(
        id,
        "next-month",
        "Next month",
        1,
        next_icon,
        cell_size,
        icon_size,
        border_col,
        view_state,
        window,
        cx,
    );
    div()
        .flex_row_dir(cx)
        .items_center()
        .justify_between()
        .pb(gap)
        .child(prev_btn)
        .child(
            div()
                .font_family(mono.clone())
                .text_size(text_size)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(palette.chrome_text.hsla())
                .child(month_label(cur.year, cur.month)),
        )
        .child(next_btn)
}

#[allow(clippy::too_many_arguments)]
fn calendar_nav_btn(
    id: &ElementId,
    suffix: &'static str,
    label: &'static str,
    delta: i32,
    icon: IconName,
    cell_size: Pixels,
    icon_size: Pixels,
    border_col: Hsla,
    view_state: &Entity<CalendarViewState>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let btn_id: ElementId = (id.clone(), suffix).into();
    let focus_handle = resolve_focus_handle(&btn_id, None, window, cx);
    let is_focused = focus_handle.is_focused(window);
    let vs = view_state.clone();
    let el = div()
        .id(btn_id)
        .role(Role::Button)
        .aria_label(label)
        .relative()
        .size(cell_size)
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_color(border_col)
        .cursor_pointer()
        .on_click(move |_, _, cx| {
            vs.update(cx, |st, _| {
                let d = CalendarDate::new(st.year, st.month, 1).add_months(delta);
                st.year = d.year;
                st.month = d.month;
                st.focused = CalendarDate::new(d.year, d.month, st.focused.day);
            });
        })
        .child(Icon::new(icon).size(icon_size))
        .child(FocusRing::outer_halo().focused(is_focused).radius(px(0.0)))
        .test_support();
    apply_interactive_focus(el, &focus_handle, true, false, window).into_any_element()
}

pub(super) fn render_weekday_row(
    cell_size: Pixels,
    text_size: Pixels,
    mono: &SharedString,
    muted: Hsla,
    cx: &App,
) -> Div {
    let mut row = div().flex_row_dir(cx);
    for wd in ["SU", "MO", "TU", "WE", "TH", "FR", "SA"] {
        row = row.child(
            div()
                .w(cell_size)
                .h(cell_size)
                .flex()
                .items_center()
                .justify_center()
                .font_family(mono.clone())
                .text_size(text_size)
                .text_color(muted)
                .child(wd),
        );
    }
    row
}
