//! `0px` [`Skeleton`] placeholders (`Text`, `Block`, `Row`) rendered as presentational
//! (`Role::Unknown` / `None`) with zero animation frames under `cx.reduce_motion()`.

use std::time::Instant;

use gpui_kit::base::{StyledExt as _, TestSupportExt as _};
use gpui_kit::*;

use crate::theme::ChronoAppExt;

/// Shape variant for [`Skeleton`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SkeletonVariant {
    /// Single or multi-line text placeholder (`65%` width on the last line).
    #[default]
    Text,
    /// Rectangular block placeholder.
    Block,
    /// Horizontal row placeholder (`28px` scaled height).
    Row,
}

/// `0px` loading placeholder (presentational, no ARIA role) that settles statically to
/// `surface_hover` + `1px surface_border` with zero animation frames under `cx.reduce_motion()`.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::components::feedback::Skeleton;
///
/// let lines = Skeleton::lines("meta-skel", 3);
/// let _ = lines;
/// ```
#[derive(IntoElement)]
pub struct Skeleton {
    id: ElementId,
    style: StyleRefinement,
    variant: SkeletonVariant,
    lines: usize,
}

impl Skeleton {
    /// Creates a single [`Skeleton`] (`SkeletonVariant::Block` by default).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            variant: SkeletonVariant::Block,
            lines: 1,
        }
    }

    /// Creates a multi-line [`SkeletonVariant::Text`] stack (`65%` width on the last line).
    pub fn lines(id: impl Into<ElementId>, count: usize) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            variant: SkeletonVariant::Text,
            lines: count.max(1),
        }
    }

    /// Sets [`SkeletonVariant`].
    pub fn variant(mut self, variant: SkeletonVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl Styled for Skeleton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Skeleton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reduce = cx.reduce_motion();
        let opacity = if reduce {
            1.0_f32
        } else {
            let start = *window
                .use_keyed_state((self.id.clone(), "pulse"), cx, |_, _| Instant::now())
                .read(cx);
            window.request_animation_frame();
            let t = (start.elapsed().as_secs_f32() * 2.2).sin() * 0.5 + 0.5;
            0.6 + 0.4 * t
        };

        let chrono = cx.chrono();
        let palette = chrono.palette;

        let bg = palette.surface_hover.hsla();
        let border = palette.surface_border.hsla();

        let mut root = div().id(self.id).w_full().opacity(opacity);

        match self.variant {
            SkeletonVariant::Text => {
                let line_h = chrono.typography.scale(px(14.0));
                let mut col = div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(chrono.tokens.spacing.xs);
                for ix in 0..self.lines {
                    let is_last = self.lines > 1 && ix + 1 == self.lines;
                    let bar =
                        div()
                            .h(line_h)
                            .bg(bg)
                            .border_1()
                            .border_color(border)
                            .w(if is_last {
                                relative(0.65)
                            } else {
                                relative(1.0)
                            });
                    col = col.child(bar);
                }
                root = root.child(col);
            }
            SkeletonVariant::Block => {
                root = root
                    .h(chrono.typography.scale(px(64.0)))
                    .bg(bg)
                    .border_1()
                    .border_color(border);
            }
            SkeletonVariant::Row => {
                root = root
                    .h(chrono.typography.scale(px(28.0)))
                    .bg(bg)
                    .border_1()
                    .border_color(border);
            }
        }

        root.refine_style(&self.style).test_support()
    }
}
