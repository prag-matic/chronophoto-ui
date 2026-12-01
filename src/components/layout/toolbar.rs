//! Wrapping [`Toolbar`] and [`ToolbarGroup`] with `gpui_base::Toolbar` RTL roving focus.

use gpui_kit::base::{LayoutDirection, LogicalStyledExt, StyledExt as _, Toolbar as BaseToolbar};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::theme::ChronoAppExt;

/// Grouped section inside [`Toolbar`] separated by a `1px` logical divider.
#[derive(IntoElement)]
pub struct ToolbarGroup {
    style: StyleRefinement,
    separator: bool,
    children: Vec<AnyElement>,
}

impl ToolbarGroup {
    /// Creates an empty [`ToolbarGroup`].
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            separator: false,
            children: Vec::new(),
        }
    }

    /// Draws a trailing group separator border when `true` (default `false`).
    pub fn separator(mut self, separator: bool) -> Self {
        self.separator = separator;
        self
    }
}

impl Default for ToolbarGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for ToolbarGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ToolbarGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ToolbarGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let row = div()
            .flex_row_dir(cx)
            .items_center()
            .gap(chrono.tokens.spacing.xs)
            .when(self.separator, |el| {
                el.pe(chrono.tokens.spacing.sm, cx)
                    .border_color(chrono.palette.chrome_border.hsla())
            })
            .children(self.children)
            .refine_style(&self.style);
        if !self.separator {
            row
        } else if rtl {
            row.border_l_1()
        } else {
            row.border_r_1()
        }
    }
}

/// Wrapping [`Toolbar`] built on `gpui_base::Toolbar` with RTL roving focus and `.wrap(true)` default.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::layout::{Toolbar, ToolbarGroup};
///
/// let bar = Toolbar::new("main-toolbar")
///     .child(ToolbarGroup::new().child(div().child("Crop")))
///     .wrap(true);
/// let _ = bar;
/// ```
#[derive(IntoElement)]
pub struct Toolbar {
    id: ElementId,
    style: StyleRefinement,
    axis: Axis,
    wrap: bool,
    disabled: bool,
    children: Vec<AnyElement>,
}

impl Toolbar {
    /// Creates a horizontal, wrapping [`Toolbar`] with the given `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            axis: Axis::Horizontal,
            wrap: true,
            disabled: false,
            children: Vec::new(),
        }
    }

    /// Sets the roving-focus axis (`Horizontal` default or `Vertical`).
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// Enables or disables flex wrapping (defaults to `true`).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Suppresses toolbar arrow navigation when disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl ParentElement for Toolbar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Toolbar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Toolbar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = chrono.palette;
        let is_horiz = self.axis == Axis::Horizontal;

        BaseToolbar::new(self.id)
            .axis(self.axis)
            .disabled(self.disabled)
            .w_full()
            .px(chrono.tokens.spacing.sm)
            .py(chrono.tokens.spacing.xs)
            .bg(palette.surface_bg.hsla())
            .border_b_1()
            .border_color(palette.chrome_border.hsla())
            .when(is_horiz, |el| el.flex_row_dir(cx))
            .when(!is_horiz, |el| el.flex().flex_col())
            .when(self.wrap, |el| el.flex_wrap())
            .items_center()
            .gap(chrono.tokens.spacing.sm)
            .children(self.children)
            .refine_style(&self.style)
    }
}
