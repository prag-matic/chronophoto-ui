# Win32 `GetSysColor` High Contrast Synthesis & Worst-Case Mica Calibration

Status: accepted

On Windows, Contrast Themes (`HCF_HIGHCONTRASTON`) synthesize a live `ThemePalette` from Win32 `GetSysColor` (`COLOR_*` paired indices, `GetSysColorBrush`-guarded `COLOR_GRAYTEXT`) rather than adding a WinRT `UISettings` dependency, forcing `ThemeBackdrop::Opaque`, suppressing `with_accent` overrides, setting `shadow` to `0x00000000`, and enforcing `1px` `COLOR_WINDOWTEXT` borders. Across all presets, disabled controls use explicit `disabled_bg`/`disabled_text`/`disabled_border` `Role`s instead of `.opacity(0.55)` washes, and `MICA_DARK` / `MICA_LIGHT` / light `with_accent` calibration are verified against conservative worst-case desktop composites (`#4D4D4D` and `#6D6D6D`) at `>= 4.5:1`.

## Considered Options

- **Add WinRT `windows` crate for `UISettings`:** Rejected because `windows-sys 0.60` already exposes `GetSysColor` and `GetSysColorBrush` under existing Cargo features without introducing heavy WinRT projections.
- **Keep `.opacity(0.55)` disabled washes and skip Mica in `assert_palette_wcag`:** Rejected because translucent washes collapse contrast unpredictably over DWM Mica and existing `MICA_DARK`/`MICA_LIGHT` presets fail `< 4.5:1` under worst-case wallpaper tints.

## Consequences

- `ThemePalette` gains explicit `disabled_*`, `warning*`, `chrome_hover`, and `shadow` `Role`s (`34` color `Role`s total), and `PaletteTone::Light` `with_accent` calibrates against worst-case composited `chrome_elevated` rather than an opaque constant.
- Platform High Contrast synthesis and static `hc-dark`/`hc-light` presets remain deterministic and testable without live COM/WinRT initialization.
