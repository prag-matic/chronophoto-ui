//! Flush modal footer action strip with `1px` top rule.

use gpui_kit::*;

use crate::components::shared::GridTone;
use crate::theme::ChronoAppExt;

/// Flush `34px` modal footer bar with `1px` top border and right-aligned action cells.
#[derive(IntoElement)]
pub struct GridModalFooter {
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
            tone: GridTone::Chrome,
            children: Vec::new(),
        }
    }

    /// Sets the surface polarity tone for the top border rule.
    pub fn tone(mut self, tone: GridTone) -> Self {
        self.tone = tone;
        self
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
        div()
            .h(height)
            .w_full()
            .border_t_1()
            .border_color(border_col)
            .flex()
            .justify_end()
            .children(self.children)
    }
}
