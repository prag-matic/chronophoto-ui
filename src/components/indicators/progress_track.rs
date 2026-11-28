//! Square-ended recessed progress and meter track primitive.

use gpui_kit::*;

use crate::theme::ChronoAppExt;

/// Recessed `0px`-radius progress / meter track (`track_bg`) with a `1px` outer border.
#[derive(IntoElement)]
pub struct GridProgressTrack {
    height: Pixels,
    border_color: Option<Hsla>,
    children: Vec<AnyElement>,
}

impl Default for GridProgressTrack {
    fn default() -> Self {
        Self::new()
    }
}

impl GridProgressTrack {
    /// Creates a new [`GridProgressTrack`] with default `6px` height.
    pub fn new() -> Self {
        Self {
            height: px(6.0),
            border_color: None,
            children: Vec::new(),
        }
    }

    /// Sets the track height.
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }

    /// Overrides the `1px` border color around the track (defaults to `chrome_border`).
    pub fn border_color(mut self, color: Hsla) -> Self {
        self.border_color = Some(color);
        self
    }
}

impl ParentElement for GridProgressTrack {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GridProgressTrack {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = &cx.chrono().palette;
        let border_col = self
            .border_color
            .unwrap_or_else(|| palette.chrome_border.hsla());
        div()
            .h(self.height)
            .w_full()
            .bg(palette.track_bg.hsla())
            .border_1()
            .border_color(border_col)
            .flex()
            .overflow_hidden()
            .children(self.children)
    }
}
