//! Controlled [`Collapsible`] wrapping `gpui_base::Collapsible` + `MotionReveal`
//! with `keep_mounted` support.

use std::time::Duration;

use gpui_kit::base::{Collapsible as BaseCollapsible, StyledExt as _, Transition, transition};
use gpui_kit::*;

/// Controlled collapsible region wrapping `gpui_base::Collapsible` + `MotionReveal` (`140ms`)
/// with optional `keep_mounted` support.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::navigation::Collapsible;
///
/// let region = Collapsible::new("hist-panel")
///     .open(true)
///     .keep_mounted(true)
///     .child(div().child("Histogram"));
/// let _ = region;
/// ```
#[derive(IntoElement)]
pub struct Collapsible {
    id: ElementId,
    style: StyleRefinement,
    open: bool,
    keep_mounted: bool,
    children: Vec<AnyElement>,
}

impl Collapsible {
    /// Creates a new [`Collapsible`] with the given `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            open: false,
            keep_mounted: false,
            children: Vec::new(),
        }
    }

    /// Controls whether the region is expanded.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Keeps content mounted when collapsed (revealed via `MotionReveal`).
    pub fn keep_mounted(mut self, keep: bool) -> Self {
        self.keep_mounted = keep;
        self
    }
}

impl ParentElement for Collapsible {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Collapsible {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Collapsible {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let progress = transition(
            (self.id.clone(), "reveal"),
            if self.open { 1.0_f32 } else { 0.0_f32 },
            Transition::new(Duration::from_millis(140)),
            window,
            cx,
        );

        let mut base = BaseCollapsible::new().open(self.open);
        if self.keep_mounted {
            base = base.reveal((self.id, "motion"), progress);
        }
        base.content(div().w_full().children(self.children))
            .refine_style(&self.style)
    }
}
