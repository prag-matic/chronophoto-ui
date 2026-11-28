//! Vertical selection indicator bar primitive.

use gpui_kit::*;

use crate::theme::ChronoAppExt;

/// Full-height `3px` vertical selection/active indicator bar (`accent` when active).
#[derive(IntoElement)]
pub struct GridSelectionBar {
    selected: bool,
}

impl GridSelectionBar {
    /// Creates a new [`GridSelectionBar`] reflecting `selected`.
    pub fn new(selected: bool) -> Self {
        Self { selected }
    }
}

impl RenderOnce for GridSelectionBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let bg = if self.selected {
            chrono.palette.accent.hsla()
        } else {
            Hsla::transparent_black()
        };
        div()
            .w(chrono.tokens.chrome.indicator_bar_width)
            .flex_shrink_0()
            .h_full()
            .bg(bg)
    }
}
