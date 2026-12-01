//! `0px` square-thumb [`Scrollbar`] and non-shifting [`ScrollArea`] overlay.

use gpui_kit::base::{Scrollbar as BaseScrollbar, ScrollbarHandle, StyledExt as _};
use gpui_kit::*;

pub use gpui_kit::base::ScrollbarMode;

use crate::theme::ChronoAppExt;

/// `0px` square-thumb scrollbar syncing `gpui_base::Scrollbar` to [`crate::theme::ChronoTheme`].
///
/// # Examples
///
/// ```
/// use chronophoto_ui::components::navigation::{Scrollbar, ScrollbarMode};
/// use gpui_kit::{Axis, ScrollHandle};
///
/// let handle = ScrollHandle::new();
/// let bar = Scrollbar::new(&handle).axis(Axis::Vertical).mode(ScrollbarMode::Hover);
/// let _ = bar;
/// ```
#[derive(IntoElement)]
pub struct Scrollbar<H: ScrollbarHandle + Clone> {
    handle: H,
    axis: Axis,
    mode: ScrollbarMode,
}

impl<H: ScrollbarHandle + Clone> Scrollbar<H> {
    /// Creates a new vertical [`Scrollbar`] bound to `handle`.
    pub fn new(handle: &H) -> Self {
        Self {
            handle: handle.clone(),
            axis: Axis::Vertical,
            mode: ScrollbarMode::Scrolling,
        }
    }

    /// Sets the scrollbar axis (defaults to [`Axis::Vertical`]).
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// Sets [`ScrollbarMode`] (`Scrolling`, `Hover`, or `Always`).
    pub fn mode(mut self, mode: ScrollbarMode) -> Self {
        self.mode = mode;
        self
    }
}

impl<H: ScrollbarHandle + Clone> RenderOnce for Scrollbar<H> {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = cx.chrono().palette;
        let bar = match self.axis {
            Axis::Vertical => BaseScrollbar::vertical(&self.handle),
            Axis::Horizontal => BaseScrollbar::horizontal(&self.handle),
        };
        bar.mode(self.mode).styles(move |s| {
            s.track(|t| t.bg(palette.chrome_bg.hsla().opacity(0.35)))
                .thumb(|t| {
                    t.bg(palette.chrome_border.hsla())
                        .radius(px(0.0))
                        .width(px(6.0))
                })
                .thumb_hover(|t| t.bg(palette.accent.hsla()).radius(px(0.0)).width(px(8.0)))
                .thumb_active(|t| t.bg(palette.accent.hsla()).radius(px(0.0)).width(px(8.0)))
        })
    }
}

/// Scrollable viewport that overlays a `0px` [`Scrollbar`] without layout shift.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::navigation::{ScrollArea, ScrollbarMode};
///
/// let area = ScrollArea::new("catalog-scroll")
///     .mode(ScrollbarMode::Always)
///     .child(div().h(px(600.0)).child("Long content"));
/// let _ = area;
/// ```
#[derive(IntoElement)]
pub struct ScrollArea {
    id: ElementId,
    style: StyleRefinement,
    axis: Axis,
    mode: ScrollbarMode,
    handle: Option<ScrollHandle>,
    children: Vec<AnyElement>,
}

impl ScrollArea {
    /// Creates a new [`ScrollArea`] with the given `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            axis: Axis::Vertical,
            mode: ScrollbarMode::Scrolling,
            handle: None,
            children: Vec::new(),
        }
    }

    /// Sets the primary scroll axis (defaults to [`Axis::Vertical`]).
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// Sets [`ScrollbarMode`] for the overlaid scrollbar.
    pub fn mode(mut self, mode: ScrollbarMode) -> Self {
        self.mode = mode;
        self
    }

    /// Binds an external [`ScrollHandle`] instead of using keyed internal state.
    pub fn handle(mut self, handle: &ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}

impl ParentElement for ScrollArea {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ScrollArea {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ScrollArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let handle = self.handle.unwrap_or_else(|| {
            window
                .use_keyed_state((self.id.clone(), "scroll-handle"), cx, |_, _| {
                    ScrollHandle::new()
                })
                .read(cx)
                .clone()
        });

        let viewport = match self.axis {
            Axis::Vertical => div()
                .id((self.id.clone(), "viewport"))
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&handle)
                .children(self.children),
            Axis::Horizontal => div()
                .id((self.id.clone(), "viewport"))
                .size_full()
                .overflow_x_scroll()
                .track_scroll(&handle)
                .children(self.children),
        };

        div()
            .id(self.id)
            .relative()
            .size_full()
            .child(viewport)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .child(Scrollbar::new(&handle).axis(self.axis).mode(self.mode)),
            )
            .refine_style(&self.style)
    }
}
