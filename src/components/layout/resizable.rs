//! [`ResizablePaneGroup`] and [`ResizablePane`] bridging `SplitSash` styling
//! onto `gpui_base::ResizablePanelGroup` with `ui_scale` clamping.

use std::rc::Rc;

use gpui_kit::base::{
    ResizablePanelGroup, ResizeHandleRenderer, ResizeHandleState, resizable_panel,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

pub use gpui_kit::base::{ResizablePanelEvent, ResizableState};

use crate::theme::ChronoAppExt;

/// A single pane inside [`ResizablePaneGroup`].
#[derive(IntoElement)]
pub struct ResizablePane {
    default_size: Option<Pixels>,
    min_size: Pixels,
    max_size: Pixels,
    fixed: bool,
    visible: bool,
    children: Vec<AnyElement>,
}

impl ResizablePane {
    /// Creates a new [`ResizablePane`].
    pub fn new() -> Self {
        Self {
            default_size: None,
            min_size: px(48.0),
            max_size: Pixels::MAX,
            fixed: false,
            visible: true,
            children: Vec::new(),
        }
    }

    /// Sets the unscaled default pane size (scaled by `ui_scale` on render).
    pub fn default_size(mut self, size: Pixels) -> Self {
        self.default_size = Some(size);
        self
    }

    /// Sets the unscaled minimum pane size (defaults to `48px`).
    pub fn min_size(mut self, size: Pixels) -> Self {
        self.min_size = size;
        self
    }

    /// Sets the unscaled maximum pane size.
    pub fn max_size(mut self, size: Pixels) -> Self {
        self.max_size = size;
        self
    }

    /// Locks this pane's size during container resizes.
    pub fn fixed(mut self, fixed: bool) -> Self {
        self.fixed = fixed;
        self
    }

    /// Controls pane visibility.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }
}

impl Default for ResizablePane {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for ResizablePane {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ResizablePane {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().size_full().children(self.children)
    }
}

type ResizeHandler = Rc<dyn Fn(&Entity<ResizableState>, &mut Window, &mut App)>;

/// Multi-pane resizable container bridging `SplitSash` visual treatment onto `ResizableState`.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::layout::{ResizablePane, ResizablePaneGroup, ResizableState};
///
/// # fn example(cx: &mut App, state: Entity<ResizableState>) {
/// let group = ResizablePaneGroup::new(&state)
///     .id("workspace-panes")
///     .pane(ResizablePane::new().default_size(px(240.0)).min_size(px(160.0)))
///     .pane(ResizablePane::new());
/// let _ = group;
/// # }
/// ```
#[derive(IntoElement)]
pub struct ResizablePaneGroup {
    id: ElementId,
    state: Entity<ResizableState>,
    axis: Axis,
    panes: Vec<ResizablePane>,
    on_resize: Option<ResizeHandler>,
}

impl ResizablePaneGroup {
    /// Creates a new [`ResizablePaneGroup`] bound to `state`.
    pub fn new(state: &Entity<ResizableState>) -> Self {
        Self {
            id: ("resizable-group", state.entity_id().as_u64()).into(),
            state: state.clone(),
            axis: Axis::Horizontal,
            panes: Vec::new(),
            on_resize: None,
        }
    }

    /// Overrides the element ID.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the split axis (`Horizontal` = left/right panes, `Vertical` = top/bottom panes).
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// Appends a [`ResizablePane`].
    pub fn pane(mut self, pane: ResizablePane) -> Self {
        self.panes.push(pane);
        self
    }

    /// Registers a resize callback.
    pub fn on_resize(
        mut self,
        handler: impl Fn(&Entity<ResizableState>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_resize = Some(Rc::new(handler));
        self
    }
}

fn sash_handle_appearance() -> ResizeHandleRenderer {
    Rc::new(|handle, _, cx| {
        let chrono = cx.chrono();
        let palette = chrono.palette;
        let is_horiz = handle.axis() == Axis::Horizontal;
        let active = !matches!(handle.state(), ResizeHandleState::Idle);
        let pill_w = chrono.typography.scale(px(3.0));
        let pill_len = chrono.typography.scale(px(28.0));
        let pill_col = if matches!(handle.state(), ResizeHandleState::Dragging) {
            palette.accent.hsla()
        } else {
            palette.chrome_muted.hsla()
        };

        Some(
            div()
                .relative()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .when(is_horiz, |el| el.w(px(1.0)).h_full())
                        .when(!is_horiz, |el| el.h(px(1.0)).w_full())
                        .bg(palette.chrome_border.hsla()),
                )
                .when(active, |el| {
                    el.child(
                        div()
                            .absolute()
                            .when(is_horiz, |e| e.w(pill_w).h(pill_len))
                            .when(!is_horiz, |e| e.h(pill_w).w(pill_len))
                            .bg(pill_col),
                    )
                })
                .into_any_element(),
        )
    })
}

impl RenderOnce for ResizablePaneGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let mut group = ResizablePanelGroup::new(self.id)
            .with_state(&self.state)
            .axis(self.axis)
            .with_handle_appearance(sash_handle_appearance());

        if let Some(cb) = self.on_resize {
            group = group.on_resize(move |st, w, cx| cb(st, w, cx));
        }

        for pane in self.panes {
            let min = chrono.typography.scale(pane.min_size);
            let max = if pane.max_size == Pixels::MAX {
                Pixels::MAX
            } else {
                chrono.typography.scale(pane.max_size)
            };
            let mut p = resizable_panel()
                .visible(pane.visible)
                .size_range(min..max)
                .children(pane.children);
            if let Some(def) = pane.default_size {
                p = p.size(chrono.typography.scale(def));
            }
            if pane.fixed {
                p = p.fixed();
            }
            group = group.child(p);
        }
        group
    }
}
