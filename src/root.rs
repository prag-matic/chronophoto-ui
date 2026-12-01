//! Application bootstrap (`chronophoto_ui::init`) and [`ChronoRootPlugin`].

#[cfg(feature = "components-overlays")]
use std::rc::Rc;
#[cfg(feature = "components-feedback")]
use std::time::Duration;

use gpui_kit::base::{Root, RootPlugin, TooltipOverlay};
use gpui_kit::{
    App, AppContext as _, Context, Entity, Global, IntoElement, ParentElement as _, Render,
    Styled as _, Window, div, px,
};

use crate::a11y::{Announcer, AnnouncerHost};
#[cfg(feature = "components-feedback")]
use crate::components::feedback::{ToastItem, ToastStack, ToastStackState};
#[cfg(feature = "components-overlays")]
use crate::components::overlays::{AlertDialog, Sheet};
use crate::theme::ChronoTheme;

#[cfg(feature = "components-overlays")]
type AlertDialogBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AlertDialog>;
#[cfg(feature = "components-overlays")]
type SheetBuilder = Rc<dyn Fn(&mut Window, &mut App) -> Sheet>;

#[derive(Default)]
struct ChronoInitialized;

impl Global for ChronoInitialized {}

/// Presentation-layer [`RootPlugin`] mounted in every `gpui_kit::open_window` / [`Root`] window.
///
/// Synchronizes `window.set_rem_size(px(16.0 * typography.effective_ui_scale()))` in
/// [`RootPlugin::prepare`] and mounts [`AnnouncerHost`] and `TooltipOverlay` (`LayerPriority::TOOLTIP = 200`).
pub struct ChronoRootPlugin {
    tooltip_overlay: Entity<TooltipOverlay>,
    #[cfg(feature = "components-overlays")]
    alert_dialog: Option<(AlertDialogBuilder, bool)>,
    #[cfg(feature = "components-overlays")]
    sheet: Option<(SheetBuilder, bool)>,
    #[cfg(feature = "components-feedback")]
    toast_stack: Entity<ToastStackState>,
    #[cfg(feature = "components-feedback")]
    toast_ticking: bool,
}

impl ChronoRootPlugin {
    fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_global::<Announcer>(|_, cx| cx.notify()).detach();
        cx.observe_global::<ChronoTheme>(|_, cx| cx.notify())
            .detach();
        #[cfg(feature = "components-feedback")]
        let toast_stack = {
            let stack = cx.new(ToastStackState::new);
            cx.observe(&stack, |_, _, cx| cx.notify()).detach();
            stack
        };
        Self {
            tooltip_overlay: cx.new(|_| TooltipOverlay::new()),
            #[cfg(feature = "components-overlays")]
            alert_dialog: None,
            #[cfg(feature = "components-overlays")]
            sheet: None,
            #[cfg(feature = "components-feedback")]
            toast_stack,
            #[cfg(feature = "components-feedback")]
            toast_ticking: false,
        }
    }

    pub(crate) fn tooltip_overlay(window: &Window, cx: &App) -> Option<Entity<TooltipOverlay>> {
        let root = window.root::<Root>()??;
        let plugin = root.read(cx).plugin::<Self>()?;
        Some(plugin.read(cx).tooltip_overlay.clone())
    }

    #[cfg(any(feature = "components-overlays", feature = "components-feedback"))]
    fn with_plugin(window: &Window, cx: &mut App, f: impl FnOnce(&mut Self, &mut Context<Self>)) {
        if let Some(Some(root)) = window.root::<Root>()
            && let Some(plugin) = root.read(cx).plugin::<Self>()
        {
            plugin.update(cx, |this, cx| {
                f(this, cx);
                cx.notify();
            });
        }
    }

    /// Opens a window-hosted [`AlertDialog`] inside [`ChronoRootPlugin`].
    #[cfg(feature = "components-overlays")]
    pub fn open_alert_dialog(
        window: &Window,
        cx: &mut App,
        build: impl Fn(&mut Window, &mut App) -> AlertDialog + 'static,
    ) {
        Self::with_plugin(window, cx, |this, _| {
            this.alert_dialog = Some((Rc::new(build), true));
        });
    }

    /// Closes the active window-hosted [`AlertDialog`].
    #[cfg(feature = "components-overlays")]
    pub fn close_alert_dialog(window: &Window, cx: &mut App) {
        Self::with_plugin(window, cx, |this, _| {
            if let Some((_, open)) = &mut this.alert_dialog {
                *open = false;
            }
        });
    }

    /// Opens a window-hosted [`Sheet`] inside [`ChronoRootPlugin`].
    #[cfg(feature = "components-overlays")]
    pub fn open_sheet(
        window: &Window,
        cx: &mut App,
        build: impl Fn(&mut Window, &mut App) -> Sheet + 'static,
    ) {
        Self::with_plugin(window, cx, |this, _| {
            this.sheet = Some((Rc::new(build), true));
        });
    }

    /// Closes the active window-hosted [`Sheet`].
    #[cfg(feature = "components-overlays")]
    pub fn close_sheet(window: &Window, cx: &mut App) {
        Self::with_plugin(window, cx, |this, _| {
            if let Some((_, open)) = &mut this.sheet {
                *open = false;
            }
        });
    }

    /// Pushes a [`ToastItem`] into the window's [`ChronoRootPlugin`] toast queue.
    #[cfg(feature = "components-feedback")]
    pub fn push_toast(window: &Window, cx: &mut App, item: ToastItem) {
        Self::with_plugin(window, cx, |this, cx| {
            this.toast_stack.update(cx, |s, cx| s.push_toast(item, cx));
            if !this.toast_ticking {
                this.toast_ticking = true;
                let stack = this.toast_stack.clone();
                cx.spawn(async move |weak, cx| {
                    loop {
                        cx.background_executor()
                            .timer(Duration::from_millis(50))
                            .await;
                        let empty = cx.update(|cx| {
                            let _ = stack.update(cx, |s, cx| s.advance(cx));
                            stack.read(cx).is_empty()
                        });
                        if empty {
                            let _ = weak.update(cx, |p, _| p.toast_ticking = false);
                            break;
                        }
                    }
                })
                .detach();
            }
        });
    }

    /// Dismisses a toast by ID from the window's [`ChronoRootPlugin`] toast queue.
    #[cfg(feature = "components-feedback")]
    pub fn dismiss_toast(window: &Window, cx: &mut App, id: &str) {
        let id = id.to_owned();
        Self::with_plugin(window, cx, |this, cx| {
            this.toast_stack.update(cx, |s, cx| {
                s.dismiss_toast(&id, cx);
            });
        });
    }

    /// Dismisses all toasts from the window's [`ChronoRootPlugin`] toast queue.
    #[cfg(feature = "components-feedback")]
    pub fn dismiss_all_toasts(window: &Window, cx: &mut App) {
        Self::with_plugin(window, cx, |this, cx| {
            this.toast_stack
                .update(cx, |s, cx| s.dismiss_all_toasts(cx));
        });
    }
}

