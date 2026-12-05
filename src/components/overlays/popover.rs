//! Collision-aware [`Popover`] built on `gpui_base::Popover`, `GridDropdownSurface`,
//! `Presence` (`120ms`/`100ms`), and `LayerPriority::POPUP`.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{
    Align, Placement, PopoverState, Presence, Selectable, StyledExt as _, Transition,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::DynamicPopup;
use crate::components::shared::dynamic_popup::anchor_to_side;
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
    fn resolve(self) -> (Placement, Align) {
        match self {
            Self::BottomStart => (Placement::Bottom, Align::Start),
            Self::BottomEnd => (Placement::Bottom, Align::End),
            Self::TopStart => (Placement::Top, Align::Start),
            Self::TopEnd => (Placement::Top, Align::End),
        }
    }
}

type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type TriggerBuilder = Box<dyn FnOnce(bool, &Window, &App) -> AnyElement>;
type PopoverContentFn =
    Box<dyn FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> AnyElement>;

/// Collision-aware popover wrapping `gpui_base::Popover` + [`crate::components::navigation::GridDropdownSurface`] at
/// [`crate::components::shared::LayerPriority::POPUP`] with `Presence` (`120ms` enter) and `previous_focus` restoration.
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (placement, align) = self
            .anchor_override
            .map_or_else(|| self.align.resolve(), anchor_to_side);
        let chrono = cx.chrono();
        let offset = self.offset.unwrap_or(chrono.tokens.spacing.xs);
        let accent = chrono.palette.accent.hsla();
        let surface_id: ElementId = (self.id.clone(), "surface").into();
        let presence_id: ElementId = (self.id.clone(), "presence").into();
        let content_id: ElementId = (self.id.clone(), "content").into();

        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| {
            PopoverState::new(self.default_open, cx)
        });
        let (on_open_change, controlled_open) = (self.on_open_change, self.open);
        state.update(cx, |s, cx| {
            s.track_focus(None);
            s.set_on_open_change(on_open_change.map(|cb| {
                Rc::new(move |next: &bool, w: &mut Window, cx: &mut App| cb(*next, w, cx))
                    as Rc<dyn Fn(&bool, &mut Window, &mut App)>
            }));
            if let Some(open) = controlled_open {
                s.sync_open(open, window, cx);
            }
        });

        let (open, focus_handle) = {
            let s = state.read(cx);
            (s.is_open(), s.focus_handle(cx))
        };
        let Some(trigger_fn) = self.trigger else {
            return div().id("empty").into_any_element();
        };

        let last_placement = window
            .use_keyed_state((self.id.clone(), "placement"), cx, |_, _| {
                Rc::new(Cell::new(None::<Placement>))
            })
            .read(cx)
            .clone();
        let pos_capture = last_placement.clone();
        let parent_view_id = window.current_view();
        let (st_click, st_key) = (state.clone(), state.clone());
        let popup = DynamicPopup::new(self.id.clone(), trigger_fn(open, window, cx))
            .placement(placement)
            .align(align)
            .offset(offset)
            .refine_style(&self.style)
            .on_position(move |pos, _| pos_capture.set(pos.placement))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                st_click.update(cx, |s, cx| {
                    if s.is_open() == open {
                        s.toggle_open(window, cx)
                    }
                });
                cx.notify(parent_view_id);
            })
            .on_key_down(move |ev, window, cx| {
                if matches!(ev.keystroke.key.as_str(), "enter" | "space") {
                    st_key.update(cx, |s, cx| s.toggle_open(window, cx));
                    cx.notify(parent_view_id);
                    cx.stop_propagation();
                }
            });
        if !open {
            return popup.into_any_element();
        }

        let opacity = Presence::new(presence_id, true)
            .transition(Transition::new(Duration::from_millis(120)))
            .sample(window, cx)
            .progress
            .clamp(0.0, 1.0);
        let inner = self
            .content
            .map(|f| state.update(cx, |s, cx| f(s, window, cx)));
        let flipped_top = last_placement.get().unwrap_or(placement) == Placement::Top;
        let surface = super::popover_surface(
            surface_id,
            self.bordered,
            self.arrow,
            flipped_top,
            opacity,
            accent,
            inner,
        );

        let (st_esc, st_out) = (state.clone(), state);
        let content = div()
            .id(content_id)
            .role(Role::Dialog)
            .occlude()
            .tab_group()
            .track_focus(&focus_handle)
            .on_key_down(move |ev, window, cx| {
                if ev.keystroke.key == "escape" {
                    st_esc.update(cx, |s, cx| s.dismiss(window, cx));
                    cx.notify(parent_view_id);
                    cx.stop_propagation();
                }
            })
            .when(self.overlay_closable, |el| {
                el.on_mouse_down_out(move |_, window, cx| {
                    st_out.update(cx, |s, cx| s.dismiss(window, cx));
                    cx.notify(parent_view_id);
                })
            })
            .child(surface);
        popup.content(content).into_any_element()
    }
}
