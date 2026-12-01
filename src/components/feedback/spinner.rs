//! `ui_scale`-scaled `0px` [`Spinner`] (`Sm 12 / Md 16 / Lg 20px`, `Role::ProgressIndicator`)
//! that stops requesting animation frames when `cx.reduce_motion()` is enabled.

use std::time::Instant;

use gpui_kit::base::{StyledExt as _, TestSupportExt as _};
use gpui_kit::*;

use crate::components::shared::{ControlSize, ControlSized};
use crate::theme::ChronoAppExt;

/// Indeterminate `0px` square-segment spinner (`Role::ProgressIndicator`).
///
/// # Examples
///
/// ```
/// use chronophoto_ui::components::feedback::Spinner;
/// use chronophoto_ui::components::shared::ControlSized;
///
/// let spin = Spinner::new("loading").sm().accessibility_label("Loading film roll");
/// let _ = spin;
/// ```
#[derive(IntoElement)]
pub struct Spinner {
    id: ElementId,
    style: StyleRefinement,
    control_size: ControlSize,
    accessibility_label: SharedString,
}

impl Spinner {
    /// Creates a new [`Spinner`] with `id` (defaults to `ControlSize::Md = 16px`).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            control_size: ControlSize::Md,
            accessibility_label: "Loading".into(),
        }
    }

    /// Sets the accessible label (`aria_label`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = label.into();
        self
    }
}

impl Styled for Spinner {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ControlSized for Spinner {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = chrono.palette;
        let base_px = match self.control_size {
            ControlSize::Sm => px(12.0),
            ControlSize::Md => px(16.0),
            ControlSize::Lg => px(20.0),
        };
        let size = chrono.typography.scale(base_px);
        let cell = size * 0.35;
        let reduce = cx.reduce_motion();

        let active_quad = if reduce {
            0usize
        } else {
            let start = *window
                .use_keyed_state((self.id.clone(), "epoch"), cx, |_, _| Instant::now())
                .read(cx);
            window.request_animation_frame();
            ((start.elapsed().as_millis() / 150) % 4) as usize
        };

        let mut grid = div()
            .id(self.id)
            .role(Role::ProgressIndicator)
            .aria_label(self.accessibility_label)
            .size(size)
            .relative();

        let coords = [
            (px(0.0), px(0.0)),
            (size - cell, px(0.0)),
            (size - cell, size - cell),
            (px(0.0), size - cell),
        ];
        for (ix, (x, y)) in coords.into_iter().enumerate() {
            let col = if ix == active_quad {
                palette.accent.hsla()
            } else {
                palette.chrome_border.hsla()
            };
            grid = grid.child(div().absolute().left(x).top(y).size(cell).bg(col));
        }

        grid.refine_style(&self.style).test_support()
    }
}
