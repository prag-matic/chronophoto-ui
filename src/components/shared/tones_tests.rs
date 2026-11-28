use crate::components::shared::{AlertTone, BadgeTone, CellBorder, GridTone, NavRowTone};
use crate::palette::CHRONOPHOTOGRAPHIC;

#[test]
fn grid_tone_maps_neutral_palette_roles() {
    let p = &CHRONOPHOTOGRAPHIC;
    assert_eq!(GridTone::Surface.border_color(p), p.surface_border.hsla());
    assert_eq!(GridTone::Surface.rest_bg(p), p.surface_header_bg.hsla());
    assert_eq!(GridTone::Surface.rest_fg(p), p.surface_text.hsla());
    assert_eq!(GridTone::Chrome.border_color(p), p.chrome_border.hsla());
    assert_eq!(GridTone::Chrome.rest_bg(p), p.chrome_elevated.hsla());
    assert_eq!(GridTone::Chrome.rest_fg(p), p.chrome_text.hsla());
    assert_eq!(GridTone::Primary.rest_bg(p), p.accent.hsla());
    assert_eq!(GridTone::Primary.hover_bg(p), p.accent_hover.hsla());
    assert_eq!(GridTone::Danger.rest_fg(p), p.danger.hsla());
    assert_eq!(GridTone::Danger.hover_fg(p), p.danger_foreground.hsla());
}

#[test]
fn cell_border_flags_match_variants() {
    assert!(!CellBorder::None.has_start() && !CellBorder::None.has_end());
    assert!(CellBorder::Start.has_start() && !CellBorder::Start.has_end());
    assert!(!CellBorder::End.has_start() && CellBorder::End.has_end());
    assert!(CellBorder::Both.has_start() && CellBorder::Both.has_end());
}

#[test]
fn badge_and_alert_tones_map_semantic_colors() {
    let p = &CHRONOPHOTOGRAPHIC;
    assert_eq!(BadgeTone::Success.text_color(p), p.success.hsla());
    assert_eq!(BadgeTone::Warning.text_color(p), p.warning.hsla());
    assert_eq!(BadgeTone::Warning.border_color(p), p.warning.hsla());
    assert_eq!(BadgeTone::Danger.border_color(p), p.danger.hsla());
    assert_eq!(BadgeTone::Accent.border_color(p), p.accent.hsla());
    assert_eq!(BadgeTone::Accent.text_color(p), p.accent.hsla());

    assert_eq!(AlertTone::Danger.surface_bg(p), p.danger_surface());
    assert_eq!(AlertTone::Warning.surface_bg(p), p.warning_surface());
    assert_eq!(AlertTone::Warning.accent_color(p), p.warning.hsla());
    assert_eq!(AlertTone::Info.accent_color(p), p.info.hsla());
    assert_eq!(AlertTone::Success.accent_color(p), p.success.hsla());
    assert_eq!(AlertTone::Accent.accent_color(p), p.accent.hsla());
    assert_ne!(AlertTone::Danger.action_hover_bg(p), p.accent.hsla());
    assert_ne!(AlertTone::Success.action_hover_bg(p), p.accent.hsla());
    assert_ne!(
        AlertTone::Danger.action_rest_bg(p),
        GridTone::Chrome.rest_bg(p)
    );
    assert_ne!(
        NavRowTone::Chrome.selected_bg(p),
        NavRowTone::Chrome.hover_bg(p)
    );
    assert_eq!(
        NavRowTone::SurfaceSelection.border_color(p),
        p.surface_border.hsla()
    );
    assert_eq!(
        NavRowTone::SurfaceSelection.text_color(p, true),
        p.surface_text.hsla()
    );
}
