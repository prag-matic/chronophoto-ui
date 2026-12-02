//! Segment descriptor, separator, and overflow menu helpers for [`super::Breadcrumb`].

use std::ops::Range;
use std::rc::Rc;

use gpui_kit::assets::{IconName, IconNamed};
use gpui_kit::base::{LogicalStyledExt as _, TestSupportExt as _};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::dropdown_surface::GridDropdownSurface;
use crate::components::shared::{
    FocusRing, LayerPriority, apply_interactive_focus, resolve_focus_handle,
};
use crate::palette::ThemePalette;

/// Single path segment descriptor for [`super::Breadcrumb`].
#[derive(Clone)]
pub struct BreadcrumbItem {
    pub(crate) label: SharedString,
    pub(crate) icon: Option<SharedString>,
    pub(crate) disabled: bool,
}

impl BreadcrumbItem {
    /// Creates a new [`BreadcrumbItem`] with the given visible `label`.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            disabled: false,
        }
    }

    /// Sets an optional leading icon from any [`IconNamed`] value.
    pub fn icon(mut self, icon: impl IconNamed) -> Self {
        self.icon = Some(icon.path());
        self
    }

    /// Disables pointer and keyboard activation for this segment.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

pub(super) fn render_sep(
    custom: &Option<SharedString>,
    icon: IconName,
    icon_size: Pixels,
    palette: &ThemePalette,
) -> AnyElement {
    let color = palette.chrome_muted.hsla();
    match custom {
        Some(text) => div()
            .text_color(color)
            .child(text.clone())
            .into_any_element(),
        None => Icon::new(icon)
            .size(icon_size)
            .text_color(color)
            .into_any_element(),
    }
}

pub(super) type BreadcrumbSelectFn = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_overflow(
    id: &ElementId,
    items: &[BreadcrumbItem],
    range: Range<usize>,
    ov_state: &Entity<bool>,
    on_select: &Option<BreadcrumbSelectFn>,
    height: Pixels,
    h_pad: Pixels,
    radius: Pixels,
    text_size: Pixels,
    mono: &SharedString,
    palette: &ThemePalette,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let ov_open = *ov_state.read(cx);
    let ov_id: ElementId = (id.clone(), "overflow").into();
    let ov_focus = resolve_focus_handle(&ov_id, None, window, cx);
    let ov_focused = ov_focus.is_focused(window);
    let ov_toggle = ov_state.clone();
    let pal = *palette;

    let mut menu_items = Vec::new();
    for c_idx in range {
        let c_item = &items[c_idx];
        let c_id: ElementId = (id.clone(), format!("overflow-item-{c_idx}")).into();
        let on_sel = on_select.clone();
        let ov_close = ov_state.clone();
        let c_disabled = c_item.disabled;
        menu_items.push(
            div()
                .id(c_id)
                .role(Role::MenuItem)
                .min_h(height)
                .px(h_pad)
                .flex_row_dir(cx)
                .items_center()
                .font_family(mono.clone())
                .text_size(text_size)
                .text_color(if c_disabled {
                    pal.disabled_text.hsla()
                } else {
                    pal.chrome_text.hsla()
                })
                .when(!c_disabled, |el| {
                    el.cursor_pointer()
                        .hover(move |s| {
                            s.bg(pal.accent.hsla())
                                .text_color(pal.accent_foreground.hsla())
                        })
                        .on_click(move |_, window, cx| {
                            ov_close.update(cx, |v, _| *v = false);
                            if let Some(ref f) = on_sel {
                                f(c_idx, window, cx);
                            }
                        })
                })
                .child(c_item.label.clone())
                .test_support(),
        );
    }

    let ov_btn = div()
        .id(ov_id)
        .role(Role::Button)
        .aria_label("More path segments")
        .relative()
        .min_h(height)
        .min_w(height)
        .px(h_pad)
        .rounded(radius)
        .flex()
        .items_center()
        .justify_center()
        .font_family(mono.clone())
        .text_size(text_size)
        .text_color(pal.chrome_muted.hsla())
        .cursor_pointer()
        .hover(move |s| {
            s.bg(pal.chrome_elevated.hsla())
                .text_color(pal.chrome_text.hsla())
        })
        .on_click(move |_, _, cx| {
            ov_toggle.update(cx, |v, _| *v = !*v);
        })
        .child("…")
        .child(FocusRing::outer_halo().focused(ov_focused).radius(radius))
        .test_support();
    let ov_btn = apply_interactive_focus(ov_btn, &ov_focus, true, false, window);

    div()
        .relative()
        .child(ov_btn)
        .when(ov_open, |el| {
            let surf_id: ElementId = (id.clone(), "ov-menu").into();
            el.child(
                anchored().child(
                    deferred(
                        GridDropdownSurface::new(surf_id)
                            .min_w(px(140.0))
                            .children(menu_items),
                    )
                    .with_priority(LayerPriority::POPUP),
                ),
            )
        })
        .into_any_element()
}
