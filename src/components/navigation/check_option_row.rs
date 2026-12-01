//! Checkable dropdown option row with checkmark slot and optional trailing badge.

use std::rc::Rc;

use gpui_kit::accesskit;
use gpui_kit::assets::IconName;
use gpui_kit::base::{
    Disableable, FocusableExt, LogicalStyledExt, Selectable, StyledExt as _, TestSupportExt as _,
};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::a11y::A11yExt as _;
use crate::components::shared::{
    ClickHandler, ControlSize, ControlSized, FocusRing, GridTooltipExt as _,
    apply_interactive_focus, resolve_focus_handle, resolve_mono_font,
};
use crate::theme::ChronoAppExt;

/// Checkable option row (default `Md = 28px`, `surface_selected` / `surface_hover`, scaled `12px`
/// checkmark slot, monospace label, Rail Focus, and optional right-aligned metadata).
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::navigation::GridCheckOptionRow;
///
/// let opt = GridCheckOptionRow::new("opt-dark", "Dark Mode")
///     .selected(true)
///     .md()
///     .disabled(false);
/// assert!(opt.is_selected());
/// ```
#[derive(IntoElement)]
pub struct GridCheckOptionRow {
    id: ElementId,
    style: StyleRefinement,
    control_size: ControlSize,
    height: Option<Pixels>,
    label: SharedString,
    selected: bool,
    disabled: bool,
    focus_ring_enabled: bool,
    tab_stop: bool,
    tooltip: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    trailing: Option<AnyElement>,
    on_click: Option<ClickHandler>,
}

impl GridCheckOptionRow {
    /// Creates a new [`GridCheckOptionRow`] with `id` and `label` (defaults to `ControlSize::Md`).
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            control_size: ControlSize::Md,
            height: None,
            label: label.into(),
            selected: false,
            disabled: false,
            focus_ring_enabled: true,
            tab_stop: true,
            tooltip: None,
            accessibility_label: None,
            focus_handle: None,
            trailing: None,
            on_click: None,
        }
    }

    /// Overrides the row height (scaled by `ui_scale`; defaults to `ControlSize::Md`).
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
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for GridCheckOptionRow {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for GridCheckOptionRow {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Selectable for GridCheckOptionRow {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl FocusableExt for GridCheckOptionRow {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl ControlSized for GridCheckOptionRow {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

impl RenderOnce for GridCheckOptionRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let is_focused = focus_handle.is_focused(window);
        let aria_label = self
            .accessibility_label
            .clone()
            .unwrap_or_else(|| self.label.clone());

        let (palette, text_size, row_height, check_size, h_pad) = {
            let chrono = cx.chrono();
            (
                chrono.palette,
                chrono
                    .typography
                    .scale_token(chrono.tokens.typography.micro),
                self.height
                    .map(|h| chrono.typography.scale(h))
                    .unwrap_or_else(|| self.control_size.scaled_height(chrono)),
                chrono.typography.scale(px(12.0)),
                chrono.tokens.spacing.sm,
            )
        };
        let mono = resolve_mono_font(cx);
        let hover_bg = palette.surface_hover.hsla();
        let label_color = if self.disabled {
            palette.disabled_text.hsla()
        } else if self.selected {
            palette.chrome_text.hsla()
        } else {
            palette.chrome_muted.hsla()
        };
        let check_color = if self.disabled {
            palette.disabled_text.hsla()
        } else {
            palette.accent.hsla()
        };

        let root = div()
            .id(self.id)
            .role(Role::CheckBox)
            .aria_label(aria_label)
            .aria_toggled(match self.selected {
                true => accesskit::Toggled::True,
                false => accesskit::Toggled::False,
            })
            .relative()
            .min_h(row_height)
            .min_w_0()
            .px(h_pad)
            .flex_row_dir(cx)
            .items_center()
            .justify_between()
            .gap(h_pad)
            .bg(if self.disabled {
                palette.disabled_bg.hsla()
            } else if self.selected {
                palette.surface_selected.hsla()
            } else {
                Hsla::transparent_black()
            })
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
                    .flex_row_dir(cx)
                    .items_center()
                    .gap_1p5()
                    .min_w_0()
                    .child(
                        div()
                            .w(check_size)
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(self.selected, |el| {
                                el.child(
                                    Icon::new(IconName::Check)
                                        .size(check_size)
                                        .text_color(check_color),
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
                            .text_color(label_color)
                            .truncate()
                            .child(self.label),
                    ),
            )
            .when_some(self.trailing, |el, right| el.child(right))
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
