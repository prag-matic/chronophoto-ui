//! Pure-Rust WCAG contrast, Mica worst-case compositing, and High Contrast tests.

use super::*;
use crate::palette::color::{
    RgbaHex, WORST_CASE_DARK_MICA_BACKDROP, WORST_CASE_LIGHT_MICA_BACKDROP, composite_over,
    contrast_ratio,
};

pub(super) fn resolve_surface(fg: RgbaHex, bg: RgbaHex) -> RgbaHex {
    if fg.a() < 255 {
        composite_over(fg, bg)
    } else {
        fg
    }
}

pub(super) fn composite_mica_palette(p: &ThemePalette, desktop: RgbaHex) -> ThemePalette {
    let chrome_bg = resolve_surface(p.chrome_bg, desktop);
    let surface_bg = resolve_surface(p.surface_bg, desktop);
    ThemePalette {
        titlebar_bg: resolve_surface(p.titlebar_bg, desktop),
        chrome_bg,
        chrome_elevated: resolve_surface(p.chrome_elevated, chrome_bg),
        chrome_hover: resolve_surface(p.chrome_hover, chrome_bg),
        surface_bg,
        surface_header_bg: resolve_surface(p.surface_header_bg, desktop),
        surface_selected: resolve_surface(p.surface_selected, surface_bg),
        surface_hover: resolve_surface(p.surface_hover, surface_bg),
        input_bg: resolve_surface(p.input_bg, desktop),
        track_bg: resolve_surface(p.track_bg, desktop),
        modal_bg: resolve_surface(p.modal_bg, desktop),
        popover_bg: resolve_surface(p.popover_bg, desktop),
        disabled_bg: resolve_surface(p.disabled_bg, desktop),
        ..*p
    }
}

fn assert_min(label: &str, name: &str, fg: RgbaHex, bg: RgbaHex, min: f64) {
    let ratio = contrast_ratio(fg, bg);
    assert!(ratio >= min, "{label}: {name} contrast {ratio:.2} < {min}");
}

fn assert_text_and_focus_pairs(p: &ThemePalette, label: &str, text_min: f64) {
    let focus_min = if text_min >= 7.0 { 4.5 } else { 3.0 };
    for (name, fg, bg) in [
        ("chrome_text/chrome_bg", p.chrome_text, p.chrome_bg),
        (
            "chrome_text/chrome_elevated",
            p.chrome_text,
            p.chrome_elevated,
        ),
        ("chrome_text/chrome_hover", p.chrome_text, p.chrome_hover),
        ("chrome_muted/chrome_bg", p.chrome_muted, p.chrome_bg),
        (
            "chrome_muted/chrome_elevated",
            p.chrome_muted,
            p.chrome_elevated,
        ),
        ("chrome_text/input_bg", p.chrome_text, p.input_bg),
        ("chrome_text/modal_bg", p.chrome_text, p.modal_bg),
        ("chrome_text/popover_bg", p.chrome_text, p.popover_bg),
        ("surface_text/surface_bg", p.surface_text, p.surface_bg),
        (
            "surface_text/surface_header_bg",
            p.surface_text,
            p.surface_header_bg,
        ),
        (
            "surface_text/surface_selected",
            p.surface_text,
            p.surface_selected,
        ),
        (
            "surface_text/surface_hover",
            p.surface_text,
            p.surface_hover,
        ),
        ("surface_muted/surface_bg", p.surface_muted, p.surface_bg),
        (
            "surface_muted/surface_header_bg",
            p.surface_muted,
            p.surface_header_bg,
        ),
        (
            "surface_muted/surface_selected",
            p.surface_muted,
            p.surface_selected,
        ),
        ("accent_fg/accent", p.accent_foreground, p.accent),
        (
            "accent_fg/accent_hover",
            p.accent_foreground,
            p.accent_hover,
        ),
        (
            "accent_fg/accent_active",
            p.accent_foreground,
            p.accent_active,
        ),
        ("danger_fg/danger", p.danger_foreground, p.danger),
        ("warning_fg/warning", p.warning_foreground, p.warning),
        ("accent/chrome_elevated", p.accent, p.chrome_elevated),
        ("info/chrome_elevated", p.info, p.chrome_elevated),
        ("success/chrome_elevated", p.success, p.chrome_elevated),
        ("warning/chrome_elevated", p.warning, p.chrome_elevated),
        ("danger/chrome_elevated", p.danger, p.chrome_elevated),
        ("info/surface_bg", p.info, p.surface_bg),
        ("success/surface_bg", p.success, p.surface_bg),
        ("warning/surface_bg", p.warning, p.surface_bg),
        ("danger/surface_bg", p.danger, p.surface_bg),
    ] {
        assert_min(label, name, fg, bg, text_min);
    }
    for (name, bg) in [
        ("focus_ring/chrome_bg", p.chrome_bg),
        ("focus_ring/chrome_elevated", p.chrome_elevated),
        ("focus_ring/surface_bg", p.surface_bg),
    ] {
        assert_min(label, name, p.focus_ring, bg, focus_min);
    }
}

