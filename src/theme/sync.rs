//! Synchronization from [`ChronoTheme`] into `gpui_kit::component::Theme`.

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::{App, Hsla, px};

use super::ThemeTypography;
use crate::palette::{PaletteTone, ThemeBackdrop, ThemePalette};
use crate::tokens::DesignTokens;

pub(super) fn sync_gpui_kit_theme(
    palette: ThemePalette,
    typography: &ThemeTypography,
    tokens: DesignTokens,
    cx: &mut App,
) {
    if !cx.has_global::<gpui_kit::component::ThemeRegistry>() {
        gpui_kit::init(cx);
    }
    let mode = match palette.tone {
        PaletteTone::Dark => ThemeMode::Dark,
        PaletteTone::Light => ThemeMode::Light,
    };
    Theme::change(mode, None, cx);

    Theme::update(cx, |theme| {
        theme.radius = tokens.radii.control;
        theme.radius_lg = tokens.radii.modal;
        theme.window_radius = px(0.0);
        theme.cursor_blink = gpui_kit::base::input::CursorBlink::default();

        if palette.backdrop != ThemeBackdrop::Opaque {
            theme.background = Hsla::transparent_black();
            theme.tokens.background = Hsla::transparent_black().into();
        } else {
            let bg = palette.chrome_bg.hsla();
            theme.background = bg;
            theme.tokens.background = bg.into();
        }

        theme.foreground = palette.chrome_text.hsla();
        theme.border = palette.surface_border.hsla();
        theme.window_border = palette.chrome_border.hsla();
        theme.drag_border = palette.accent.hsla();
        theme.scrollbar = palette.chrome_bg.hsla();
        theme.scrollbar_thumb = palette.chrome_border.hsla();
        theme.scrollbar_thumb_hover = palette.chrome_muted.hsla();

        theme.input = palette.input_bg.hsla();
        theme.ring = palette.focus_ring.hsla();
        theme.selection = palette.accent.hsla().opacity(0.28);
        theme.caret = palette.accent.hsla();

        theme.popover = palette.popover_bg.hsla();
        theme.popover_foreground = palette.chrome_text.hsla();
        theme.title_bar = palette.titlebar_bg.hsla();
        theme.title_bar_border = palette.chrome_border.hsla();

        theme.muted = palette.chrome_elevated.hsla();
        theme.muted_foreground = palette.chrome_muted.hsla();

        theme.secondary = palette.chrome_elevated.hsla();
        theme.secondary_hover = palette.chrome_hover.hsla();
        theme.secondary_active = palette.surface_selected.hsla();
        theme.secondary_foreground = palette.chrome_text.hsla();

        theme.primary = palette.accent.hsla();
        theme.primary_hover = palette.accent_hover.hsla();
        theme.primary_active = palette.accent_active.hsla();
        theme.primary_foreground = palette.accent_foreground.hsla();

        theme.accent = palette.surface_hover.hsla();
        theme.accent_foreground = palette.surface_text.hsla();

        theme.info = palette.info.hsla();
        theme.success = palette.success.hsla();
        theme.warning = palette.warning.hsla();
        theme.warning_hover = palette.warning.hsla();
        theme.warning_active = palette.warning.hsla();
        theme.warning_foreground = palette.warning_foreground.hsla();

        theme.danger = palette.danger.hsla();
        theme.danger_hover = palette.danger.hsla();
        theme.danger_active = palette.danger.hsla();
        theme.danger_foreground = palette.danger_foreground.hsla();

        theme.button = palette.chrome_elevated.hsla();
        theme.button_hover = palette.chrome_hover.hsla();
        theme.button_active = palette.surface_selected.hsla();
        theme.button_foreground = palette.chrome_text.hsla();

        theme.button_primary = palette.accent.hsla();
        theme.button_primary_hover = palette.accent_hover.hsla();
        theme.button_primary_active = palette.accent_active.hsla();
        theme.button_primary_foreground = palette.accent_foreground.hsla();

        theme.table = palette.surface_bg.hsla();
        theme.table_active = palette.surface_selected.hsla();
        theme.table_active_border = palette.accent.hsla();
        theme.table_even = palette.surface_bg.hsla();
        theme.table_head = palette.surface_header_bg.hsla();
        theme.table_head_foreground = palette.chrome_muted.hsla();
        theme.table_foot = palette.chrome_bg.hsla();
        theme.table_foot_foreground = palette.chrome_muted.hsla();
        theme.table_hover = palette.surface_hover.hsla();
        theme.table_row_border = palette.surface_border.hsla();

        theme.button_secondary = palette.chrome_elevated.hsla();
        theme.button_secondary_hover = palette.chrome_hover.hsla();
        theme.button_secondary_active = palette.surface_selected.hsla();
        theme.button_secondary_foreground = palette.chrome_text.hsla();

        theme.button_danger = palette.danger.hsla();
        theme.button_danger_hover = palette.danger.hsla();
        theme.button_danger_active = palette.danger.hsla();
        theme.button_danger_foreground = palette.danger_foreground.hsla();

        if let Some(ref sans) = typography.sans_font {
            theme.font_family = sans.clone();
        }
        if let Some(ref mono) = typography.mono_font {
            theme.mono_font_family = mono.clone();
        }
    });
}

