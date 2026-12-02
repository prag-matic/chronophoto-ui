use gpui_kit::accesskit::Toggled;
use gpui_kit::base::{FocusableExt, LogicalStyledExt, TestSupportExt as _};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::a11y::A11yExt as _;
use crate::components::forms::control_label_col;
use crate::components::shared::{
    CloseHandler, FocusRing, RovingFocusGroup, apply_interactive_focus,
};
use crate::palette::ThemePalette;

#[derive(IntoElement)]
pub(super) struct RadioOptionItem {
    pub(super) id: ElementId,
    pub(super) label: SharedString,
    pub(super) description: Option<SharedString>,
    pub(super) disabled: bool,
    pub(super) selected: bool,
    pub(super) focus_ring_enabled: bool,
    pub(super) position: usize,
    pub(super) set_size: usize,
    pub(super) palette: ThemePalette,
    pub(super) mono: SharedString,
    pub(super) body_size: Pixels,
    pub(super) micro_size: Pixels,
    pub(super) well_size: Pixels,
    pub(super) pip_size: Pixels,
    pub(super) gap_sm: Pixels,
    pub(super) on_select: Option<CloseHandler>,
}

impl RenderOnce for RadioOptionItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (opt_handle, tab_stop) = RovingFocusGroup::register_stateful_item(
            &self.id,
            None,
            self.disabled,
            Some(self.label.clone()),
            window,
            cx,
        );
        let is_focused = !self.disabled && opt_handle.is_focused(window);
        let p = &self.palette;
        let well_bg = if self.disabled {
            p.disabled_bg
        } else {
            p.input_bg
        }
        .hsla();
        let well_border = if self.disabled {
            p.disabled_border
        } else if self.selected {
            p.accent
        } else {
            p.chrome_border
        }
        .hsla();
        let pip_bg = if self.disabled {
            p.disabled_text
        } else {
            p.accent
        }
        .hsla();
        let label_fg = if self.disabled {
            p.disabled_text
        } else {
            p.chrome_text
        }
        .hsla();

        let (hover_bg, hover_border) = match self.selected {
            true => (p.input_bg.hsla(), p.accent_hover.hsla()),
            false => (p.surface_hover.hsla(), p.accent.hsla()),
        };

        let well = div()
            .relative()
            .w(self.well_size)
            .h(self.well_size)
            .flex_shrink_0()
            .bg(well_bg)
            .border_1()
            .border_color(well_border)
            .when(!self.disabled, |el| {
                el.group_hover("radio-opt", move |s| {
                    s.bg(hover_bg).border_color(hover_border)
                })
            })
            .flex()
            .items_center()
            .justify_center()
            .when(self.selected, |el| {
                el.child(div().w(self.pip_size).h(self.pip_size).bg(pip_bg))
            })
            .when(!self.disabled, |el| {
                el.child(
                    FocusRing::outer_halo()
                        .focused(is_focused)
                        .focus_ring(self.focus_ring_enabled),
                )
            });

        let click_handle = opt_handle.clone();
        let on_select = self.on_select;
        let key_select = on_select.clone();
        let has_desc = self.description.is_some();
        let top_align = if has_desc {
            self.pip_size / 3.0
        } else {
            px(0.0)
        };
        let item = div()
            .id(self.id)
            .group("radio-opt")
            .role(Role::RadioButton)
            .aria_label(self.label.clone())
            .aria_toggled(if self.selected {
                Toggled::True
            } else {
                Toggled::False
            })
            .aria_position_in_set(self.position)
            .aria_size_of_set(self.set_size)
            .min_h(px(24.0))
            .flex_row_dir(cx)
            .when_else(has_desc, |el| el.items_start(), |el| el.items_center())
            .gap(self.gap_sm)
            .when(!self.disabled, |el| {
                el.cursor_pointer()
                    .on_click(move |_, window, cx| {
                        click_handle.focus(window, cx);
                        if let Some(ref cb) = on_select {
                            cb(window, cx);
                        }
                    })
                    .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                        if ev.keystroke.key == "space" && !ev.keystroke.modifiers.modified() {
                            if let Some(ref cb) = key_select {
                                cb(window, cx);
                            }
                            cx.stop_propagation();
                        }
                    })
            })
            .when(self.disabled, |el| {
                el.cursor_default()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            })
            .child(div().pt(top_align).child(well))
            .child(control_label_col(
                self.mono,
                self.body_size,
                self.micro_size,
                label_fg,
                p.chrome_muted.hsla(),
                Some(self.label),
                self.description,
            ))
            .a11y_disabled(self.disabled)
            .test_support();
        apply_interactive_focus(
            item,
            &opt_handle,
            tab_stop.unwrap_or(false),
            self.disabled,
            window,
        )
    }
}
