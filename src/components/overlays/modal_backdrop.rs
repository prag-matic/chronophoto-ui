//! Full-window modal scrim overlay with `Presence` transitions, focus trapping,
//! immediate focus restoration, and pointer occlusion.

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{FocusTrapElement, Presence, StyledExt as _, Transition};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::a11y::A11yExt as _;
use crate::components::shared::{CloseHandler, LayerPriority, resolve_focus_handle};
use crate::theme::ChronoAppExt;

#[derive(Default)]
struct ModalFocusState {
    was_open: bool,
    previous_focus: Option<FocusHandle>,
}

/// Captured focus handle from before a modal opened, used to restore focus on dismissal.
#[derive(Clone, Debug, Default)]
pub struct ModalHandle {
    previous_focus: Option<FocusHandle>,
}

impl ModalHandle {
    /// Captures the currently focused element in `window`, if any.
    pub fn capture(window: &Window, cx: &App) -> Self {
        Self {
            previous_focus: window.focused(cx),
        }
    }

    /// Returns the captured previous [`FocusHandle`], if one was focused.
    pub fn previous_focus(&self) -> Option<&FocusHandle> {
        self.previous_focus.as_ref()
    }

    /// Restores focus to the captured [`FocusHandle`], if present.
    pub fn restore(self, window: &mut Window, cx: &mut App) {
        restore_focus(self.previous_focus.as_ref(), window, cx);
    }
}

/// Immediately restores focus to `previous` when a modal overlay closes.
pub fn restore_focus(previous: Option<&FocusHandle>, window: &mut Window, cx: &mut App) {
    if let Some(handle) = previous {
        handle.focus(window, cx);
    }
}

/// Full-window modal scrim overlay (`modal_scrim`) rendered at [`LayerPriority::MODAL`]
/// that occludes pointer/scroll events behind a centered card with `Presence` (`140ms`/`120ms`)
/// transitions, `Escape` dismissal, `Tab` focus trapping, and immediate focus restoration.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::overlays::{ModalBackdrop, ModalPlate};
///
/// let modal = ModalBackdrop::new("confirm-modal", ModalPlate::new(px(400.0)))
///     .open(true)
///     .accessibility_label("Confirm action")
///     .aria_description("Confirms the requested change.");
/// let _ = modal;
/// ```
#[derive(IntoElement)]
pub struct ModalBackdrop {
    id: ElementId,
    style: StyleRefinement,
    card: AnyElement,
    open: bool,
    close_on_escape: bool,
    close_on_backdrop_press: bool,
    focus_trap: bool,
    role: Role,
    accessibility_label: Option<SharedString>,
    aria_description: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    initial_focus: Option<FocusHandle>,
    on_close: Option<CloseHandler>,
}

impl ModalBackdrop {
    /// Creates a new [`ModalBackdrop`] with `id` wrapping `card` (open by default).
    pub fn new(id: impl Into<ElementId>, card: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            card: card.into_any_element(),
            open: true,
            close_on_escape: true,
            close_on_backdrop_press: true,
            focus_trap: true,
            role: Role::Dialog,
            accessibility_label: None,
            aria_description: None,
            focus_handle: None,
            initial_focus: None,
            on_close: None,
        }
    }

    /// Controls whether the modal is open (defaults to `true`).
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets whether pressing `Escape` invokes [`Self::on_close`] (defaults to `true`).
    pub fn close_on_escape(mut self, close: bool) -> Self {
        self.close_on_escape = close;
        self
    }

    /// Sets whether clicking the backdrop scrim invokes [`Self::on_close`] (defaults to `true`).
    pub fn close_on_backdrop_press(mut self, close: bool) -> Self {
        self.close_on_backdrop_press = close;
        self
    }

    /// Overrides the accessibility role (defaults to [`Role::Dialog`]).
    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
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

    /// Sets an accessible description (`aria_description`) for the modal dialog container.
    pub fn aria_description(mut self, description: impl Into<SharedString>) -> Self {
        self.aria_description = Some(description.into());
        self
    }

    /// Binds a caller-owned [`FocusHandle`] instead of allocating keyed focus state.
    pub fn track_focus(mut self, focus_handle: &FocusHandle) -> Self {
        self.focus_handle = Some(focus_handle.clone());
        self
    }

    /// Focuses `focus_handle` when the modal opens instead of the outer backdrop container.
    pub fn initial_focus(mut self, focus_handle: &FocusHandle) -> Self {
        self.initial_focus = Some(focus_handle.clone());
        self
    }

    /// Registers a callback invoked when the user clicks the scrim or presses `Escape`.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

