//! Collision-aware `DynamicPopup` using `gpui_base::Positioner::side` so menus and
//! popovers open below their trigger by default and flip dynamically when constrained.

use gpui_kit::base::{Align, Placement, Positioner, ResolvedPosition, StyledExt as _};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::LayerPriority;

const DEFAULT_VIEWPORT_MARGIN: Pixels = px(8.0);

/// Maps a GPUI corner [`Anchor`] to the equivalent [`Positioner::side`] `(Placement, Align)`.
pub(crate) fn anchor_to_side(anchor: Anchor) -> (Placement, Align) {
    match anchor {
        Anchor::TopLeft => (Placement::Bottom, Align::Start),
        Anchor::TopCenter => (Placement::Bottom, Align::Center),
        Anchor::TopRight => (Placement::Bottom, Align::End),
        Anchor::BottomLeft => (Placement::Top, Align::Start),
        Anchor::BottomCenter => (Placement::Top, Align::Center),
        Anchor::BottomRight => (Placement::Top, Align::End),
        Anchor::LeftCenter => (Placement::Right, Align::Center),
        Anchor::RightCenter => (Placement::Left, Align::Center),
    }
}

#[derive(Default)]
struct DynamicPopupAnchorState {
    bounds: Bounds<Pixels>,
    captured: bool,
}

type PositionCallback = Box<dyn Fn(ResolvedPosition, Bounds<Pixels>)>;

/// Trigger-anchored popup that positions its content on a preferred [`Placement`] side
/// and flips dynamically to the opposite side when viewport space is constrained.
#[derive(IntoElement)]
pub(crate) struct DynamicPopup {
    id: ElementId,
    base: Stateful<Div>,
    style: StyleRefinement,
    trigger: AnyElement,
    content: Option<AnyElement>,
    placement: Placement,
    align: Align,
    offset: Pixels,
    margin: Pixels,
    on_position: Option<PositionCallback>,
}

impl DynamicPopup {
    /// Creates a new [`DynamicPopup`] with `id` and `trigger` (defaults to `Placement::Bottom`,
    /// `Align::Start`, `0px` offset, `8px` viewport margin).
    pub(crate) fn new(id: impl Into<ElementId>, trigger: impl IntoElement) -> Self {
        let id = id.into();
        Self {
            id: id.clone(),
            base: div().id((id, "host")).relative(),
            style: StyleRefinement::default(),
            trigger: trigger.into_any_element(),
            content: None,
            placement: Placement::Bottom,
            align: Align::Start,
            offset: px(0.0),
            margin: DEFAULT_VIEWPORT_MARGIN,
            on_position: None,
        }
    }

    /// Sets the preferred side relative to the trigger (flips when space is constrained).
    pub(crate) fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets the alignment along the chosen side (RTL-aware for `Start` / `End`).
    pub(crate) fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Sets the gap between trigger and popup surface.
    pub(crate) fn offset(mut self, offset: Pixels) -> Self {
        self.offset = offset;
        self
    }

    /// Observes the resolved popup position and trigger bounds during prepaint.
    pub(crate) fn on_position(
        mut self,
        callback: impl Fn(ResolvedPosition, Bounds<Pixels>) + 'static,
    ) -> Self {
        self.on_position = Some(Box::new(callback));
        self
    }

    /// Sets the deferred popup content element.
    pub(crate) fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}

impl Styled for DynamicPopup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl InteractiveElement for DynamicPopup {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl StatefulInteractiveElement for DynamicPopup {}

impl RenderOnce for DynamicPopup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state((self.id, "anchor"), cx, |_, _| {
            DynamicPopupAnchorState::default()
        });
        let has_content = self.content.is_some();

        let root = self
            .base
            .child(self.trigger)
            .child(
                canvas(
                    {
                        let state = state.clone();
                        move |bounds, window, cx| {
                            let first = state.update(cx, |s, _| {
                                let first = !s.captured;
                                s.bounds = bounds;
                                s.captured = true;
                                first
                            });
                            if first && has_content {
                                window.request_animation_frame();
                            }
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full()
                .top_0()
                .left_0(),
            )
            .refine_style(&self.style);

        let Some(content) = self.content else {
            return root;
        };
        let anchor_state = state.read(cx);
        if !anchor_state.captured {
            return root;
        }
        let trigger_bounds = anchor_state.bounds;

        let positioner = Positioner::side(trigger_bounds)
            .placement(self.placement)
            .align(self.align)
            .offset(self.offset)
            .margin(self.margin)
            .occlude()
            .when_some(self.on_position, |pos, cb| {
                pos.on_position(move |resolved| cb(resolved, trigger_bounds))
            })
            .child(content);

        root.child(deferred(positioner).with_priority(LayerPriority::POPUP))
    }
}