/// Convenience extension on [`App`] for pushing toasts into [`ChronoRootPlugin`].
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::ChronoToastExt as _;
/// use chronophoto_ui::components::feedback::ToastItem;
/// use gpui_kit::{App, Window};
///
/// # fn notify(window: &Window, cx: &mut App) {
/// cx.push_toast(window, ToastItem::new("saved", "SAVED"));
/// # }
/// ```
#[cfg(feature = "components-feedback")]
pub trait ChronoToastExt {
    /// Pushes `item` into the active window's [`ChronoRootPlugin`] toast queue.
    fn push_toast(&mut self, window: &Window, item: ToastItem);
}

#[cfg(feature = "components-feedback")]
impl ChronoToastExt for App {
    fn push_toast(&mut self, window: &Window, item: ToastItem) {
        ChronoRootPlugin::push_toast(window, self, item);
    }
}

impl Render for ChronoRootPlugin {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(not(feature = "components-overlays"))]
        let _ = (window, cx);
        #[cfg(feature = "components-overlays")]
        let alert = self.alert_dialog.as_ref().map(|(build, open)| {
            build(window, cx)
                .open(*open)
                .on_close(|w, cx| Self::close_alert_dialog(w, cx))
        });
        #[cfg(feature = "components-overlays")]
        let sheet = self.sheet.as_ref().map(|(build, open)| {
            build(window, cx)
                .open(*open)
                .on_close(|w, cx| Self::close_sheet(w, cx))
        });

        let root = div()
            .absolute()
            .inset_0()
            .child(AnnouncerHost::new())
            .child(self.tooltip_overlay.clone());

        #[cfg(feature = "components-overlays")]
        let root = root.children(alert).children(sheet);

        #[cfg(feature = "components-feedback")]
        let root = root.child(ToastStack::new(&self.toast_stack).id("root-toasts"));

        root
    }
}

impl RootPlugin for ChronoRootPlugin {
    fn prepare(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(theme) = cx.try_global::<ChronoTheme>() {
            let target = px(16.0 * theme.typography.effective_ui_scale());
            if (f32::from(window.rem_size()) - f32::from(target)).abs() > 1e-3 {
                window.set_rem_size(target);
            }
        }
    }
}

/// Idempotently initializes `gpui-kit`, the global [`Announcer`], and [`ChronoRootPlugin`].
///
/// Safe to call multiple times or after [`crate::theme::apply_theme`]. Calling
/// [`crate::theme::apply_theme`] without calling `init` remains safe without panicking.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
///
/// # fn bootstrap(cx: &mut App) {
/// chronophoto_ui::init(cx);
/// # }
/// ```
pub fn init(cx: &mut App) {
    if !cx.has_global::<ChronoInitialized>() {
        let existing_theme = cx.try_global::<ChronoTheme>().cloned();
        gpui_kit::init(cx);
        if let Some(theme) = existing_theme {
            ChronoTheme::apply_with_tokens(theme.palette, theme.typography, theme.tokens, cx);
        }
        cx.set_global(ChronoInitialized);
    }
    Announcer::ensure_initialized(cx);
    Root::register_plugin::<ChronoRootPlugin>(cx, ChronoRootPlugin::new);
}

#[cfg(all(test, feature = "test-support"))]
#[path = "root_tests.rs"]
mod tests;