#[cfg(all(test, feature = "test-support"))]
mod gpui_tests {
    use super::super::{
        ChronoAppExt, ChronoTheme, ThemeTypography, apply_theme, apply_theme_with_accent,
    };
    use crate::palette::{CHRONOPHOTOGRAPHIC, MICA_DARK};
    use crate::tokens::{DesignTokens, RADIUS_CONTROL, RADIUS_MODAL};
    use gpui_kit::component::Theme;
    use gpui_kit::{Hsla, TestAppContext, WindowAppearance};

    #[gpui_kit::test]
    fn apply_theme_syncs_chrono_global_and_base_theme(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            let applied = apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
            assert_eq!(applied, CHRONOPHOTOGRAPHIC);
            assert_eq!(cx.chrono().palette, CHRONOPHOTOGRAPHIC);
            assert_eq!(cx.chrono().tokens, DesignTokens::CHRONO_DEFAULT);

            let kit_theme = Theme::global(cx);
            assert!(!kit_theme.cursor_blink.is_steady());
            assert_eq!(kit_theme.radius, RADIUS_CONTROL);
            assert_eq!(kit_theme.radius_lg, RADIUS_MODAL);
            assert_eq!(kit_theme.background, CHRONOPHOTOGRAPHIC.chrome_bg.hsla());
            assert_eq!(kit_theme.primary, CHRONOPHOTOGRAPHIC.accent.hsla());

            assert!(!cx.chrono_mono_font().is_empty());
            let custom_typo = ThemeTypography {
                mono_font: Some("JetBrains Mono".into()),
                ui_scale: 1.15,
                ..ThemeTypography::default()
            };
            ChronoTheme::apply_with_tokens(
                CHRONOPHOTOGRAPHIC,
                custom_typo.clone(),
                DesignTokens::COMPACT,
                cx,
            );
            apply_theme_with_accent(
                "chronophotographic",
                Some("cobalt"),
                WindowAppearance::Dark,
                false,
                cx,
            );
            assert_eq!(cx.chrono().typography, custom_typo);
            assert_eq!(cx.chrono().tokens, DesignTokens::COMPACT);
            assert_eq!(cx.chrono_mono_font(), "JetBrains Mono");

            let base_theme = cx.global::<gpui_kit::base::Theme>();
            assert_eq!(base_theme.appearance, gpui_kit::base::ThemeAppearance::Dark);
            assert_eq!(
                base_theme.tokens.colors.background,
                CHRONOPHOTOGRAPHIC.chrome_bg.hsla()
            );
            assert_eq!(
                base_theme.tokens.colors.primary,
                CHRONOPHOTOGRAPHIC.accent.hsla()
            );
        });
    }

    #[gpui_kit::test]
    fn apply_mica_theme_sets_transparent_root_and_syncs_base(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            let applied = apply_theme("mica-dark", WindowAppearance::Dark, true, cx);
            assert_eq!(applied, MICA_DARK);
            assert_eq!(cx.chrono().palette, MICA_DARK);

            let kit_theme = Theme::global(cx);
            assert_eq!(kit_theme.background, Hsla::transparent_black());
            assert_eq!(kit_theme.title_bar, Hsla::transparent_black());

            let base_theme = cx.global::<gpui_kit::base::Theme>();
            assert_eq!(
                base_theme.tokens.colors.background,
                Hsla::transparent_black()
            );
        });
    }
}
