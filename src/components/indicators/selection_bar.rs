//! Vertical selection indicator bar primitive.

use gpui_kit::base::{Selectable, StyledExt as _, TestSupportExt as _};
use gpui_kit::*;

use crate::theme::ChronoAppExt;

/// Full-height `3px` (scaled by `ui_scale`) vertical selection/active indicator bar
/// (`accent` when selected).
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::indicators::GridSelectionBar;
///
/// let bar = GridSelectionBar::new(false).id("row-bar").selected(true);
/// assert!(bar.is_selected());
/// ```
#[derive(IntoElement)]
pub struct GridSelectionBar {
    id: Option<ElementId>,
    style: StyleRefinement,
    selected: bool,
}

impl GridSelectionBar {
    /// Creates a new [`GridSelectionBar`] reflecting `selected`.
    pub fn new(selected: bool) -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            selected,
        }
    }

    /// Assigns an optional [`ElementId`] for test observation.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets whether the selection bar is active (`accent` fill).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

impl Styled for GridSelectionBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Selectable for GridSelectionBar {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl RenderOnce for GridSelectionBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let width = chrono
            .typography
            .scale(chrono.tokens.chrome.indicator_bar_width);
        let bg = if self.selected {
            chrono.palette.accent.hsla()
        } else {
            Hsla::transparent_black()
        };

        let bar = div()
            .w(width)
            .flex_shrink_0()
            .h_full()
            .bg(bg)
            .refine_style(&self.style);

        match self.id {
            Some(id) => bar
                .id(id)
                .aria_selected(self.selected)
                .test_support()
                .into_any_element(),
            None => bar.into_any_element(),
        }
    }
}