fn assert_alert_tint_contrast(p: &ThemePalette, label: &str, text_min: f64) {
    for (tone_name, hue) in [
        ("alert_danger", p.danger),
        ("alert_warning", p.warning),
        ("alert_success", p.success),
        ("alert_accent", p.accent),
    ] {
        let tint = RgbaHex::rgba((hue.0 & 0xFFFF_FF00) | 36);
        let tinted_bg = composite_over(tint, p.surface_bg);
        assert_min(label, &format!("{tone_name}_icon"), hue, tinted_bg, 3.0);
        let hover_overlay = RgbaHex::rgba((hue.0 & 0xFFFF_FF00) | 46);
        let hover_bg = composite_over(hover_overlay, tinted_bg);
        assert_min(
            label,
            &format!("{tone_name}_action_text"),
            p.surface_text,
            hover_bg,
            text_min,
        );
    }
}

pub(super) fn assert_palette_wcag(p: &ThemePalette, label: &str, text_min: f64) {
    assert_text_and_focus_pairs(p, label, text_min);
    assert_alert_tint_contrast(p, label, text_min);
}

#[test]
fn wcag_aa_contrast_passes_for_all_opaque_themes_and_fallbacks() {
    for p in BUILTIN_OPAQUE_THEMES {
        assert_palette_wcag(&p, p.id, 4.5);
    }
    for p in [MICA_DARK_FALLBACK, MICA_LIGHT_FALLBACK] {
        assert_palette_wcag(&p, p.id, 4.5);
    }
}

#[test]
fn wcag_aaa_contrast_passes_for_high_contrast_presets() {
    for p in [HIGH_CONTRAST_DARK, HIGH_CONTRAST_LIGHT] {
        assert_eq!(p.backdrop, crate::palette::ThemeBackdrop::Opaque);
        assert_eq!(p.shadow, RgbaHex::rgba(0x00000000));
        assert_palette_wcag(&p, p.id, 7.0);
    }
}

#[test]
fn wcag_contrast_passes_for_mica_over_worst_case_backdrops() {
    let worst_dark = RgbaHex::rgb(WORST_CASE_DARK_MICA_BACKDROP);
    let worst_light = RgbaHex::rgb(WORST_CASE_LIGHT_MICA_BACKDROP);

    let resolved_dark = composite_mica_palette(&MICA_DARK, worst_dark);
    assert_palette_wcag(&resolved_dark, "mica-dark@#4D4D4D", 4.5);

    let resolved_light = composite_mica_palette(&MICA_LIGHT, worst_light);
    assert_palette_wcag(&resolved_light, "mica-light@#6D6D6D", 4.5);

    for preset in ACCENT_PRESETS {
        let dark_accented = composite_mica_palette(&MICA_DARK.with_accent(preset), worst_dark);
        assert_palette_wcag(
            &dark_accented,
            &format!("mica-dark+{}+@#4D4D4D", preset.id),
            4.5,
        );

        let light_accented = composite_mica_palette(&MICA_LIGHT.with_accent(preset), worst_light);
        assert_palette_wcag(
            &light_accented,
            &format!("mica-light+{}+@#6D6D6D", preset.id),
            4.5,
        );
    }
}

#[test]
fn light_with_accent_calibrates_using_worst_case_composited_chrome_elevated() {
    let translucent_light = ThemePalette {
        chrome_bg: RgbaHex::rgba(0xFFFFFF88),
        chrome_elevated: RgbaHex::rgba(0xFFFFFF66),
        ..MICA_LIGHT
    };
    let dark_translucent_light = ThemePalette {
        chrome_bg: RgbaHex::rgba(0xFFFFFFE6),
        chrome_elevated: RgbaHex::rgba(0xFFFFFFE6),
        ..MICA_LIGHT
    };
    let calibrated_mid = translucent_light.with_accent(&ACCENT_PRESETS[0]);
    let calibrated_bright = dark_translucent_light.with_accent(&ACCENT_PRESETS[0]);
    assert_ne!(
        calibrated_mid.accent, calibrated_bright.accent,
        "translucent light chrome_elevated must drive dynamic worst-case accent calibration"
    );
}
