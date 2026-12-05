use std::collections::BTreeSet;

use super::*;
use crate::palette::{CHRONOPHOTOGRAPHIC, RgbaHex};

fn extract_frontmatter(md: &str) -> &str {
    let rest = md
        .strip_prefix("---\n")
        .or_else(|| md.strip_prefix("---\r\n"))
        .expect("DESIGN.md must start with YAML frontmatter ---");
    let end = rest
        .find("\n---")
        .expect("DESIGN.md must close YAML frontmatter with ---");
    &rest[..end]
}

fn strip_quotes(raw: &str) -> &str {
    raw.trim().trim_matches('"').trim_matches('\'')
}

fn parse_suffix(raw: &str, suffix: &str) -> f32 {
    strip_quotes(raw)
        .strip_suffix(suffix)
        .unwrap_or_else(|| panic!("expected '{suffix}' suffix in '{raw}'"))
        .parse::<f32>()
        .expect("expected numeric value")
}

fn parse_hex_color(raw: &str) -> RgbaHex {
    let trimmed = strip_quotes(raw);
    let hex = trimmed
        .strip_prefix('#')
        .expect("expected #RRGGBB or #RRGGBBAA hex");
    let val = u32::from_str_radix(hex, 16).expect("valid hex");
    match hex.len() {
        6 => RgbaHex::rgb(val),
        8 => RgbaHex::rgba(val),
        other => panic!("unexpected hex length {other} for '{trimmed}'"),
    }
}

fn assert_close(actual: f32, expected: f32, tol: f32, label: &str) {
    assert!(
        (actual - expected).abs() < tol,
        "DESIGN.md {label} {actual} != {expected}"
    );
}

fn expected_color(key: &str) -> RgbaHex {
    match key {
        "titlebar-bg" => CHRONOPHOTOGRAPHIC.titlebar_bg,
        "chrome-bg" => CHRONOPHOTOGRAPHIC.chrome_bg,
        "chrome-elevated" => CHRONOPHOTOGRAPHIC.chrome_elevated,
        "chrome-hover" => CHRONOPHOTOGRAPHIC.chrome_hover,
        "chrome-border" => CHRONOPHOTOGRAPHIC.chrome_border,
        "chrome-text" => CHRONOPHOTOGRAPHIC.chrome_text,
        "chrome-muted" => CHRONOPHOTOGRAPHIC.chrome_muted,
        "surface-bg" => CHRONOPHOTOGRAPHIC.surface_bg,
        "surface-header-bg" => CHRONOPHOTOGRAPHIC.surface_header_bg,
        "surface-selected" => CHRONOPHOTOGRAPHIC.surface_selected,
        "surface-hover" => CHRONOPHOTOGRAPHIC.surface_hover,
        "surface-border" => CHRONOPHOTOGRAPHIC.surface_border,
        "surface-text" => CHRONOPHOTOGRAPHIC.surface_text,
        "surface-muted" => CHRONOPHOTOGRAPHIC.surface_muted,
        "input-bg" => CHRONOPHOTOGRAPHIC.input_bg,
        "track-bg" => CHRONOPHOTOGRAPHIC.track_bg,
        "modal-scrim" => CHRONOPHOTOGRAPHIC.modal_scrim,
        "modal-bg" => CHRONOPHOTOGRAPHIC.modal_bg,
        "popover-bg" => CHRONOPHOTOGRAPHIC.popover_bg,
        "accent" => CHRONOPHOTOGRAPHIC.accent,
        "accent-hover" => CHRONOPHOTOGRAPHIC.accent_hover,
        "accent-active" => CHRONOPHOTOGRAPHIC.accent_active,
        "accent-foreground" => CHRONOPHOTOGRAPHIC.accent_foreground,
        "info" => CHRONOPHOTOGRAPHIC.info,
        "success" => CHRONOPHOTOGRAPHIC.success,
        "warning" => CHRONOPHOTOGRAPHIC.warning,
        "warning-foreground" => CHRONOPHOTOGRAPHIC.warning_foreground,
        "danger" => CHRONOPHOTOGRAPHIC.danger,
        "danger-foreground" => CHRONOPHOTOGRAPHIC.danger_foreground,
        "disabled-bg" => CHRONOPHOTOGRAPHIC.disabled_bg,
        "disabled-text" => CHRONOPHOTOGRAPHIC.disabled_text,
        "disabled-border" => CHRONOPHOTOGRAPHIC.disabled_border,
        "focus-ring" => CHRONOPHOTOGRAPHIC.focus_ring,
        "shadow" => CHRONOPHOTOGRAPHIC.shadow,
        other => panic!("unexpected color key in DESIGN.md: {other}"),
    }
}

fn expected_type_token(role: &str) -> TypeToken {
    let scale = DesignTokens::CHRONO_DEFAULT.typography;
    match role {
        "display" => scale.display,
        "heading" => scale.heading,
        "row-primary" => scale.row_primary,
        "body" => scale.body,
        "micro" => scale.micro,
        "header" => scale.header,
        other => panic!("unexpected typography role in DESIGN.md: {other}"),
    }
}

fn insert_unique<'a>(set: &mut BTreeSet<&'a str>, key: &'a str, section: &str) {
    assert!(
        set.insert(key),
        "duplicate {section} key '{key}' in DESIGN.md"
    );
}

