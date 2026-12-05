---
name: "Chronophoto UI"
description: "Calibrated Chronophotographic Interval Plate design system built on GPUI and GPUI Kit."
world: "Chronophotographic Interval Plate"
colors:
  titlebar-bg: "#141311"
  chrome-bg: "#141311"
  chrome-elevated: "#1b1a17"
  chrome-hover: "#24221e"
  chrome-border: "#2a2825"
  chrome-text: "#eae6df"
  chrome-muted: "#9b968d"
  surface-bg: "#1e1d1a"
  surface-header-bg: "#181714"
  surface-selected: "#2d2b26"
  surface-hover: "#262420"
  surface-border: "#2c2a27"
  surface-text: "#eae6df"
  surface-muted: "#9b968d"
  input-bg: "#141311"
  track-bg: "#0d0c0b"
  modal-scrim: "#141413aa"
  modal-bg: "#141311"
  popover-bg: "#141311"
  accent: "#e58a35"
  accent-hover: "#d97724"
  accent-active: "#c2661b"
  accent-foreground: "#141311"
  info: "#3b82f6"
  success: "#22c55e"
  warning: "#f59e0b"
  warning-foreground: "#141311"
  danger: "#f87171"
  danger-foreground: "#141311"
  disabled-bg: "#181714"
  disabled-text: "#6b675f"
  disabled-border: "#252320"
  focus-ring: "#e58a35"
  shadow: "#00000080"
typography:
  display:
    fontSize: "18px"
    fontWeight: 700
    lineHeight: 1.33
    letterSpacing: "0em"
  heading:
    fontSize: "15px"
    fontWeight: 700
    lineHeight: 1.33
    letterSpacing: "0em"
  row-primary:
    fontSize: "13.5px"
    fontWeight: 600
    lineHeight: 1.33
    letterSpacing: "0em"
  body:
    fontSize: "12px"
    fontWeight: 400
    lineHeight: 1.33
    letterSpacing: "0em"
  micro:
    fontSize: "11px"
    fontWeight: 400
    lineHeight: 1.27
    letterSpacing: "0em"
  header:
    fontSize: "10.5px"
    fontWeight: 600
    lineHeight: 1.33
    letterSpacing: "0.02em"
rounded:
  badge: "0px"
  control: "0px"
  modal: "0px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "20px"
chrome:
  section-header-height: "28px"
  modal-footer-height: "34px"
  indicator-bar-width: "3px"
  focus-ring-width: "2px"
  focus-ring-offset: "0px"
motion:
  detent-flash-ms: "240ms"
  micro-ms: "100ms"
  state-ms: "160ms"
  overlay-ms: "180ms"
---

# Chronophoto UI — Chronophotographic Interval Plate

`chronophoto-ui` is a pure-Rust GPUI design system implementing the **Chronophotographic Interval Plate** visual language on top of `gpui-kit`.

## Overview

The system pairs a deep structural chrome ground (`chrome-bg`, `#141311` in the default `Chronophotographic` preset) with a slightly lifted work surface (`surface-bg`, `#1E1D1A`) so dense tabular and telemetry interfaces remain legible without visual fatigue.

- **Tonal separation:** Structural rails, titlebars, inspectors, and modals sit on `chrome-bg`, while primary work surfaces and toolbars sit on `surface-bg`.
- **Semantic telemetry hues:** Calibrated hues—Selenium Amber (`accent`), Cyanotype Blue (`info`), Halide Emerald (`success`), Caution Ochre (`warning`), and Errata Vermilion (`danger`)—encode live state without decorative clutter.
- **Cross-platform typography:** System UI sans (`".SystemUIFont"`) pairs with platform-probed tabular monospace (`Consolas` on Windows, `Menlo` on macOS, `DejaVu Sans Mono` on Linux).
- **Sharp instrument corners:** strict `0px` square geometry across badges, controls, popovers, modals, progress tracks, and table-grid cells.

## Semantic Palette Roles

`ThemePalette` uses domain- and polarity-neutral roles:

- **Chrome / rail:** `titlebar_bg`, `chrome_bg`, `chrome_elevated`, `chrome_hover`, `chrome_border`, `chrome_text`, `chrome_muted`
- **Work surface:** `surface_bg`, `surface_header_bg`, `surface_selected`, `surface_hover`, `surface_border`, `surface_text`, `surface_muted`
- **Controls & overlays:** `input_bg`, `track_bg`, `modal_scrim`, `modal_bg`, `popover_bg`, `disabled_bg`, `disabled_text`, `disabled_border`, `shadow`
- **Semantic & accent:** `accent`, `accent_hover`, `accent_active`, `accent_foreground`, `info`, `success`, `warning`, `warning_foreground`, `danger`, `danger_foreground`, `focus_ring`

## Windows 11 Mica (Variant C: Unified Translucent Plate)

When `mica` is enabled and available on Windows 11 (build `>= 22621`), structural chrome carries native DWM Mica (`DWMSBT_MAINWINDOW` / `DWMSBT_TABBEDWINDOW`) while dense work surfaces, inputs, modals, and popovers sit on calibrated frosted plates. Outside Windows 11 Mica, `resolve_palette` degrades cleanly to paired opaque fallback palettes (`MICA_DARK_FALLBACK`, `MICA_LIGHT_FALLBACK`).

## Structural Chrome & Recessed Gutters

- **Guttered Titlebar (`WindowTitleBar` + `TitleBarPill`):** `TitleBarVariant::Guttered` renders a `40px` borderless `chrome_bg` bar (`8px` start / `6px` end padding) aligned to `24px` floating `TitleBarPill` chips (`chrome_elevated` fill, `1px` `chrome_border` perimeter). `TitleBarVariant::Flush` preserves the classic `34px` full-height cell bar with `1px` bottom rule.
- **Recessed Workspace Bays (`PaneBay` + `PanePlate` + `SplitSash::recessed`):** `PaneBay` separates `PanePlate` regions with `8px` (`spacing.sm`) recessed `chrome_bg` channels (and `top_inset(false)` beneath a `Guttered` titlebar), while `SplitSash::recessed(true)` hides the resting `1px` hairline and reveals the `3px × 28px` thumb pill on hover or drag. `PanePlateTone::AdaptiveSurface` automatically resolves to `ChromeElevated` under Mica/MicaAlt and `Surface` on opaque palettes.
