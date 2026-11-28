//! Checkable dropdown option row with checkmark slot and optional trailing badge.

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::{
    ClickHandler, apply_interactive_focus, focus_ring_color, focus_ring_overlay,
    is_keyboard_focused, resolve_focus_handle, resolve_mono_font,
};
use crate::theme::ChronoAppExt;

/// Checkable option row (`surface_selected` / `surface_hover`, `12px` checkmark slot,
/// monospace label, and optional right-aligned metadata) shared across dropdown panels.
#[derive(IntoElement)]
pub struct GridCheckOptionRow {
    id: ElementId,
    height: Option<Pixels>,
    label: SharedString,
    selected: bool,
    disabled: bool,
    tab_stop: bool,
    tooltip: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    trailing: Option<AnyElement>,
    on_click: Option<ClickHandler>,
}

impl GridCheckOptionRow {
    /// Creates a new [`GridCheckOptionRow`] with `id` and `label` (defaults to scaled
    /// `section_header_height`).
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            height: None,
            label: label.into(),
            selected: false,
            disabled: false,
            tab_stop: true,
            tooltip: None,
            accessibility_label: None,
            focus_handle: None,
            trailing: None,
            on_click: None,
        }
    }

    /// Sets the row height (defaults to scaled `section_header_height`).
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = Some(height);
        self
    }

    /// Marks this option row as selected.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Sets an optional right-aligned metadata element.
    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_any_element());
        self
    }

    /// Sets an optional hover tooltip string.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Sets an explicit accessibility label (defaults to the visible label).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Disables pointer and keyboard activation and dims the row.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets whether this row participates in `Tab` focus traversal (default `true`).
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    /// Binds a caller-owned [`FocusHandle`] instead of allocating keyed focus state.
    pub fn track_focus(mut self, focus_handle: &FocusHandle) -> Self {
        self.focus_handle = Some(focus_handle.clone());
        self
    }

    /// Registers a click callback.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for GridCheckOptionRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let is_focused = is_keyboard_focused(&focus_handle, self.disabled, window);
        let aria_label = self
            .accessibility_label
            .clone()
            .unwrap_or_else(|| self.label.clone());

        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let text_size = chrono.typography.scale(chrono.tokens.typography.micro.size);
        let row_height = self.height.unwrap_or_else(|| {
            chrono
                .typography
                .scale(chrono.tokens.chrome.section_header_height)
        });
        let h_pad = chrono.tokens.spacing.sm;
        let mono = resolve_mono_font(cx);
        let hover_bg = palette.surface_hover.hsla();
        let ring_col = focus_ring_color(palette, false);

        let root = div()
            .id(self.id)
            .role(Role::CheckBox)
            .aria_label(aria_label)
            .relative()
            .h(row_height)
            .min_w_0()
            .px(h_pad)
            .flex()
            .items_center()
            .justify_between()
            .gap(h_pad)
            .bg(if self.selected {
                palette.surface_selected.hsla()
            } else {
                Hsla::transparent_black()
            })
            .when(!self.disabled, |el| {
                el.cursor_pointer().hover(move |s| s.bg(hover_bg))
            })
            .when(self.disabled, |el| {
                el.cursor_default()
                    .opacity(0.55)
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            })
            .when_some(self.tooltip, |el, tip| {
                el.tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            })
            .when_some(
                (!self.disabled).then_some(self.on_click).flatten(),
                |el, handler| el.on_click(move |ev, window, cx| handler(ev, window, cx)),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .min_w_0()
                    .child(
                        div()
                            .w(px(12.0))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(self.selected, |el| {
                                el.child(
                                    Icon::new(IconName::Check)
                                        .size(px(12.0))
                                        .text_color(palette.accent.hsla()),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .font_family(mono)
                            .text_size(text_size)
                            .font_weight(if self.selected {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(if self.selected && !self.disabled {
                                palette.chrome_text.hsla()
                            } else {
                                palette.chrome_muted.hsla()
                            })
                            .truncate()
                            .child(self.label),
                    ),
            )
            .when_some(self.trailing, |el, right| el.child(right))
            .when(is_focused, |el| {
                el.child(focus_ring_overlay(ring_col, px(0.0)))
            });

        apply_interactive_focus(root, &focus_handle, self.tab_stop, self.disabled, window)
    }
}