#[test]
fn design_md_frontmatter_matches_rust_tokens_and_palette() {
    let yaml = extract_frontmatter(include_str!("../../DESIGN.md"));
    let defaults = DesignTokens::CHRONO_DEFAULT;

    let mut section = "";
    let mut sub_section = "";
    let mut seen_colors = BTreeSet::new();
    let mut seen_type_roles = BTreeSet::new();
    let mut seen_type_props = BTreeSet::new();
    let mut seen_radii = BTreeSet::new();
    let mut seen_spacing = BTreeSet::new();
    let mut seen_chrome = BTreeSet::new();
    let mut seen_motion = BTreeSet::new();

    for raw_line in yaml.lines() {
        let line = raw_line.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        let trimmed = line.trim();
        if indent == 0 {
            if let Some((k, _)) = trimmed.split_once(':') {
                section = k.trim();
                sub_section = "";
            }
            continue;
        }

        let Some((k, v)) = trimmed.split_once(':') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        match section {
            "colors" => {
                insert_unique(&mut seen_colors, key, "colors");
                assert_eq!(
                    parse_hex_color(val),
                    expected_color(key),
                    "DESIGN.md color '{key}' drifted"
                );
            }
            "typography" if indent == 2 && val.is_empty() => {
                sub_section = key;
                let _ = expected_type_token(sub_section);
                insert_unique(&mut seen_type_roles, sub_section, "typography");
            }
            "typography" => {
                let token = expected_type_token(sub_section);
                assert!(
                    seen_type_props.insert((sub_section, key)),
                    "duplicate typography.{sub_section}.{key} in DESIGN.md"
                );
                let label = format!("typography.{sub_section}.{key}");
                match key {
                    "fontSize" => {
                        assert_close(parse_suffix(val, "px"), f32::from(token.size), 1e-3, &label)
                    }
                    "fontWeight" => assert_close(
                        strip_quotes(val)
                            .parse::<f32>()
                            .expect("numeric fontWeight"),
                        token.weight.0,
                        1e-3,
                        &label,
                    ),
                    "lineHeight" => assert_close(
                        strip_quotes(val)
                            .parse::<f32>()
                            .expect("numeric lineHeight"),
                        token.line_height,
                        1e-3,
                        &label,
                    ),
                    "letterSpacing" => assert_close(
                        parse_suffix(val, "em"),
                        token.letter_spacing_em,
                        1e-4,
                        &label,
                    ),
                    other => panic!("unexpected typography property '{other}' in {sub_section}"),
                }
            }
            "rounded" => {
                insert_unique(&mut seen_radii, key, "rounded");
                let expected = match key {
                    "badge" => f32::from(defaults.radii.badge),
                    "control" => f32::from(defaults.radii.control),
                    "modal" => f32::from(defaults.radii.modal),
                    other => panic!("unexpected rounded key in DESIGN.md: {other}"),
                };
                assert_close(
                    parse_suffix(val, "px"),
                    expected,
                    1e-3,
                    &format!("rounded.{key}"),
                );
            }
            "spacing" => {
                insert_unique(&mut seen_spacing, key, "spacing");
                let expected = match key {
                    "xs" => f32::from(defaults.spacing.xs),
                    "sm" => f32::from(defaults.spacing.sm),
                    "md" => f32::from(defaults.spacing.md),
                    "lg" => f32::from(defaults.spacing.lg),
                    "xl" => f32::from(defaults.spacing.xl),
                    other => panic!("unexpected spacing key in DESIGN.md: {other}"),
                };
                assert_close(
                    parse_suffix(val, "px"),
                    expected,
                    1e-3,
                    &format!("spacing.{key}"),
                );
            }
            "chrome" => {
                insert_unique(&mut seen_chrome, key, "chrome");
                let expected = match key {
                    "section-header-height" => f32::from(defaults.chrome.section_header_height),
                    "modal-footer-height" => f32::from(defaults.chrome.modal_footer_height),
                    "indicator-bar-width" => f32::from(defaults.chrome.indicator_bar_width),
                    "focus-ring-width" => f32::from(defaults.chrome.focus_ring_width),
                    "focus-ring-offset" => f32::from(defaults.chrome.focus_ring_offset),
                    other => panic!("unexpected chrome key in DESIGN.md: {other}"),
                };
                assert_close(
                    parse_suffix(val, "px"),
                    expected,
                    1e-3,
                    &format!("chrome.{key}"),
                );
            }
            "motion" => {
                insert_unique(&mut seen_motion, key, "motion");
                let expected = match key {
                    "detent-flash-ms" => defaults.motion.detent_flash_ms,
                    "micro-ms" => defaults.motion.micro_ms as f32,
                    "state-ms" => defaults.motion.state_ms as f32,
                    "overlay-ms" => defaults.motion.overlay_ms as f32,
                    other => panic!("unexpected motion key in DESIGN.md: {other}"),
                };
                assert_close(
                    parse_suffix(val, "ms"),
                    expected,
                    1e-3,
                    &format!("motion.{key}"),
                );
            }
            _ => {}
        }
    }

    assert_eq!(seen_colors.len(), 34, "expected 34 unique color tokens");
    assert_eq!(
        seen_type_roles.len(),
        6,
        "expected 6 unique typography roles"
    );
    assert_eq!(
        seen_type_props.len(),
        24,
        "expected 24 unique typography properties"
    );
    assert_eq!(seen_radii.len(), 3, "expected 3 unique radius tokens");
    assert_eq!(seen_spacing.len(), 5, "expected 5 unique spacing tokens");
    assert_eq!(seen_chrome.len(), 5, "expected 5 unique chrome tokens");
    assert_eq!(seen_motion.len(), 4, "expected 4 unique motion tokens");
}
