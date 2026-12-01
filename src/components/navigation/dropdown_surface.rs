//! Floating popover / dropdown menu container plate.

use gpui_kit::base::{StyledExt as _, TestSupportExt as _};
use gpui_kit::*;

use crate::components::shared::apply_shadow_for_palette;
use crate::theme::ChronoAppExt;

/// Floating popover / menu plate using `popover_bg`, `1px` `chrome_border`, control radius,
/// and [`crate::components::shared::shadow_for_palette`] elevation.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::navigation::GridDropdownSurface;
///
/// let surface = GridDropdownSurface::new("menu-surface")
///     .w(px(220.0))
///     .child(div().child("Item"));
/// let _ = surface;
/// ```
#[derive(IntoElement)]
pub struct GridDropdownSurface {
    id: ElementId,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl GridDropdownSurface {
    /// Creates a new [`GridDropdownSurface`] with the given `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

impl Styled for GridDropdownSurface {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for GridDropdownSurface {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GridDropdownSurface {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = chrono.palette;
        apply_shadow_for_palette(
            div()
                .id(self.id)
                .bg(palette.popover_bg.hsla())
                .border_1()
                .border_color(palette.chrome_border.hsla())
                .rounded(chrono.tokens.radii.control)
                .refine_style(&self.style)
                .test_support()
                .children(self.children),
            &palette,
        )
    }
}
