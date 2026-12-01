//! Vertical navigation rail item with active indicator bar and optional count cell.

mod builders;

use gpui_kit::base::{
    Disableable, FocusableExt, LogicalStyledExt, RoleOverride, Selectable, StyledExt as _,
    TestSupportExt as _,
};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::a11y::A11yExt as _;
use crate::components::shared::{
    ClickHandler, ControlSize, ControlSized, FocusRing, GridTooltipExt as _, NavRowTone,
    apply_interactive_focus, resolve_focus_handle, resolve_mono_font,
};
use crate::theme::ChronoAppExt;

/// Vertical navigation item (default `Lg = 34px`) with active indicator bar, scaled icon,
/// uppercase monospace label, Rail Focus, and optional logical-end count cell.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::navigation::GridNavRow;
///
/// let row = GridNavRow::new("nav-all", IconName::Folder, "ALL SPECIMENS")
///     .selected(true)
///     .trailing_count(Some(42))
///     .disabled(false);
/// assert!(row.is_selected());
/// ```
#[derive(IntoElement)]
pub struct GridNavRow {
    pub(super) id: ElementId,
    pub(super) style: StyleRefinement,
    pub(super) control_size: ControlSize,
    pub(super) role: RoleOverride,
    pub(super) icon_path: SharedString,
    pub(super) label: SharedString,
    pub(super) selected: bool,
    pub(super) trailing_count: Option<usize>,
    pub(super) trailing: Option<AnyElement>,
    pub(super) tone: NavRowTone,
    pub(super) tooltip: Option<SharedString>,
    pub(super) accessibility_label: Option<SharedString>,
    pub(super) disabled: bool,
    pub(super) focus_ring_enabled: bool,
    pub(super) tab_stop: bool,
    pub(super) focus_handle: Option<FocusHandle>,
    pub(super) on_click: Option<ClickHandler>,
}

impl Styled for GridNavRow {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for GridNavRow {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Selectable for GridNavRow {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl FocusableExt for GridNavRow {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl ControlSized for GridNavRow {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

impl RenderOnce for GridNavRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let is_focused = focus_handle.is_focused(window);
        let aria_label = self
            .accessibility_label
            .clone()
            .unwrap_or_else(|| self.label.clone());

        let (palette, text_size, row_height, icon_size, gap_sm, indicator_w, count_w) = {
            let chrono = cx.chrono();
            (
                chrono.palette,
                chrono
                    .typography
                    .scale_token(chrono.tokens.typography.micro),
                self.control_size.scaled_height(chrono),
                chrono.typography.scale(self.control_size.icon_size()),
                chrono.tokens.spacing.sm,
                chrono
                    .typography
                    .scale(chrono.tokens.chrome.indicator_bar_width),
                chrono.typography.scale(px(44.0)),
            )
        };
        let mono = resolve_mono_font(cx);

        let selected_bg = self.tone.selected_bg(&palette);
        let hover_bg = self.tone.hover_bg(&palette);
        let icon_color = if self.disabled {
            palette.disabled_text.hsla()
        } else if self.selected {
            palette.accent.hsla()
        } else {
            self.tone.muted_icon_color(&palette)
        };
        let text_color = if self.disabled {
            palette.disabled_text.hsla()
        } else {
            self.tone.text_color(&palette, self.selected)
        };
        let indicator_bg = if self.selected && !self.disabled {
            palette.accent.hsla()
        } else {
            Hsla::transparent_black()
        };
        let border_col = self.tone.border_color(&palette);

        let mut root = div().id(self.id);
        if let Some(role) = self.role.resolve(|| Role::Button) {
            root = root.role(role);
        }
        let root = root
            .aria_label(aria_label)
            .aria_selected(self.selected)
            .relative()
            .min_h(row_height)
            .w_full()
            .min_w_0()
            .flex_row_dir(cx)
            .items_center()
            .justify_between()
            .bg(if self.disabled {
                palette.disabled_bg.hsla()
            } else if self.selected {
                selected_bg
            } else {
                Hsla::transparent_black()
            })
            .border_b_1()
            .border_color(border_col)
            .when(!self.disabled, |el| {
                el.cursor_pointer().hover(move |s| s.bg(hover_bg))
            })
            .when(self.disabled, |el| {
                el.cursor_default()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            })
            .when_some(self.tooltip, |el, tip| el.grid_tooltip(tip))
            .when_some(
                (!self.disabled).then_some(self.on_click).flatten(),
                |el, handler| el.on_click(move |ev, window, cx| handler(ev, window, cx)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex_row_dir(cx)
                    .items_center()
                    .child(
                        div()
                            .me(gap_sm, cx)
                            .w(indicator_w)
                            .flex_shrink_0()
                            .h_full()
                            .bg(indicator_bg),
                    )
                    .child(
                        Icon::default()
                            .path(self.icon_path)
                            .size(icon_size)
                            .flex_shrink_0()
                            .text_color(icon_color),
                    )
                    .child(
                        div()
                            .mx(gap_sm)
                            .flex_1()
                            .min_w_0()
                            .font_family(mono.clone())
                            .text_size(text_size)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(text_color)
                            .truncate()
                            .child(self.label),
                    ),
            )
            .when_some(self.trailing, |el, right| {
                el.child(
                    div()
                        .h_full()
                        .flex_shrink_0()
                        .flex_row_dir(cx)
                        .items_center()
                        .child(right),
                )
            })
            .when_some(self.trailing_count, |el, count| {
                el.child(
                    div()
                        .w(count_w)
                        .flex_shrink_0()
                        .h_full()
                        .border_s(px(1.0), cx)
                        .border_color(border_col)
                        .flex()
                        .items_center()
                        .justify_center()
                        .font_family(mono)
                        .text_size(text_size)
                        .text_color(text_color)
                        .child(count.to_string()),
                )
            })
            .when(!self.disabled, |el| {
                el.child(
                    FocusRing::rail()
                        .focused(is_focused)
                        .focus_ring(self.focus_ring_enabled),
                )
            })
            .refine_style(&self.style)
            .a11y_disabled(self.disabled)
            .test_support();

        apply_interactive_focus(root, &focus_handle, self.tab_stop, self.disabled, window)
    }
}
