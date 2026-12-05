//! `0px` [`Skeleton`] placeholders (`Text`, `Block`, `Row`) rendered as presentational
//! (`Role::Unknown` / `None`) with zero animation frames under `cx.reduce_motion()`.

use std::time::Duration;

use gpui_kit::base::{StyledExt as _, TestSupportExt as _};
use gpui_kit::prelude::FluentBuilder;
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
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reduce = cx.reduce_motion();
        let chrono = cx.chrono();
        let palette = chrono.palette;

        let bg = palette.surface_hover.hsla();
        let sweep_col = palette.surface_selected.hsla().opacity(0.65);
        let border = palette.surface_border.hsla();

        let make_sweep = |anim_id: ElementId| {
            (!reduce).then(|| {
                div()
                    .h_full()
                    .w(relative(0.35))
                    .bg(sweep_col)
                    .with_animation(
                        anim_id,
                        Animation::new(Duration::from_millis(1400)).repeat(),
                        |el, delta| el.ml(relative(-0.35 + delta * 1.35)),
                    )
            })
        };

        let mut root = div().id(self.id.clone()).w_full();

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
                    let sweep = make_sweep((self.id.clone(), format!("sweep-{ix}")).into());
                    let bar = div()
                        .h(line_h)
                        .bg(bg)
                        .border_1()
                        .border_color(border)
                        .overflow_hidden()
                        .flex()
                        .w(if is_last {
                            relative(0.65)
                        } else {
                            relative(1.0)
                        })
                        .when_some(sweep, |el, s| el.child(s));
                    col = col.child(bar);
                }
                root = root.child(col);
            }
            SkeletonVariant::Block => {
                let sweep = make_sweep((self.id.clone(), "sweep-block").into());
                root = root
                    .h(chrono.typography.scale(px(64.0)))
                    .bg(bg)
                    .border_1()
                    .border_color(border)
                    .overflow_hidden()
                    .flex()
                    .when_some(sweep, |el, s| el.child(s));
            }
            SkeletonVariant::Row => {
                let sweep = make_sweep((self.id.clone(), "sweep-row").into());
                root = root
                    .h(chrono.typography.scale(px(28.0)))
                    .bg(bg)
                    .border_1()
                    .border_color(border)
                    .overflow_hidden()
                    .flex()
                    .when_some(sweep, |el, s| el.child(s));
            }
        }

        root.refine_style(&self.style).test_support()
    }
}
