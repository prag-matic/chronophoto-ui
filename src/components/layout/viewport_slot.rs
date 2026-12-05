//! Layout slot for embedding external/native surfaces with prepaint bounds reporting.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::base::{ElementExt as _, StyledExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::theme::ChronoAppExt;

type BoundsChangedHandler = Rc<dyn Fn(Bounds<Pixels>, &mut Window, &mut App)>;

/// Layout container that measures its window-relative [`Bounds<Pixels>`] during prepaint
/// and notifies [`ViewportSlot::on_bounds_changed`] whenever the rectangle changes.
///
/// Useful for positioning native child surfaces (`HWND`, WebView, swapchains) inside a
/// GPUI layout while rendering an optional fallback/empty child when `active` is `false`.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::layout::ViewportSlot;
///
/// let slot = ViewportSlot::new("video-viewport")
///     .active(false)
///     .fallback(div().child("IDLE"))
///     .on_bounds_changed(|_bounds, _, _| {});
/// let _ = slot;
/// ```
#[derive(IntoElement)]
pub struct ViewportSlot {
    id: ElementId,
    style: StyleRefinement,
    active: bool,
    fallback: Option<AnyElement>,
    on_bounds_changed: Option<BoundsChangedHandler>,
}

impl ViewportSlot {
    /// Creates a new [`ViewportSlot`] with `id` (defaults to `active = true`).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            active: true,
            fallback: None,
            on_bounds_changed: None,
        }
    }

    /// Sets whether the external surface is active (`true`) or the `fallback` should render (`false`).
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Sets the fallback element rendered when [`ViewportSlot::active`] is `false`.
    pub fn fallback(mut self, fallback: impl IntoElement) -> Self {
        self.fallback = Some(fallback.into_any_element());
        self
    }

    /// Registers a callback invoked during prepaint whenever the slot's bounds change.
    pub fn on_bounds_changed(
        mut self,
        handler: impl Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_bounds_changed = Some(Rc::new(handler));
        self
    }
}

impl Styled for ViewportSlot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ViewportSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let bg = if self.active {
            gpui_kit::transparent_black()
        } else {
            cx.chrono().palette.track_bg.hsla()
        };
        let prev_bounds = window.use_keyed_state((self.id.clone(), "prev-bounds"), cx, |_, _| {
            Rc::new(RefCell::new(None::<Bounds<Pixels>>))
        });
        let prev_ref = prev_bounds.read(cx).clone();
        let callback = self.on_bounds_changed;

        div()
            .id(self.id)
            .flex_1()
            .size_full()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .bg(bg)
            .flex()
            .items_center()
            .justify_center()
            .when(!self.active, |el| {
                if let Some(fb) = self.fallback {
                    el.child(fb)
                } else {
                    el
                }
            })
            .on_prepaint(move |bounds, window, cx| {
                let changed = {
                    let mut slot = prev_ref.borrow_mut();
                    if slot.as_ref() != Some(&bounds) {
                        *slot = Some(bounds);
                        true
                    } else {
                        false
                    }
                };
                if changed && let Some(cb) = &callback {
                    cb(bounds, window, cx);
                }
            })
            .refine_style(&self.style)
    }
}
