//! Flush modal footer action strip with `1px` top rule.

use gpui_kit::base::{LogicalStyledExt, StyledExt as _, TestSupportExt as _};
use gpui_kit::*;

use crate::components::shared::GridTone;
use crate::theme::ChronoAppExt;

/// Flush `34px` (minimum, wrapping) modal footer bar with `1px` top border and end-aligned
/// action cells.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::overlays::GridModalFooter;
///
/// let footer = GridModalFooter::new()
///     .id("modal-footer")
///     .tone(GridTone::Chrome)
///     .child(div().child("OK"));
/// let _ = footer;
/// ```
#[derive(IntoElement)]
pub struct GridModalFooter {
    id: Option<ElementId>,
    style: StyleRefinement,
    tone: GridTone,
    children: Vec<AnyElement>,
}

impl Default for GridModalFooter {
    fn default() -> Self {
        Self::new()
    }
}

impl GridModalFooter {
    /// Creates an empty [`GridModalFooter`] defaulting to [`GridTone::Chrome`].
    pub fn new() -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            tone: GridTone::Chrome,
            children: Vec::new(),
        }
    }

    /// Assigns an optional element ID (enabling `test-support` snapshots).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the surface polarity tone for the top border rule.
    pub fn tone(mut self, tone: GridTone) -> Self {
        self.tone = tone;
        self
    }
}

impl Styled for GridModalFooter {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for GridModalFooter {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GridModalFooter {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let border_col = self.tone.border_color(&chrono.palette);
        let height = chrono
            .typography
            .scale(chrono.tokens.chrome.modal_footer_height);
        let root = div()
            .min_h(height)
            .w_full()
            .border_t_1()
            .border_color(border_col)
            .flex_row_dir(cx)
            .flex_wrap()
            .items_stretch()
            .justify_end()
            .children(self.children)
            .refine_style(&self.style);

        if let Some(id) = self.id {
            root.id(id).test_support().into_any_element()
        } else {
            root.into_any_element()
        }
    }
}
