//! Vertical navigation rail item with active indicator bar and optional count cell.

use gpui_kit::assets::IconNamed;
use gpui_kit::component::Icon;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::{
    ClickHandler, NavRowTone, apply_interactive_focus, focus_ring_color, focus_ring_overlay,
    is_keyboard_focused, resolve_focus_handle, resolve_mono_font,
};
use crate::theme::ChronoAppExt;

/// Vertical navigation item (`34px`) with active indicator bar, `14px` icon, uppercase monospace
/// label, and optional right-bordered count cell.
#[derive(IntoElement)]
pub struct GridNavRow {
    id: ElementId,
    icon_path: SharedString,
    label: SharedString,
    selected: bool,
    trailing_count: Option<usize>,
    trailing: Option<AnyElement>,
    tone: NavRowTone,
    tooltip: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    disabled: bool,
    tab_stop: bool,
    focus_handle: Option<FocusHandle>,
    on_click: Option<ClickHandler>,
}

impl GridNavRow {
    /// Creates a new [`GridNavRow`] with `id`, an [`IconNamed`] icon, and `label`.
    pub fn new(
        id: impl Into<ElementId>,
        icon: impl IconNamed,
        label: impl Into<SharedString>,
    ) -> Self {
        Self::with_icon_path(id, icon.path(), label)
    }

    /// Creates a new [`GridNavRow`] using a raw icon asset path.
    pub fn with_icon_path(
        id: impl Into<ElementId>,
        icon_path: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            icon_path: icon_path.into(),
            label: label.into(),
            selected: false,
            trailing_count: None,
            trailing: None,
            tone: NavRowTone::Chrome,
            tooltip: None,
            accessibility_label: None,
            disabled: false,
            tab_stop: true,
            focus_handle: None,
            on_click: None,
        }
    }

    /// Marks the navigation row as active/selected.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Sets an optional right-bordered count cell.
    pub fn trailing_count(mut self, count: Option<usize>) -> Self {
        self.trailing_count = count;
        self
    }

    /// Sets a custom right-aligned trailing element (rendered before any trailing count cell).
    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_any_element());
        self
    }

    /// Sets the surface polarity tone.
    pub fn tone(mut self, tone: NavRowTone) -> Self {
        self.tone = tone;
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

impl RenderOnce for GridNavRow {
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
        let row_height = chrono
            .typography
            .scale(chrono.tokens.chrome.modal_footer_height);
        let gap_sm = chrono.tokens.spacing.sm;
        let indicator_width = chrono.tokens.chrome.indicator_bar_width;
        let mono = resolve_mono_font(cx);

        let selected_bg = self.tone.selected_bg(palette);
        let hover_bg = self.tone.hover_bg(palette);
        let ring_col = focus_ring_color(palette, false);
        let icon_color = if self.selected && !self.disabled {
            palette.accent.hsla()
        } else {
            self.tone.muted_icon_color(palette)
        };
        let text_color = self
            .tone
            .text_color(palette, self.selected && !self.disabled);
        let indicator_bg = if self.selected {
            palette.accent.hsla()
        } else {
            Hsla::transparent_black()
        };
        let border_col = self.tone.border_color(palette);

        let root = div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(aria_label)
            .relative()
            .h(row_height)
            .w_full()
            .min_w_0()
            .flex()
            .items_center()
            .justify_between()
            .bg(if self.selected {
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
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .mr(gap_sm)
                            .w(indicator_width)
                            .flex_shrink_0()
                            .h_full()
                            .bg(indicator_bg),
                    )
                    .child(
                        Icon::default()
                            .path(self.icon_path)
                            .size(px(14.0))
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
                        .flex()
                        .items_center()
                        .child(right),
                )
            })
            .when_some(self.trailing_count, |el, count| {
                el.child(
                    div()
                        .w(px(44.0))
                        .flex_shrink_0()
                        .h_full()
                        .border_l_1()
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
            .when(is_focused, |el| {
                el.child(focus_ring_overlay(ring_col, px(0.0)))
            });

        apply_interactive_focus(root, &focus_handle, self.tab_stop, self.disabled, window)
    }
}
