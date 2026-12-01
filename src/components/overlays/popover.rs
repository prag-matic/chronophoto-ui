//! Collision-aware [`Popover`] built on `gpui_base::Popover`, `GridDropdownSurface`,
//! `Presence` (`120ms`/`100ms`), and `LayerPriority::POPUP`.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{
    LayoutDirection, Placement, Popover as BasePopover, PopoverState, Presence, ResolvedPosition,
    Selectable, StyledExt as _, Transition,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::navigation::GridDropdownSurface;
use crate::components::shared::LayerPriority;
use crate::theme::ChronoAppExt;

/// Logical placement for [`Popover`] that mirrors `Start`/`End` in RTL layouts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PopoverAlign {
    /// Below the trigger, aligned to its logical start edge.
    #[default]
    BottomStart,
    /// Below the trigger, aligned to its logical end edge.
    BottomEnd,
    /// Above the trigger, aligned to its logical start edge.
    TopStart,
    /// Above the trigger, aligned to its logical end edge.
    TopEnd,
}

impl PopoverAlign {
    fn resolve(self, rtl: bool) -> Anchor {
        match (self, rtl) {
            (Self::BottomStart, false) | (Self::BottomEnd, true) => Anchor::BottomLeft,
            (Self::BottomEnd, false) | (Self::BottomStart, true) => Anchor::BottomRight,
            (Self::TopStart, false) | (Self::TopEnd, true) => Anchor::TopLeft,
            (Self::TopEnd, false) | (Self::TopStart, true) => Anchor::TopRight,
        }
    }
}

type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type TriggerBuilder = Box<dyn FnOnce(bool, &Window, &App) -> AnyElement>;
type PopoverContentFn =
    Box<dyn FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> AnyElement>;

/// Collision-aware popover wrapping `gpui_base::Popover` + [`GridDropdownSurface`] at
/// [`LayerPriority::POPUP`] with `Presence` (`120ms` enter) and `previous_focus` restoration.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::actions::GridBoxedButton;
/// use chronophoto_ui::components::overlays::Popover;
///
/// let pop = Popover::new("info-pop")
///     .trigger(GridBoxedButton::new("info-btn").label("INFO"))
///     .content(|_, _, _| div().child("Details"));
/// let _ = pop;
/// ```
#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    style: StyleRefinement,
    align: PopoverAlign,
    anchor_override: Option<Anchor>,
    offset: Option<Pixels>,
    arrow: bool,
    bordered: bool,
    default_open: bool,
    open: Option<bool>,
    overlay_closable: bool,
    on_open_change: Option<OpenChangeHandler>,
    trigger: Option<TriggerBuilder>,
    content: Option<PopoverContentFn>,
}

impl Popover {
    /// Creates a new [`Popover`] with the given stable `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            align: PopoverAlign::BottomStart,
            anchor_override: None,
            offset: None,
            arrow: false,
            bordered: true,
            default_open: false,
            open: None,
            overlay_closable: true,
            on_open_change: None,
            trigger: None,
            content: None,
        }
    }

    /// Sets the logical RTL-aware placement (defaults to [`PopoverAlign::BottomStart`]).
    pub fn align(mut self, align: PopoverAlign) -> Self {
        self.align = align;
        self.anchor_override = None;
        self
    }

    /// Overrides the resolved [`Anchor`] explicitly without RTL mirroring.
    pub fn anchor(mut self, anchor: impl Into<Anchor>) -> Self {
        self.anchor_override = Some(anchor.into());
        self
    }

    /// Sets the gap between trigger and surface (defaults to `spacing.xs`).
    pub fn offset(mut self, offset: Pixels) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Enables a `0px` directional notch indicator along the anchored edge.
    pub fn arrow(mut self, arrow: bool) -> Self {
        self.arrow = arrow;
        self
    }

    /// Sets the initial open state for uncontrolled usage.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Controls the open state externally.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether clicking outside dismisses the popover (defaults to `true`).
    pub fn overlay_closable(mut self, closable: bool) -> Self {
        self.overlay_closable = closable;
        self
    }

    /// Registers a callback invoked when the open state changes.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Sets the `Selectable` trigger element.
    pub fn trigger<T: Selectable + IntoElement + 'static>(mut self, trigger: T) -> Self {
        self.trigger = Some(Box::new(move |is_open, _, _| {
            let open = trigger.is_open();
            trigger.open(open || is_open).into_any_element()
        }));
        self
    }

    /// Sets the popover body content builder.
    pub fn content<F, E>(mut self, content: F) -> Self
    where
        E: IntoElement,
        F: FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> E + 'static,
    {
        self.content = Some(Box::new(move |state, window, cx| {
            content(state, window, cx).into_any_element()
        }));
        self
    }
    /// Shows or hides the `GridDropdownSurface` outer border and padding (default `true`).
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }
}

impl Styled for Popover {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Popover {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let anchor = self
            .anchor_override
            .unwrap_or_else(|| self.align.resolve(rtl));
        let chrono = cx.chrono();
        let offset = self.offset.unwrap_or(chrono.tokens.spacing.xs);
        let accent = chrono.palette.accent.hsla();
        let surface_id: ElementId = (self.id.clone(), "surface").into();
        let presence_id: ElementId = (self.id.clone(), "presence").into();

        let last_pos: Rc<Cell<Option<ResolvedPosition>>> = Rc::new(Cell::new(None));
        let pos_capture = last_pos.clone();

        let mut base = BasePopover::new(self.id.clone())
            .anchor(anchor)
            .offset(offset)
            .default_open(self.default_open)
            .overlay_closable(self.overlay_closable)
            .refine_style(&self.style)
            .on_position(move |pos, _| pos_capture.set(Some(pos)));

        if let Some(open) = self.open {
            base = base.open(open);
        }
        if let Some(cb) = self.on_open_change {
            base = base.on_open_change(move |next, window, cx| cb(*next, window, cx));
        }
        if let Some(trigger) = self.trigger {
            base = base.trigger_with(trigger);
        }

        let show_arrow = self.arrow;
        let bordered = self.bordered;
        let content_fn = self.content;
        base = base.content(move |state, window, cx| {
            let sample = Presence::new(presence_id, true)
                .transition(Transition::new(Duration::from_millis(120)))
                .sample(window, cx);
            let inner = content_fn.map(|f| f(state, window, cx));
            let flipped_top = last_pos.get().and_then(|p| p.placement).map_or_else(
                || matches!(anchor, Anchor::TopLeft | Anchor::TopRight),
                |pl| pl == Placement::Top,
            );

            let opacity = sample.progress.clamp(0.0, 1.0);
            let surface = if bordered {
                GridDropdownSurface::new(surface_id)
                    .p_2()
                    .opacity(opacity)
                    .when(show_arrow, |el| {
                        el.when(flipped_top, |e| e.border_b_2().border_color(accent))
                            .when(!flipped_top, |e| e.border_t_2().border_color(accent))
                    })
                    .children(inner)
                    .into_any_element()
            } else {
                div()
                    .id(surface_id)
                    .opacity(opacity)
                    .children(inner)
                    .test_support()
                    .into_any_element()
            };

            deferred(surface).with_priority(LayerPriority::POPUP)
        });

        base
    }
}
