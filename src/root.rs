//! Application bootstrap (`chronophoto_ui::init`) and [`ChronoRootPlugin`].

use gpui_kit::base::{Root, RootPlugin, TooltipOverlay};
use gpui_kit::{
    App, AppContext as _, Context, Entity, Global, IntoElement, ParentElement as _, Render, Window,
    div, px,
};

use crate::a11y::{Announcer, AnnouncerHost};
use crate::theme::ChronoTheme;

#[derive(Default)]
struct ChronoInitialized;

impl Global for ChronoInitialized {}

/// Presentation-layer [`RootPlugin`] mounted in every `gpui_kit::open_window` / [`Root`] window.
///
/// Synchronizes `window.set_rem_size(px(16.0 * typography.effective_ui_scale()))` in
/// [`RootPlugin::prepare`] and mounts [`AnnouncerHost`] and `TooltipOverlay` (`LayerPriority::TOOLTIP = 200`).
pub struct ChronoRootPlugin {
    tooltip_overlay: Entity<TooltipOverlay>,
}

impl ChronoRootPlugin {
    fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_global::<Announcer>(|_, cx| cx.notify()).detach();
        cx.observe_global::<ChronoTheme>(|_, cx| cx.notify())
            .detach();
        Self {
            tooltip_overlay: cx.new(|_| TooltipOverlay::new()),
        }
    }

    pub(crate) fn tooltip_overlay(window: &Window, cx: &App) -> Option<Entity<TooltipOverlay>> {
        let root = window.root::<Root>()??;
        let plugin = root.read(cx).plugin::<Self>()?;
        Some(plugin.read(cx).tooltip_overlay.clone())
    }
}

impl Render for ChronoRootPlugin {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(AnnouncerHost::new())
            .child(self.tooltip_overlay.clone())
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
mod tests {
    use gpui_kit::base::test_support;
    use gpui_kit::{Context, IntoElement, Render, TestAppContext, WindowAppearance, div};

    use super::*;
    use crate::palette::CHRONOPHOTOGRAPHIC;
    use crate::palette::ThemeCatalog;
    use crate::theme::{
        ThemeTypography, apply_theme, apply_theme_with_accent, apply_theme_with_catalog,
    };

    struct BlankView;
    impl Render for BlankView {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
        }
    }

    #[gpui_kit::test]
    fn init_registers_root_plugin_syncs_rem_size_and_mounts_announcer(cx: &mut TestAppContext) {
        cx.update(|cx| {
            init(cx);
            init(cx);
            ChronoTheme::apply(
                CHRONOPHOTOGRAPHIC,
                ThemeTypography::default().with_ui_scale(1.5),
                cx,
            );
        });

        let (root, cx) = cx.add_window_view(|window, cx| {
            let content = cx.new(|_| BlankView);
            Root::new(content, window, cx)
        });

        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
            assert_eq!(window.rem_size(), px(24.0));
            assert!(
                test_support::find(window, &[], &"chrono-announcer-polite".into()).is_some(),
                "ChronoRootPlugin should mount polite announcer"
            );
            assert!(
                test_support::find(window, &[], &"chrono-announcer-assertive".into()).is_some(),
                "ChronoRootPlugin should mount assertive announcer"
            );
            assert!(root.read(cx).plugin::<ChronoRootPlugin>().is_some());
        });

        cx.update(|_, cx| {
            ChronoTheme::apply(
                CHRONOPHOTOGRAPHIC,
                ThemeTypography::default().with_ui_scale(2.0),
                cx,
            );
        });
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
            assert_eq!(window.rem_size(), px(32.0));
        });
    }

    #[gpui_kit::test]
    fn apply_theme_variants_without_init_never_panic(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let _ = apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
            let _ = apply_theme_with_accent(
                "archival",
                Some("blue"),
                WindowAppearance::Light,
                false,
                cx,
            );
            let _ = apply_theme_with_catalog(
                &ThemeCatalog::new(),
                "nordic",
                None,
                WindowAppearance::Dark,
                false,
                cx,
            );
            Announcer::polite("Ignored when uninitialized", cx);
            Announcer::assertive("Also ignored", cx);
            assert!(Announcer::polite_announcement(cx).is_none());
            assert!(Announcer::assertive_announcement(cx).is_none());
        });
    }
}