impl Styled for ModalBackdrop {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ModalBackdrop {
    pub(crate) fn render_container(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<(
        impl Element + InteractiveElement + ParentElement + Styled,
        FocusHandle,
        ElementId,
        bool,
    )> {
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let focus_state =
            window.use_keyed_state((self.id.clone(), "modal-focus-state"), cx, |_, _| {
                ModalFocusState::default()
            });
        let was_open = focus_state.read(cx).was_open;
        if self.open && !was_open {
            let prev = window.focused(cx).filter(|h| h != &focus_handle);
            focus_state.update(cx, |s, _| {
                s.was_open = true;
                s.previous_focus = prev;
            });
            let target = self.initial_focus.as_ref().unwrap_or(&focus_handle);
            target.focus(window, cx);
        } else if !self.open && was_open {
            let prev = focus_state.update(cx, |s, _| {
                s.was_open = false;
                s.previous_focus.take()
            });
            restore_focus(prev.as_ref(), window, cx);
        } else if self.open && self.focus_trap && !focus_handle.contains_focused(window, cx) {
            let target = self.initial_focus.as_ref().unwrap_or(&focus_handle);
            target.focus(window, cx);
        }

        let duration_ms = if self.open { 140 } else { 120 };
        let sample = Presence::new((self.id.clone(), "presence"), self.open)
            .transition(Transition::new(Duration::from_millis(duration_ms)))
            .sample(window, cx);
        if !sample.should_render() {
            return None;
        }

        let scrim = cx.chrono().palette.modal_scrim.hsla();
        let close_cb = self.on_close;
        let escape_close = close_cb.clone();
        let trap_id = self.id.clone();
        let progress = sample.progress.clamp(0.0, 1.0);

        let card_stop = div()
            .id((self.id.clone(), "card-stop"))
            .max_w_full()
            .max_h_full()
            .flex()
            .items_center()
            .justify_center()
            .mt(px((1.0 - progress) * 8.0))
            .opacity(0.65 + 0.35 * progress)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(self.card);

        let container = div()
            .id(self.id)
            .role(self.role)
            .when_some(self.accessibility_label, |el, label| el.aria_label(label))
            .when_some(self.aria_description, |el, desc| el.aria_description(desc))
            .absolute()
            .inset_0()
            .occlude()
            .p_4()
            .bg(scrim)
            .opacity(progress)
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .when(self.open && self.close_on_escape, |el| {
                el.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    if ev.keystroke.key == "escape" && !ev.keystroke.modifiers.modified() {
                        if let Some(ref handler) = escape_close {
                            handler(window, cx);
                        }
                        cx.stop_propagation();
                    }
                })
            })
            .when_some(
                (self.open && self.close_on_backdrop_press)
                    .then_some(close_cb)
                    .flatten(),
                |el, handler| el.on_click(move |_, window, cx| handler(window, cx)),
            )
            .child(card_stop)
            .refine_style(&self.style)
            .a11y_modal(true)
            .test_support();

        Some((container, focus_handle, trap_id, self.focus_trap))
    }
}

impl RenderOnce for ModalBackdrop {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some((container, focus_handle, trap_id, focus_trap)) =
            self.render_container(window, cx)
        else {
            return Empty.into_any_element();
        };
        let modal_el = if focus_trap {
            container
                .focus_trap(trap_id, &focus_handle)
                .into_any_element()
        } else {
            container.track_focus(&focus_handle).into_any_element()
        };
        deferred(modal_el)
            .with_priority(LayerPriority::MODAL)
            .into_any_element()
    }
}
