//! Full-window modal scrim overlay with entrance animation, focus trapping, and pointer occlusion.

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::FocusTrapElement;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::{CloseHandler, resolve_focus_handle};
use crate::theme::ChronoAppExt;

/// Full-window modal scrim overlay (`modal_scrim`) that occludes pointer/scroll events behind
/// a centered [`crate::components::overlays::ModalPlate`] card with an entrance animation,
/// `Escape` dismissal, and `Tab` focus trapping.
#[derive(IntoElement)]
pub struct ModalBackdrop {
    id: ElementId,
    card: AnyElement,
    close_on_escape: bool,
    focus_trap: bool,
    accessibility_label: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    on_close: Option<CloseHandler>,
}

impl ModalBackdrop {
    /// Creates a new [`ModalBackdrop`] wrapping `card`.
    pub fn new(card: impl IntoElement) -> Self {
        Self {
            id: "modal-backdrop".into(),
            card: card.into_any_element(),
            close_on_escape: true,
            focus_trap: true,
            accessibility_label: None,
            focus_handle: None,
            on_close: None,
        }
    }

    /// Overrides the backdrop element ID (defaults to `"modal-backdrop"`).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets whether pressing `Escape` invokes [`Self::on_close`] (defaults to `true`).
    pub fn close_on_escape(mut self, close: bool) -> Self {
        self.close_on_escape = close;
        self
    }

    /// Sets whether `Tab` / `Shift-Tab` focus is trapped inside the modal (defaults to `true`).
    pub fn focus_trap(mut self, trap: bool) -> Self {
        self.focus_trap = trap;
        self
    }

    /// Sets an accessible label for the modal dialog container.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Binds a caller-owned [`FocusHandle`] instead of allocating keyed focus state.
    pub fn track_focus(mut self, focus_handle: &FocusHandle) -> Self {
        self.focus_handle = Some(focus_handle.clone());
        self
    }

    /// Registers a callback invoked when the user clicks the scrim or presses `Escape`.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for ModalBackdrop {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scrim = cx.chrono().palette.modal_scrim.hsla();
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        if self.focus_trap && !focus_handle.contains_focused(window, cx) {
            focus_handle.focus(window, cx);
        }

        type SharedCloseFn = Rc<dyn Fn(&mut Window, &mut App)>;
        let close_cb: Option<SharedCloseFn> = self.on_close.map(Rc::from);
        let escape_close = close_cb.clone();
        let trap_id = (self.id.clone(), "trap");

        let card_stop = div()
            .id("modal-card-stop")
            .max_w_full()
            .max_h_full()
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(self.card)
            .with_animation(
                "modal-card-enter",
                Animation::new(Duration::from_millis(140)).with_easing(ease_out_quint()),
                |el, delta| el.mt(px((1.0 - delta) * 8.0)).opacity(0.65 + 0.35 * delta),
            );

        let container = div()
            .id(self.id)
            .role(Role::Dialog)
            .when_some(self.accessibility_label, |el, label| el.aria_label(label))
            .absolute()
            .inset_0()
            .occlude()
            .p_4()
            .bg(scrim)
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .when(self.close_on_escape, |el| {
                el.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    if ev.keystroke.key == "escape" && !ev.keystroke.modifiers.modified() {
                        if let Some(ref handler) = escape_close {
                            handler(window, cx);
                        }
                        cx.stop_propagation();
                    }
                })
            })
            .when_some(close_cb, |el, handler| {
                el.on_click(move |_, window, cx| handler(window, cx))
            })
            .child(card_stop);

        if self.focus_trap {
            container
                .focus_trap(trap_id, &focus_handle)
                .into_any_element()
        } else {
            container.track_focus(&focus_handle).into_any_element()
        }
    }
}
