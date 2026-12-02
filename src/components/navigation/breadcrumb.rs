//! Hierarchical path navigation (`Breadcrumb`) with overflow collapse menu,
//! `Role::Navigation`, `ControlSized`, and logical RTL mirroring.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::{LayoutDirection, LogicalStyledExt as _, StyledExt as _};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::breadcrumb_item::{BreadcrumbItem, render_overflow, render_sep};
use crate::a11y::A11yExt as _;
use crate::components::shared::{
    ControlSize, ControlSized, FocusRing, apply_interactive_focus, resolve_focus_handle,
    resolve_mono_font,
};
use crate::theme::ChronoAppExt;

type BreadcrumbSelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Hierarchical path navigation bar (`Role::Navigation`) with `>= 24px` ancestor
/// targets, overflow ellipsis dropdown, and logical RTL separator mirroring.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::navigation::{Breadcrumb, BreadcrumbItem};
///
/// let bc = Breadcrumb::new("path-bc")
///     .items([BreadcrumbItem::new("Root"), BreadcrumbItem::new("Roll-01")])
///     .max_items(4);
/// assert_eq!(bc.len(), 2);
/// ```
#[derive(IntoElement)]
pub struct Breadcrumb {
    id: ElementId,
    style: StyleRefinement,
    control_size: ControlSize,
    items: Vec<BreadcrumbItem>,
    max_items: Option<usize>,
    separator: Option<SharedString>,
    accessibility_label: SharedString,
    on_select: Option<BreadcrumbSelectHandler>,
}

impl Breadcrumb {
    /// Creates a new [`Breadcrumb`] with the given element `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            control_size: ControlSize::Md,
            items: Vec::new(),
            max_items: None,
            separator: None,
            accessibility_label: "Breadcrumb".into(),
            on_select: None,
        }
    }

    /// Appends a single [`BreadcrumbItem`].
    pub fn item(mut self, item: BreadcrumbItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`BreadcrumbItem`]s.
    pub fn items(mut self, items: impl IntoIterator<Item = BreadcrumbItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Collapses middle segments into an overflow menu when `items.len() > max`.
    pub fn max_items(mut self, max: usize) -> Self {
        self.max_items = Some(max.max(2));
        self
    }

    /// Sets a custom text separator (defaults to a logical chevron icon).
    pub fn separator(mut self, separator: impl Into<SharedString>) -> Self {
        self.separator = Some(separator.into());
        self
    }

    /// Sets an explicit accessibility label (defaults to `"Breadcrumb"`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = label.into();
        self
    }

    /// Registers a callback invoked with the clicked segment's original index.
    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Returns the number of segments in this breadcrumb.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns `true` if there are no segments.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl Styled for Breadcrumb {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ControlSized for Breadcrumb {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

impl RenderOnce for Breadcrumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = cx.chrono().palette;
        let chrono = cx.chrono();
        let height = self.control_size.scaled_height(chrono);
        let h_pad = chrono.tokens.spacing.sm;
        let gap = chrono.tokens.spacing.xs;
        let icon_size = chrono.typography.scale(px(12.0));
        let text_size = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let radius = chrono.tokens.radii.control;
        let mono = resolve_mono_font(cx);
        let rtl = LayoutDirection::global(cx).is_rtl();

        let total = self.items.len();
        let collapse_range = match self.max_items {
            Some(max) if total > max => Some(1..(total - (max - 1))),
            _ => None,
        };

        let ov_state = window.use_keyed_state((self.id.clone(), "ov-open"), cx, |_, _| false);

        let mut row = div()
            .id(self.id.clone())
            .role(Role::Navigation)
            .aria_label(self.accessibility_label)
            .flex_row_dir(cx)
            .items_center()
            .gap(gap)
            .min_h(height)
            .test_support();

        let sep_icon = if rtl {
            IconName::ChevronLeft
        } else {
            IconName::ChevronRight
        };

        let mut emitted_any = false;
        let mut idx = 0;
        while idx < total {
            if let Some(ref range) = collapse_range {
                if idx == range.start {
                    if emitted_any {
                        row = row.child(render_sep(&self.separator, sep_icon, icon_size, &palette));
                    }
                    row = row.child(render_overflow(
                        &self.id,
                        &self.items,
                        range.clone(),
                        &ov_state,
                        &self.on_select,
                        height,
                        h_pad,
                        radius,
                        text_size,
                        &mono,
                        &palette,
                        window,
                        cx,
                    ));
                    emitted_any = true;
                    idx = range.end;
                    continue;
                }
            }

            if emitted_any {
                row = row.child(render_sep(&self.separator, sep_icon, icon_size, &palette));
            }
            let item = &self.items[idx];
            let is_last = idx + 1 == total;
            let item_id: ElementId = (self.id.clone(), format!("item-{idx}")).into();
            let on_sel = self.on_select.clone();
            let interactive = !is_last && !item.disabled;

            let seg = if interactive {
                let focus_handle = resolve_focus_handle(&item_id, None, window, cx);
                let is_focused = focus_handle.is_focused(window);
                let el = div()
                    .id(item_id)
                    .role(Role::Link)
                    .relative()
                    .min_h(height)
                    .px(h_pad)
                    .rounded(radius)
                    .flex_row_dir(cx)
                    .items_center()
                    .gap(gap)
                    .font_family(mono.clone())
                    .text_size(text_size)
                    .text_color(palette.chrome_muted.hsla())
                    .cursor_pointer()
                    .hover(move |s| {
                        s.bg(palette.chrome_elevated.hsla())
                            .text_color(palette.chrome_text.hsla())
                    })
                    .on_click(move |_, window, cx| {
                        if let Some(ref f) = on_sel {
                            f(idx, window, cx);
                        }
                    })
                    .when_some(item.icon.clone(), |el, path| {
                        el.child(Icon::default().path(path).size(icon_size))
                    })
                    .child(item.label.clone())
                    .child(FocusRing::outer_halo().focused(is_focused).radius(radius))
                    .test_support();
                apply_interactive_focus(el, &focus_handle, true, false, window).into_any_element()
            } else {
                div()
                    .id(item_id)
                    .role(Role::Link)
                    .aria_selected(is_last)
                    .min_h(height)
                    .px(h_pad)
                    .flex_row_dir(cx)
                    .items_center()
                    .gap(gap)
                    .font_family(mono.clone())
                    .text_size(text_size)
                    .font_weight(if is_last {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(if item.disabled {
                        palette.disabled_text.hsla()
                    } else {
                        palette.chrome_text.hsla()
                    })
                    .when_some(item.icon.clone(), |el, path| {
                        el.child(Icon::default().path(path).size(icon_size))
                    })
                    .child(item.label.clone())
                    .a11y_disabled(item.disabled)
                    .test_support()
                    .into_any_element()
            };

            row = row.child(seg);
            emitted_any = true;
            idx += 1;
        }

        row.refine_style(&self.style)
    }
}
