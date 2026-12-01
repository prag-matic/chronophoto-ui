use gpui_kit::base::test_support;
use gpui_kit::{Context, IntoElement, Render, TestAppContext, WindowAppearance, div};

use super::*;
use crate::palette::{CHRONOPHOTOGRAPHIC, ThemeCatalog};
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
        assert!(test_support::find(window, &[], &"chrono-announcer-polite".into()).is_some());
        assert!(test_support::find(window, &[], &"chrono-announcer-assertive".into()).is_some());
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
        let _ =
            apply_theme_with_accent("archival", Some("blue"), WindowAppearance::Light, false, cx);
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
