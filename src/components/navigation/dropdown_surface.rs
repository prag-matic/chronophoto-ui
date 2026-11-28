//! Floating popover / dropdown menu container plate.

use gpui_kit::*;

use crate::theme::ChronoAppExt;

/// Floating popover / menu plate using `popover_bg`, `1px` `chrome_border`, control radius,
/// and `shadow_md()`.
#[derive(IntoElement)]
pub struct GridDropdownSurface {
    id: ElementId,
    children: Vec<AnyElement>,
}

impl GridDropdownSurface {
    /// Creates a new [`GridDropdownSurface`] with the given `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
        }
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
        let palette = &chrono.palette;
        div()
            .id(self.id)
            .bg(palette.popover_bg.hsla())
            .border_1()
            .border_color(palette.chrome_border.hsla())
            .rounded(chrono.tokens.radii.control)
            .shadow_md()
            .children(self.children)
    }
}
