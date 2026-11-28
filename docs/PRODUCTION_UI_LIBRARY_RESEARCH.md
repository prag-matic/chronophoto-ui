# Production-Grade UI Library Requirements for `chronophoto-ui`

> **Scope & Method:** This report evaluates what components, primitives, design-system foundations, accessibility infrastructure, API ergonomics, and quality gates `chronophoto-ui` requires to serve as a production-grade pure-Rust GPUI UI library. Every finding is grounded in primary sources: direct inspection of `chronophoto-ui` (`v0.1.0`), the underlying `gpui-kit` (`0.10.0`) / `gpui-base` (`0.10.0`) / `gpui-component` (`0.10.0`) / `gpui-pre` (`0.3.12`) crates, W3C WAI-ARIA APG & WCAG 2.2 specifications, the W3C Design Tokens Community Group (DTCG) 2025.10 specification, Open UI explainers, AccessKit documentation, and Microsoft Fluent 2 / Win32 DWM specifications.

---

## 1. Current Baseline Inventory of `chronophoto-ui`

`chronophoto-ui` (`Cargo.toml`) is a pure-Rust GPUI design system crate (`edition = "2024"`, `version = "0.1.0"`) implementing the **Chronophotographic Interval Plate** visual language (`DESIGN.md`) on top of `gpui-kit = "0.10.0"`.

### 1.1 Crate Structure & `gpui-kit` Dependency Boundary

`gpui-kit` (`gpui-kit-0.10.0/src/lib.rs`) acts as a unified facade re-exporting four layers:

| Layer | Underlying Crate | Version | Role in Stack |
| :--- | :--- | :--- | :--- |
| Core Engine | `gpui-pre` / `gpui-pre-platform` / `gpui-pre-windows` | `=0.3.12` | GPU-accelerated scene graph, text layout, AccessKit bridge, input/focus, test harness (`gpui_kit::*`) |
| Headless Behavior | `gpui-base` | `0.10.0` | Unstyled interactive primitives, focus trap, popup positioner, RTL helpers, reduced-motion listener, `SemanticThemeTokens` (`gpui_kit::base::*`) |
| Styled Reference Kit | `gpui-component` | `0.10.0` | 60+ shadcn-inspired styled widgets, `Theme`/`ThemeColor`, `rust_i18n`, charts, virtualized table/tree (`gpui_kit::component::*`) |
| Assets | `gpui-kit-assets` | `0.10.0` | Embedded Lucide SVG icon catalog (`AllAssets`, `IconName`, `IconNamed`) (`gpui_kit::assets::*`) |

**Current boundary in `chronophoto-ui`:**
- `chronophoto-ui` builds custom `div()`-based `RenderOnce` elements for 17 of its 19 public components, calling into `gpui_kit` selectively for:
  - `gpui_kit::component::input::{Input, InputState}` inside `GridInputBox` (`src/components/forms/input_box.rs`) and `GridCompactInputRow` (`src/components/forms/compact_input_row.rs`)
  - `gpui_kit::component::tooltip::Tooltip` inside hover tooltips
  - `gpui_kit::component::Icon` and `gpui_kit::assets::{AllAssets, IconName, IconNamed}`
  - `gpui_kit::base::FocusTrapElement` inside `ModalBackdrop` (`src/components/overlays/modal_backdrop.rs`)
  - `gpui_kit::base::InteractiveElementExt` inside `SplitSash` (`src/components/layout/split_sash.rs`)
  - `gpui_kit::component::{Theme, ThemeMode}` synchronized from `ChronoTheme` (`src/theme/sync.rs`)
- Crucially, `chronophoto-ui` **does not yet leverage** most of `gpui-base` (`FocusTrap` focus restoration, `A11yDisabledExt`, `ReduceMotionPreference`, `LayoutDirection`/`LogicalStyledExt`, `Popup`/`Positioner`, `Dialog`/`AlertDialog`, `Tabs` roving tabindex, `Table`, `Tree`, `Select`, `Combobox`, `ToastManager`, `VirtualList`).

### 1.2 Existing Component Inventory (19 Components / 6 Categories)

All component modules live under `src/components/` and are gated by Cargo features bundled into `components-core` (`Cargo.toml`):

| Category (`feature`) | Component | File Path | Underlying Primitives Used |
| :--- | :--- | :--- | :--- |
| **Actions** (`components-actions`) | `GridCellButton` | `src/components/actions/cell_button.rs` | `div()`, `Role::Button`, `FocusHandle`, `Tooltip`, `Icon` |
| | `GridBoxedButton` | `src/components/actions/boxed_button.rs` | Wraps `GridCellButton` in `1px`-bordered box |
| **Indicators** (`components-indicators`) | `GridBadge` | `src/components/indicators/badge.rs` | `div()` monospace pill/cell (`into_flush_cell` helper) |
| | `GridStatusDot` | `src/components/indicators/status_dot.rs` | `div()` square/round dot + optional `label` & `tooltip` |
| | `GridProgressTrack` | `src/components/indicators/progress_track.rs` | `div()` recessed `track_bg` container (`ParentElement`) |
| | `GridSelectionBar` | `src/components/indicators/selection_bar.rs` | `3px` vertical accent bar |
| | `AlertBanner` | `src/components/indicators/alert_banner.rs` | `div()` strip with `Icon`, truncated text, trailing `GridCellButton` actions |
| **Navigation** (`components-navigation`) | `GridNavRow` | `src/components/navigation/nav_row.rs` | `div()`, `Role::Button`, `GridSelectionBar`-style bar, `Icon`, optional count cell |
| | `GridDropdownSurface` | `src/components/navigation/dropdown_surface.rs` | `div()` with `popover_bg`, `1px` border, `shadow_md()` |
| | `GridCheckOptionRow` | `src/components/navigation/check_option_row.rs` | `div()`, `Role::CheckBox`, checkmark `Icon`, trailing slot |
| **Forms** (`components-forms`) | `GridInputBox` | `src/components/forms/input_box.rs` | Wraps `gpui_kit::component::input::Input` (`disabled`, `invalid`, `framed`) |
| | `GridCompactInputRow` | `src/components/forms/compact_input_row.rs` | `LABEL \| GridInputBox \| TRAILING` + `error_message` row |
| **Layout** (`components-layout`) | `BrandPlate` | `src/components/layout/brand_plate.rs` | `svg()` brand mark + wordmark + subtitle |
| | `GridSectionHeader` | `src/components/layout/section_header.rs` | `28px` header bar + optional flush `GridBadge` |
| | `GridKvRow` | `src/components/layout/kv_row.rs` | Two-column `LABEL \| VALUE` grid row |
| | `SplitSash` | `src/components/layout/split_sash.rs` | `Role::Splitter`, drag mouse-down, double-click reset, arrow/Home keys, `deferred` readout pill |
| **Overlays** (`components-overlays`) | `ModalBackdrop` | `src/components/overlays/modal_backdrop.rs` | `Role::Dialog`, `occlude()`, `Escape` close, `FocusTrapElement`, `with_animation` |
| | `ModalPlate` | `src/components/overlays/modal_plate.rs` | `overflow_y_scroll()` body + flush footer slot |
| | `GridModalFooter` | `src/components/overlays/modal_footer.rs` | `34px` right-aligned action strip |
| **Shared** (`components::shared`) | Tones & Helpers | `src/components/shared/tones.rs`, `helpers.rs` | `GridTone`, `CellBorder`, `BadgeTone`, `NavRowTone`, `AlertTone`, handler aliases, internal `focus` helpers |

### 1.3 Design System, Motion, Platform, & Quality Tooling Baseline

- **Tokens (`src/tokens/mod.rs`, `src/tokens/style.rs`, `DESIGN.md`):**
  - `SpacingScale`: `xs=4px`, `sm=8px`, `md=12px`, `lg=16px`, `xl=20px` (`DesignTokens::COMPACT`: `2/6/10/12/16px`).
  - `TypeScale`: `display=18px`, `heading=15px`, `row_primary=13.5px`, `body=12px`, `micro=11px`, `header=10.5px`.
  - `RadiusScale`: `badge=0px`, `control=0px`, `modal=0px`.
  - `ChromeMetrics`: `section_header_height=28px`, `modal_footer_height=34px`, `indicator_bar_width=3px` (`COMPACT`: `24/30/3px`).
  - `MotionMetrics`: `detent_flash_ms=240.0`.
  - `ThemeTypography` (`src/theme/mod.rs`): `sans_font` (`".SystemUIFont"`), `mono_font` (`None` -> probed by `gpui-kit`), `ui_scale` (`1.0`).
  - **Automated spec-to-code drift test:** `tokens::tests::design_md_frontmatter_matches_rust_tokens_and_palette` parses `DESIGN.md` YAML frontmatter against Rust constants (27 colors, 6 typography sizes, 3 radii, 5 spacings, 3 chrome metrics, 1 motion metric).
- **Palettes (`src/palette/`):**
  - `ThemePalette` defines 27 `RgbaHex` semantic color roles across chrome, surface, controls/overlays, and semantic/accent (`accent`, `info`, `success`, `danger`, `focus_ring`).
  - 5 built-in opaque themes (`dark.rs`, `light.rs`), 3 Windows 11 Mica presets (`mica-system`, `MICA_DARK`, `MICA_LIGHT`) + 2 calibrated opaque fallbacks (`MICA_DARK_FALLBACK`, `MICA_LIGHT_FALLBACK` in `mica.rs`), and 5 `ACCENT_PRESETS` (`accents.rs`) with const luminance-darkening in `ThemePalette::with_accent` (`color.rs`).
  - `ThemeCatalog` (`catalog.rs`) supports host-supplied palettes, presets, and accents.
  - Automated WCAG 2.1 contrast and Variant C Mica alpha-calibration tests (`src/palette/presets/mod.rs`).
- **Motion (`src/motion/`):** `InterpolatedScalar` (exponential smoothing), `DecayPulse` (cubic ease-out), and `PanelMotion` (named tracks + scroll smoothing + detent flash).
- **Platform (`src/platform/`):** Windows 11 build >= `22621` Mica support (`DWMWA_SYSTEMBACKDROP_TYPE`, `DWMWA_USE_IMMERSIVE_DARK_MODE`), High Contrast (`SPI_GETHIGHCONTRAST`) and Transparency (`EnableTransparency`) checks, `MicaPreferenceHandle` background Win32 message window (`WM_SETTINGCHANGE`, `WM_THEMECHANGED`, `WM_SYSCOLORCHANGE`), and multi-window `observe_window_backdrop_sync`. Non-Windows / `--no-default-features` builds compile clean no-op stubs (`stub.rs`).
- **Assets (`src/assets.rs`):** `CompositeAssetSource` layers static `&'static [(&'static str, &'static [u8])]` over `gpui_kit::assets::AllAssets`.
- **Quality Gates & Tooling:**
  - `#![deny(missing_docs)]` in `src/lib.rs`.
  - `xtask/src/main.rs`: `cargo xtask new-element` scaffolding and `cargo xtask check-size` (300-line default budget; 500-line allowlist for `src/platform/win32.rs`).
  - `.github/workflows/ci.yml`: 3-OS CI (`windows-latest`, `ubuntu-latest`, `macos-latest`) running `cargo fmt --check`, `cargo test`, `cargo test --no-default-features`, `cargo test --features test-support`, `cargo check --examples --features inspector`, `cargo clippy --all-targets -- -D warnings`, and `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`.
  - **Baseline verification observed during this investigation:** `cargo test --features test-support` passed **35/35** unit & GPUI tests (`0` doc-tests), and `cargo xtask check-size` passed across **69** Rust source files.

---

## 2. Design System Foundations Required for Production

### 2.1 Semantic Token Architecture

- **Primary Standards:** The **W3C Design Tokens Community Group (DTCG) Technical Reports 2025.10** (`https://www.designtokens.org/TR/2025.10/`) standardize `$value`, `$type`, `$description`, token aliasing (`{color.base.amber}`), and modular Format + Resolver specifications across design and engineering tools. **Microsoft Fluent 2** (`https://fluent2.microsoft.design/`) and **GitHub Primer** (`https://primer.style/`) structure tokens into three tiers: *reference/global* -> *semantic/alias* -> *component*. Similarly, `gpui_base::theme_tokens` defines `SemanticThemeTokens` (`ColorTokens`, `RadiusTokens`, `SpacingTokens`, `TypographyTokens`, `ShadowTokens`) with `serde` + `schemars::JsonSchema`.
- **Current Gaps in `chronophoto-ui`:**
  1. **Missing semantic color roles:** `ThemePalette` (`src/palette/types.rs`) has `info`, `success`, `danger`, and `accent`, but lacks **`warning`** (separate from `accent` when accent is overridden to blue/cyan), **`disabled_bg` / `disabled_fg` / `disabled_border`** (components currently rely on `.opacity(0.55)`/`0.6`, which can drop disabled contrast unpredictably or look muddy over Mica), **hover/active tokens for `chrome_elevated`** (currently `GridTone::Chrome` reuses `accent` on hover instead of subtle chrome hover), **strong vs. hairline border tokens**, **`shadow_color` / `elevation` tokens**, and **data-visualization / telemetry palette scales** (categorical + sequential hues).
  2. **SemVer fragility:** `ThemePalette`, `DesignTokens`, `SpacingScale`, `TypeScale`, `RadiusScale`, `ChromeMetrics`, and `MotionMetrics` lack `#[non_exhaustive]` (compare `gpui_base::theme_tokens`, which marks all token structs `#[non_exhaustive]`). Adding a single token field today is a breaking SemVer change.
  3. **No DTCG / JSON interoperability:** `DESIGN.md` has custom YAML frontmatter validated by `src/tokens/mod.rs`, but `chronophoto-ui` cannot serialize/deserialize themes (`serde`) or emit/consume DTCG 2025.10 JSON for design-tool sync or user-authored theme files.

### 2.2 Typography, Font Fallbacks, CJK/Emoji, & Scaling

- **Primary Findings:**
  - In `gpui-component-0.10.0/src/theme/mono_font.rs`, GPUI is documented to **panic on the first line laid out in a missing font family**, and `Font::fallbacks` is a glyph-level cascade consulted only *after* the primary family loads. `gpui-component` mitigates this with `system_font::resolve_default_font` and `mono_font::resolve_default_mono_font` (probing `Monaco`/`Courier New` on macOS, `Cascadia Mono`/`Courier New` on Windows, `Noto Sans Mono`/`Liberation Mono`/`Ubuntu Mono` on Linux).
  - `gpui-pre-windows-0.3.12/src/direct_write.rs` (`generate_font_fallbacks`) supports `FontFallbacks` on text styles for mixed-script/CJK/emoji runs.
  - **WCAG 2.2 SC 1.4.4 (Resize Text, Level AA)** (`https://www.w3.org/TR/WCAG22/#resize-text`) requires text to scale up to **200%** without loss of content or functionality, and **SC 1.4.10 (Reflow, Level AA)** requires content to reflow without horizontal/vertical loss.
- **Current Gaps in `chronophoto-ui`:**
  1. **`TypeScale` omits line-height, weight, and tracking:** `DESIGN.md` specifies `lineHeight: 1.33` / `1.27`, `fontWeight`, and `header.letterSpacing: "0.02em"`, but `TypeScale` (`src/tokens/style.rs`) stores only `Pixels` sizes. `GridSectionHeader` (`src/components/layout/section_header.rs`) never applies `0.02em` letter spacing, and `GridBadge` (`src/components/indicators/badge.rs`) hardcodes `relative(1.27)`. Compare `gpui_base::TextStyleToken { size, line_height, weight }`.
  2. **No `FontFallbacks` or `FontFeatures` (tabular numerals) API:** `ThemeTypography` (`src/theme/mod.rs`) holds only `sans_font`, `mono_font`, and `ui_scale`. Mixed Latin + CJK + emoji telemetry or proportional UI numbers (`tnum` OpenType feature) cannot be configured centrally.
  3. **Partial scaling (`ui_scale` vs. `window.rem_size()`):** `ThemeTypography::scale()` scales explicit `Pixels`, while GPUI `rems()`/`text_sm()`/spacing utilities like `p_3()`/`gap_2()` depend on `window.rem_size()`. In `examples/gallery/state.rs`, `ui_scale` is clamped to `0.90..=1.25`, below WCAG 1.4.4's 200% expectation, and fixed `px(44.0)` count cells (`GridNavRow`) or `px(68.0)`/`px(140.0)` label columns (`GridCompactInputRow`, `GridKvRow`) do not scale with `ui_scale`.

### 2.3 Color, Contrast, & Forced-Colors / High Contrast Mode

- **Primary Standards:**
  - **WCAG 2.2 SC 1.4.3 (Contrast Minimum, Level AA):** `>= 4.5:1` for normal text, `>= 3.0:1` for large text (`>= 18pt` / `24px` or `>= 14pt` / `18.67px` bold).
  - **WCAG 2.2 SC 1.4.11 (Non-text Contrast, Level AA):** `>= 3.0:1` for UI component boundaries/states and graphical objects.
  - **Microsoft Windows Contrast Themes (`https://learn.microsoft.com/en-us/windows/apps/design/accessibility/high-contrast-themes`):** When Windows High Contrast (`SPI_GETHIGHCONTRAST`) is active, DWM suppresses Mica/Acrylic and apps must map surfaces, text, borders, and selections to high-contrast system colors rather than custom muted/translucent washes.
- **Current Gaps in `chronophoto-ui`:**
  1. **Muted text contrast gate is 3.0:1 instead of 4.5:1:** `src/palette/presets/mod.rs:109-110` tests `chrome_muted/chrome_bg` and `surface_muted/surface_bg` against `3.0` rather than `4.5`, even though `chrome_muted` and `surface_muted` render `10.5px`–`12px` text (`GridSectionHeader`, `GridKvRow`, `GridNavRow`, `GridCheckOptionRow`). Checking `CHRONOPHOTOGRAPHIC` (`#9B968D` on `#1E1D1A`) or `ARCHIVAL_PAPER` (`#666056` on `#F7F5F0`) shows `chrome_muted`/`surface_muted` can satisfy `>= 4.5:1` or sit near the edge depending on surface (`surface_header_bg`, `chrome_elevated`), which is currently untested.
  2. **Translucent Mica contrast is untested over worst-case wallpapers:** `wcag_contrast_passes_for_all_opaque_themes_and_fallbacks` skips `MICA_DARK` and `MICA_LIGHT` (`src/palette/presets/mod.rs:141-154`). Production requires compositing translucent Mica plates over worst-case bright/dark wallpaper extremes (`#FFFFFF` / `#000000` or Microsoft's Mica tint bounds) to prove text remains `>= 4.5:1`.
  3. **No Windows High Contrast theme synthesis:** `win32.rs` detects `HCF_HIGHCONTRASTON` only to disable Mica (`MicaFallbackReason::HighContrastActive`), falling back to `MICA_DARK_FALLBACK` / `MICA_LIGHT_FALLBACK` instead of reading Windows system colors (`GetSysColor` / WinRT `UISettings` / Contrast themes) or providing dedicated WCAG AAA (>= 7:1) High Contrast palettes (`forced-colors`).
  4. **Disabled & translucent hover states:** `AlertTone` (`14%`/`18%` alpha), `GridTone::SurfaceSubtle` (`45%` alpha), and `.opacity(0.55)` disabled states lack systematic contrast assertions against every base palette.

### 2.4 Elevation, Layering, Z-Index, & Top-Layer Management

- **Primary Standards:** Open UI Popover (`https://open-ui.org/components/popover.research.explainer/`) defines a **top layer** above normal layout stacking with light-dismiss and collision handling. `gpui_base::positioner::Positioner` and `gpui_base::popup::Popup` (`POPUP_PRIORITY = 100`) implement viewport measurement, side flipping, alignment, and `deferred()` rendering.
- **Current Gaps in `chronophoto-ui`:**
  - `GridDropdownSurface` (`src/components/navigation/dropdown_surface.rs`) is only a static `div()` with `shadow_md()` — it has no anchoring, no `deferred()` priority, no viewport-edge flipping/clamping, and no light-dismiss (`on_mouse_down_out`).
  - `SplitSash` uses `deferred(pill).with_priority(10)` (`split_sash.rs:266`), while `ModalBackdrop` relies on DOM-order `.absolute().inset_0()` rather than a centralized z-index/layering policy (`Base` < `StickyHeader` < `Drawer` < `Modal = 50` < `Popover/Menu = 100` < `Tooltip = 150` < `Toast = 200`). Without a shared layer contract, popovers or tooltips opened inside modals can render behind the modal scrim.

### 2.5 Density, Sizing, & Hit-Target Geometry

- **Primary Standards:** **WCAG 2.2 SC 2.5.8 (Target Size Minimum, Level AA)** (`https://www.w3.org/TR/WCAG22/#target-size-minimum`) mandates `>= 24 × 24` CSS px for pointer targets (or a 24px non-intersecting spacing circle).
- **Current Gaps in `chronophoto-ui`:**
  - `SplitSash` (`split_sash.rs:225,231`) has a `7px` hit strip (acceptable visually as a hairline divider, but production UX benefits from a wider transparent hit slop or keyboard-resize discoverability, and adjacent controls must respect 24px target clearance).
  - `DesignTokens::COMPACT` shrinks `section_header_height` to `24px` (`px(24.0)`), leaving zero margin for error if buttons/inputs inside headers are shorter or stacked vertically without gaps.
  - Components lack a uniform `Size` enum (`Sm` / `Md` / `Lg` or `Compact` / `Standard` / `Comfortable`)—for instance `GridBoxedButton` defaults to `section_header_height` (`28px`), `GridInputBox` adds `+ px(2.0)` (`30px`), `AlertBanner` hardcodes `px(32.0)`, and `GridNavRow` uses `modal_footer_height` (`34px`).

### 2.6 Motion & `prefers-reduced-motion`

- **Primary Standards:** **WCAG 2.2 SC 2.3.3 (Animation from Interactions, Level AAA)** (`https://www.w3.org/TR/WCAG22/#animation-from-interactions`) requires disabling non-essential motion triggered by user interaction. `gpui-pre` exposes `App::reduce_motion() -> bool`, and `gpui_base::reduce_motion` queries OS preferences (`NSWorkspace.accessibilityDisplayShouldReduceMotion` on macOS, `SPI_GETCLIENTAREAANIMATION` on Windows, `org.freedesktop.appearance` `reduced-motion` D-Bus portal on Linux).
- **Current Gaps in `chronophoto-ui`:**
  - `PanelMotion`, `InterpolatedScalar`, and `DecayPulse` (`src/motion/`) **never check `cx.reduce_motion()`**. When reduced motion is enabled, `animate_sidebar`, `animate_inspector`, `animate_table_scroll`, and `DecayPulse` should snap immediately (or substitute subtle non-spatial state changes) rather than animating.
  - `examples/gallery/main.rs` drives animations with a manual `16ms` background timer loop instead of `window.request_animation_frame` or `gpui_base::motion::{Transition, Spring, Presence}`, which automatically honor `cx.reduce_motion()` and `ReducedMotion::Finish`.

### 2.7 Iconography, Assets, RTL / i18n, & Responsive Primitives

- **Iconography (`src/assets.rs`):** `CompositeAssetSource` only accepts `&'static [(&'static str, &'static [u8])]` compiled into the binary; it lacks dynamic/lazy filesystem loaders, optical icon size tokens (`xs=12`, `sm=14`, `md=16`, `lg=20`), and automatic RTL mirroring for directional icons (arrows, chevrons, undo/redo, sidebar toggle).
- **RTL & Localization:** `chronophoto-ui` hardcodes physical `pl`, `pr`, `border_l_1`, `border_r_1`, `justify_end`, and `flex()` horizontal ordering across `GridNavRow`, `GridKvRow`, `GridCompactInputRow`, `GridSectionHeader`, `GridBadge::into_flush_cell`, `BrandPlate`, and `GridModalFooter`. Adopting `gpui_base::layout_direction::{LayoutDirection, LogicalStyledExt}` (`ps`, `pe`, `border_s`, `border_e`, `flex_row_dir`, `justify_flex_end`, `text_start`) and mirroring `SplitSash` left/right step deltas in RTL is required for global desktop readiness. Library-owned strings (`MicaFallbackReason::status_note()` in `src/platform/probe.rs`, default aria labels) also lack an i18n hook (compare `gpui-component`'s `rust_i18n` integration).
- **Responsive / Container Primitives:** No responsive layout primitives exist for collapsing `GridNavRow` rails to icon-only mode at narrow widths, wrapping toolbars into overflow menus, or adapting `GridKvRow` (`140px` fixed label column) when placed inside narrow inspector drawers.

---

## 3. Accessibility (A11y), Focus, & Keyboard Interaction Primitives

GPUI (`gpui-pre-0.3.12/src/_accessibility.rs`) integrates with **AccessKit** (`https://accesskit.dev/`), translating elements that have both a stable `ElementId` (`GlobalElementId`) and a non-`None` `Role` (`accesskit::Role`) into platform accessibility trees (Windows UIA via `UiaReturnRawElementProvider`, macOS NSAccessibility, Linux AT-SPI).

### 3.1 Focus Ring, Focus-Visible, Focus-Trap, & Focus Restoration

- **What works today:** `src/components/shared/helpers.rs` (`is_keyboard_focused`) uses `window.last_input_was_keyboard()` to implement `:focus-visible` semantics so pointer clicks do not flash focus rings, and `focus_ring_overlay` draws an inset `1px` ring with zero layout shift (verified in `components::gpui_tests::focus_ring_causes_zero_layout_shift_on_cells_and_neighbors`).
- **Production Gaps:**
  1. **Focus Indicator Prominence (WCAG 2.2 SC 2.4.13 & SC 1.4.11):** A `1px` inset ring (`border_1().inset(px(1.0))`) is below WCAG 2.2 SC 2.4.13's `2px` perimeter area recommendation and can blend into dark `1px` borders (`chrome_border`). Production should offer a `2px` high-contrast ring (or dual-ring outer/inner offset) configurable via `DesignTokens`.
  2. **Modal Focus Restoration & Initial Focus (WAI-ARIA APG Dialog Modal Pattern, `https://www.w3.org/WAI/ARIA/apg/patterns/dialogmodal/`):** `ModalBackdrop` traps `Tab` via `FocusTrapElement` and closes on `Escape`, **but does not save the previously focused `FocusHandle` on open or restore focus on close**. Furthermore, calling `focus_handle.focus(window, cx)` on the backdrop itself leaves initial focus on the outer container instead of the first focusable control or explicit `initial_focus` target.
  3. **Focus Not Obscured (WCAG 2.2 SC 2.4.11, Level AA):** Scrollable containers (`ModalPlate`, future `VirtualList`/`DataTable`) with sticky headers/footers must ensure `scroll_to_item` / `scroll_to` accounts for sticky bar insets so focused items are never hidden behind sticky chrome.

### 3.2 Roving Tabindex & Composite Widget Navigation

- **Primary Standard:** WAI-ARIA APG specifies that composite widgets—**Tabs**, **RadioGroup**, **Menu / Menubar**, **Toolbar**, **Tree**, **Listbox**, and **Grid**—occupy a **single `Tab` stop** using either **roving `tabindex`** (`tab_stop(true)` on the active item, `tab_stop(false)` on siblings, with `Arrow`/`Home`/`End` navigation) or `aria_active_descendant`.
- **Current Gap:** `GridNavRow` and `GridCheckOptionRow` both default `tab_stop: true`. Rendering 20 nav rows or 30 dropdown options forces 20–30 `Tab` presses. `chronophoto-ui` needs a `RovingFocusGroup` / `FocusList` helper (mirroring `gpui_base::tabs::sync_tab_stops`) supporting `Vertical`, `Horizontal`, and `Grid` axes, wrap-around, disabled-item skipping, and typeahead search.

### 3.3 ARIA / Semantic Roles & AccessKit Gaps

Inspection of `gpui-pre-0.3.12/src/elements/div.rs` (`lines 1370–1560`) and `gpui-base-0.10.0/src/a11y_disabled.rs` reveals critical platform constraints:

| Component / Pattern | Current `chronophoto-ui` A11y State | Missing Production AccessKit / WAI-ARIA Semantics |
| :--- | :--- | :--- |
| **Disabled controls** (`GridCellButton`, `GridBoxedButton`, `GridNavRow`, `GridCheckOptionRow`, `GridInputBox`) | Visual `.opacity(0.55)` and `.tab_stop(false)` only | GPUI `div()` has **no `.aria_disabled()` method** (`gpui-base/src/a11y_disabled.rs`). `chronophoto-ui` must adopt `A11yDisabledExt` (`node.set_disabled()`) so screen readers announce "dimmed/unavailable" instead of active controls. |
| `GridCheckOptionRow` | `Role::CheckBox`, `aria_label` | Missing `.aria_toggled(if selected { Toggled::True } else { Toggled::False })` (or `Role::MenuItemCheckBox` when inside a menu). |
| `GridNavRow` | `Role::Button`, `aria_label` | Missing `.aria_selected(self.selected)` and configurable role (`Role::Tab`, `Role::ListBoxOption`, `Role::Button` / `aria-current` analog). |
| `SplitSash` | `Role::Splitter` | Missing `.aria_label(...)`, `.aria_orientation(...)`, `.aria_numeric_value(...)`, `.aria_min_numeric_value(...)`, `.aria_max_numeric_value(...)`, and `on_a11y_action(Action::Increment/Decrement)`. |
| `GridProgressTrack` | None (plain `div()`) | Missing `Role::ProgressIndicator`, `.aria_label(...)`, `.aria_numeric_value(...)`, `.aria_min_numeric_value(0.0)`, `.aria_max_numeric_value(...)`. |
| `AlertBanner` | None (plain `div()`) | Missing `Role::Alert` (danger) / `Role::Status` (success/info) and live-region announcement (`accesskit::Live`). |
| `GridSectionHeader` | None (plain `div()`) | Missing `Role::Heading` + `.aria_level(n)` so screen-reader heading navigation (`H` / rotor) works. |
| `GridCompactInputRow` | Delegates to `Input` | `error_message` and `label` are separate `div`s not wired to `Input`'s accessibility label/description (`aria_label`, `aria_description`). |
| `ModalBackdrop` | `Role::Dialog`, `aria_label` | Missing `node.set_modal()` (requires `Element::write_a11y_info` wrapper) and `aria_description`. |

### 3.4 Live Regions & Screen Reader Announcements (WCAG 2.2 SC 4.1.3)

- **Primary Finding:** `StatefulInteractiveElement` in `gpui-pre-0.3.12` exposes 21 `aria_*` setters (`div.rs:1379-1540`) **but does not expose `aria_live`** (`accesskit::Node::set_live(accesskit::Live)`).
- **Required Primitive:** `chronophoto-ui` needs a lightweight `LiveRegion` / `A11yLiveExt` element wrapper implementing `Element::write_a11y_info` to call `node.set_live(Live::Polite | Live::Assertive)` (matching `A11yDisabled`), paired with an app-level `Announcer` global for status updates (e.g., export completed, filter match count changed, validation failed, Mica fallback triggered) without stealing keyboard focus (WCAG 4.1.3).

### 3.5 Keyboard Shortcuts & Keymaps

- `SplitSash` and `ModalBackdrop` currently inspect raw `KeyDownEvent` strings (`"escape"`, `"left"`, `"home"`).
- Production GPUI apps use `gpui_kit::actions!`, `cx.bind_keys(...)`, `.key_context(...)`, and `.on_action(...)` so downstream applications can rebind shortcuts, surface them in a Command Palette, display them in `Kbd` badges, and report them via `.aria_keyshortcuts(...)`.

---

## 4. Core Component & Element Taxonomy Needed for Production

The table below maps `chronophoto-ui`'s existing 6 categories plus 3 missing categories (`menus`, `data`, `feedback`) against WAI-ARIA APG patterns, `gpui-kit` (`gpui-base` / `gpui-component`) capabilities, and concrete `chronophoto-ui` requirements.

### 4.1 Existing Categories — Gap Matrix

| Category | Element / Component | In `chronophoto-ui`? | Provided by `gpui-kit`? | Required Work for Production `chronophoto-ui` |
| :--- | :--- | :--- | :--- | :--- |
| **`actions`** | `GridCellButton` / `GridBoxedButton` | **Yes** | `base::Button`, `component::button` | Add `loading` state, `active`/`pressed` (`aria_toggled`) toggle mode, `A11yDisabledExt`, `Size` variants, `Kbd` shortcut slot, `Styled` forwarding. |
| | `IconButton` | Partial (`GridCellButton` without label) | `component::button` | Dedicated square icon-only button enforcing `>= 24×24px` target size (SC 2.5.8) & mandatory `accessibility_label`. |
| | `ToggleButton` / `SegmentedControl` | **No** | `base::{Toggle, ToggleGroup}`, `component::button::ButtonGroup` | Build `GridToggleButton` & `GridSegmentedBar` (flush `1px`-divided cells, roving arrow keys, `Role::RadioGroup` or `Role::Group` + `aria_toggled`). |
| | `SplitButton` / `MenuButton` | **No** | `component::button::DropdownButton` | Primary cell + `1px`-divided chevron trigger opening anchored `GridDropdownSurface`. |
| | `Link` | **No** | `base::Link`, `component::link` | Inline/action link with keyboard focus ring, `Role::Link`, external-link indicator. |
| **`indicators`** | `GridBadge` | **Yes** | `component::badge`, `component::tag` | Add `Size`, icon slot, and optional dismissible `Tag` variant (`GridTag` with `Backspace`/`Delete` or `×` cell). |
| | `GridStatusDot` | **Yes** | — | Add optional subtle pulse-dot state respecting `cx.reduce_motion()`, plus semantic `Role::Status` option. |
| | `GridProgressTrack` | **Yes** | `base::Progress`, `component::progress` | Add `GridProgressBar` value fill + indeterminate animated bar (`reduce_motion`-aware) + `Role::ProgressIndicator` & `aria_numeric_value`. |
| | `GridSelectionBar` | **Yes** | — | Complete as primitive; optionally support horizontal top/bottom tab indicator mode. |
| | `AlertBanner` | **Yes** | `component::alert` | Add `AlertTone::Info` & `Warning`, optional dismiss button, `Role::Alert`/`Role::Status` + `LiveRegion` support. |
| | `Spinner` | **No** | `component::spinner` | Deterministic/stepped frame or vector spinner honoring `cx.reduce_motion()` (static indicator fallback) and `Role::ProgressIndicator`. |
| | `Kbd` | **No** | `component::kbd` | Sharp `0px` monospace keycap badge (`Ctrl`, `⇧`, `⌘`) for shortcut hints in menus, buttons, and command palettes. |
| | `Tooltip` | Wrapped (`gpui_kit::component::tooltip::Tooltip`) | `base::{Tooltip, TooltipOverlay}`, `component::tooltip` | Chrono-styled `GridTooltip` (`popover_bg`, `1px` border, `0px` radius, `Kbd` hint slot, `Role::Tooltip`, `Escape` dismiss). |
| | `Avatar` | **No** | `base::Avatar`, `component::avatar` | Sharp/square user or workspace emblem with initials fallback (lower priority for instrument UIs, useful for collaborative apps). |
| **`navigation`** | `GridNavRow` | **Yes** | `component::sidebar` | Add `A11yDisabledExt`, `aria_selected`, `Role` configurability, collapsible/nested indentation, RTL `LogicalStyledExt`. |
| | `GridDropdownSurface` | **Yes** (container only) | `base::{Popup, Positioner}`, `component::popover` | Upgrade or pair with anchored `Popover` host: viewport clamping, collision flipping, `POPUP_PRIORITY`, light-dismiss. |
| | `GridCheckOptionRow` | **Yes** | `component::menu` | Add `aria_toggled`, `A11yDisabledExt`, single-select radio variant (`GridOptionRow`), and `RovingFocusGroup` arrow-key traversal. |
| | `Tabs` (`TabList` / `Tab` / `TabPanel`) | **No** | `base::Tabs` (roving tabindex!), `component::tab` | Build `GridTabs` wrapping `gpui_base::Tabs` with `0px` construction-grid cells, `GridSelectionBar` underline/side bar, closable/scrollable tabs. |
| | `Breadcrumb` | **No** | `component::breadcrumb` | Monospace path trail (`/` or `>` separators) with overflow truncation menu (`Role::Navigation`). |
| | `Accordion` / `Collapsible` | **No** | `base::{Accordion, Collapsible}`, `component::{accordion, collapsible}` | Sharp `1px` collapsible section headers (`GridSectionHeader` + chevron + `aria_expanded`) for dense inspectors. |
| | `Pagination` | **No** | `base::Pagination`, `component::pagination` | Compact `1px` cell strip (`PREV | 1..N | NEXT`) for non-virtualized paged datasets. |
| **`forms`** | `GridInputBox` / `GridCompactInputRow` | **Yes** | `base::Input`, `component::input` | Add focus-ring state on outer frame, `aria_label`/`aria_description` link to `error_message`, clearable/password/prefix-unit suffix slots. |
| | `FormField` | **No** | `component::form` | Unified wrapper: label, required/optional mark, control slot, helper hint, inline validation error (`danger`). |
| | `Checkbox` | **No** (only `GridCheckOptionRow`) | `base::Checkbox`, `component::checkbox` | Standalone `0px` square checkbox with checked, unchecked, and **indeterminate** (`mixed`) states + label. |
| | `Radio` / `RadioGroup` | **No** | `base::{Radio, RadioGroup}`, `component::radio` | `Role::RadioGroup` + `Role::Radio` with roving arrow-key navigation. |
| | `Switch` | **No** | `base::Switch`, `component::switch` | Sharp rectangular toggle switch (`Role::Switch`, `aria_toggled`) with `ON`/`OFF` state contrast. |
| | `Slider` | **No** | `base::Slider`, `component::slider` | Single & range thumb slider (`Role::Slider`, keyboard `Arrow`/`PageUp`/`Home`/`End`, precision scrub, readout pill) — vital for exposure/interval UIs. |
| | `NumberInput` | **No** | `base::NumberInput`, `component::input` | Numeric field with `−`/`+` cell steppers, unit suffix (`ms`, `px`, `EV`), drag-scrubbing, min/max clamping. |
| | `Select` | **No** | `base::Select`, `component::select` | Trigger cell + anchored `GridDropdownSurface` + typeahead + keyboard selection (`Role::ComboBox` + `Role::ListBox`). |
| | `Combobox` | **No** | `base::Combobox`, `component::combobox` | Filterable/async searchable dropdown with empty-state & multi-select `Tag` support. |
| | `Textarea` | **No** | `base::Textarea`, `component::input` | Multi-line framed monospace/sans editor (`GridTextarea`) with line count / resize / validation state. |
| | `Calendar` / `DatePicker` / `TimeField` | **No** | `base::{Calendar, DatePicker, TimeField}`, `component::time` | Segmented timestamp/date input & grid calendar for chronophotographic logs, intervals, and scheduling. |
| **`layout`** | `BrandPlate` / `GridSectionHeader` / `GridKvRow` / `SplitSash` | **Yes** | `base::ResizablePanelGroup` | Add RTL `LogicalStyledExt`, `Heading` role on `GridSectionHeader`, full `aria_*` numeric range on `SplitSash`, expanded sash hit slop. |
| | `ResizablePaneGroup` | **No** (manual drag only) | `base::ResizablePanelGroup`, `component::resizable` | Stateful multi-pane split container integrating `SplitSash`, `PanelMotion`, min/max constraints, and layout persistence. |
| | `ScrollArea` / `Scrollbar` | **No** (raw `.overflow_y_scroll()`) | `base::{Scrollbar, ScrollBounce}`, `component::scroll` | Chrono-styled `0px` scrollbar overlay wrapping `gpui_base::Scrollbar` with auto-hide/hover/always modes. |
| | `Divider` / `Separator` | **No** | `component::separator` | Horizontal/vertical `1px` `surface_border` / `chrome_border` hairline with optional centered label. |
| | `Card` / `GroupBox` | **No** | `component::group_box` | Framed `1px` container combining optional `GridSectionHeader` + padded body + optional footer. |
| | `EmptyState` | **No** | `component::empty` | Standardized zero-data / zero-search-results plate with icon, headline, explanation, and `GridBoxedButton` CTA. |
| | `Toolbar` & `StatusBar` | **No** | `base::Toolbar`, `component::{toolbar, status_bar}` | Roving-tabindex `Role::Toolbar` strip & bottom `24px`/`28px` status rail (`GridBadge` + `GridStatusDot` + telemetry readouts). |
| | `WindowTitleBar` | **No** (gallery uses `gpui_kit::component::TitleBar`) | `component::title_bar`, `component::window_border` | Chronophoto-native titlebar (`BrandPlate` + drag region + Windows caption controls + Mica `0%` transparent fill). |
| **`overlays`** | `ModalBackdrop` / `ModalPlate` / `GridModalFooter` | **Yes** | `base::{Dialog, AlertDialog}`, `component::dialog` | Add focus restoration on close, initial-focus targeting, `node.set_modal()`, and `aria_description`. |
| | `AlertDialog` | **No** | `base::AlertDialog` | Destructive confirmation specialization (`Role::AlertDialog`, explicit Cancel default focus, `Danger` primary CTA). |
| | `Popover` | **No** | `base::Popover`, `component::popover` | Stateful/controlled anchored overlay using `base::Popup` + `Positioner` + `FocusTrap` option + light-dismiss. |
| | `Sheet` / `Drawer` | **No** | `base::Sheet`, `component::sheet` | Edge-docked slide-over panel (Left/Right/Top/Bottom) with `PanelMotion` + `reduce_motion` support & focus trap. |

### 4.2 Missing Component Categories Required for Production

| Proposed Category (`feature`) | Components Needed | Provided by `gpui-kit`? | Why Essential for Production Desktop Apps |
| :--- | :--- | :--- | :--- |
| **`menus`** (`components-menus`) | `ContextMenu`, `DropdownMenu`, `AppMenuBar`, `CommandPalette` | `component::menu`, `component::native_menu`, `component::command` | Desktop apps require right-click context menus (`ContextMenuExt`), nested submenus with `Arrow` navigation, keyboard shortcut labels (`Kbd`), and a `Ctrl+K` / `Cmd+K` fuzzy `CommandPalette` (`Role::ComboBox` + virtualized results). |
| **`data`** (`components-data`) | `VirtualList`, `DataTable`, `Tree` / `TreeGrid`, `DescriptionList`, `IntervalTimeline` / `Sparkline` | `base::{VirtualList, Table, Tree}`, `component::{list, table, tree, description_list, chart, plot}` | `DESIGN.md` explicitly targets *"dense tabular and telemetry interfaces"*, yet `chronophoto-ui` currently ships zero virtualized list/table/tree components. `gpui-component`'s `DataTable` + `gpui_base::VirtualList` / `Tree` provide the virtualized engine; `chronophoto-ui` must provide the `0px` construction-grid visual skin, sticky `28px` headers, row selection bar, and keyboard cell/row navigation. |
| **`feedback`** (`components-feedback`) | `Toast` / `ToastStack`, `Skeleton`, `Shimmer`, `DiagnosticView` | `base::{ToastManager, ToastStack}`, `component::{notification, skeleton, shimmer}` | Non-blocking transient notifications (`ToastManager` + `LiveRegion`), structured loading placeholders (`Skeleton` respecting `reduce_motion`), and recoverable error-boundary panels. |

---

## 5. API Ergonomics, Architecture, & Quality Gates

### 5.1 Builder Conventions, Trait Uniformity, & Layout Forwarding

Inspecting `src/components/` reveals ergonomic inconsistencies that compound as the catalog grows:
1. **Inconsistent `ElementId` ownership:** Interactive elements (`GridCellButton`, `GridNavRow`, `GridCheckOptionRow`, `SplitSash`, `GridDropdownSurface`) take `id: impl Into<ElementId>` in `::new()`, whereas `AlertBanner` hardcodes `"alert-banner"` (requiring `.id(...)` override if two banners appear on screen) and `GridBadge`, `GridSectionHeader`, `GridKvRow`, `ModalPlate`, `GridModalFooter` accept no `ElementId` at all (preventing `accessibility_id`, tooltips, or `gpui_kit::test::find(id)` queries). **Standard:** Accept `id` on all interactive/semantic components, or derive/require it cleanly where stateful/testable.
2. **Missing `Styled` & Trait Implementations:** Downstream callers cannot apply `.w(...)`, `.flex_1()`, `.mt(...)`, or `.debug_selector(...)` directly to `chronophoto-ui` components because none implement `gpui_kit::Styled` or `gpui_kit::base::{Disableable, Selectable, FocusableExt}` (contrast `gpui_base::Button` and `gpui_component` widgets which implement `Styled`, `Disableable`, `Selectable`, `StyleRefinement`).
3. **Callback Alias Ergonomics:** `Box<dyn Fn(...)>` (`ClickHandler`, `CloseHandler` in `src/components/shared/helpers.rs`) works cleanly for `RenderOnce`, while `SashStepHandler = Box<dyn Fn(&f32, ...)>` and `SashResetHandler = Box<dyn Fn(&(), ...)>` expose awkward `&f32` / `&()` reference signatures instead of `f32` / `()`.

### 5.2 Controlled vs. Uncontrolled State & Headless/Styled Separation

- **Architectural rule:** Keep simple visual/display components (`GridBadge`, `GridKvRow`, `GridSectionHeader`, `BrandPlate`) as pure controlled `RenderOnce` structs, and back complex stateful widgets (`Input`, `Select`, `Combobox`, `DataTable`, `Tree`, `Tabs`, `Popover`, `ToastStack`, `ResizablePanelGroup`) with `Entity<State>` models (following `GridInputBox::new(&Entity<InputState>)`) or keyed state (`window.use_keyed_state`) for uncontrolled convenience.
- **Headless reuse over re-implementation:** `chronophoto-ui` should **delegate behavioral state machines** (focus trapping, focus restoration, popup collision positioning, roving tabindex, virtualized row windowing, text editing/IME/UTF-16 selection, date math, reduced-motion OS listeners) to `gpui_kit::base` (`gpui-base`) while owning 100% of the **Chronophotographic Interval Plate presentation** (sharp `0px` construction-grid styling, `ChronoTheme` palette roles, Mica Variant C translucency, and `PanelMotion` tactile physics).

### 5.3 Error, Empty, & Loading States

Production components must treat non-happy paths as first-class states:
- **Loading:** `GridCellButton::loading(bool)` (disables click + shows `Spinner`), `DataTable` / `List` loading skeleton rows (`Skeleton`), and async `Combobox` pending indicator.
- **Empty:** `EmptyState` slot built into `DataTable`, `Tree`, `Select`/`Combobox` search results, and `VirtualList`.
- **Error / Validation:** `FormField` error banner/message linked via `aria_description`, plus `AlertBanner` action recovery (`RETRY` / `DETAILS`).

### 5.4 Testing, Snapshot/Visual Verification, SemVer, & Docs

1. **Automated Accessibility & `gpui_kit::test` Matrix:** Adopt `gpui_kit::test` (`TestWindowExt`, `TestQueryExt`, `TestInput`) and `Element::a11y_role()` / `Element::write_a11y_info(&mut accesskit::Node)` assertions (as demonstrated in `gpui-base-0.10.0/src/a11y_disabled.rs` and `dialog.rs`) for **every** component: verify `Role`, `label`, `disabled`, `toggled`/`selected`, keyboard traversal (`Tab`/`Arrow`/`Enter`/`Space`/`Esc`), and IME/editing behavior.
2. **Expanded Contrast & Scale Verification:** Upgrade `src/palette/presets/mod.rs` to assert `>= 4.5:1` on muted body/micro text (`chrome_muted`, `surface_muted`), worst-case Mica compositing bounds, and `100%` / `125%` / `150%` / `200%` `ui_scale` layout bounds (no zero-width clipping or overlapping text).
3. **Visual / Render-Tree Regression:** Add deterministic geometry & AccessKit tree snapshot tests (capturing `Bounds<Pixels>` + `accesskit::Node` properties via `on_prepaint` / `ObservedElement`) and gated offscreen screenshot smoke tests where GPU drivers are available.
4. **SemVer & `#[non_exhaustive]`:** Add `#[non_exhaustive]` to `ThemePalette`, `DesignTokens`, `SpacingScale`, `TypeScale`, `RadiusScale`, `ChromeMetrics`, `MotionMetrics`, `ThemeTypography`, and `ThemePreset` (providing `..ChronoTheme::default()` or builder constructors) before `0.2.0`/`1.0.0`, and establish a `#[deprecated(since = "...", note = "...")]` policy.
5. **Documentation & Gallery Workbench:** Enable real `doc-tests` (`0` currently run), document every category's keyboard/a11y contract in `docs/`, and evolve `examples/gallery/` into a clean specimen workbench with an integrated **WCAG contrast readout**, **AccessKit inspector**, **live `reduce_motion` / `RTL` / `ui_scale` (up to 200%) toggles**, and **empty/loading/error state switches**.

---

## 6. Prioritized Roadmap / Gap Matrix for `chronophoto-ui`

Tailored specifically to **Chronophotographic Interval Plate** instrument/desktop applications built on GPUI:

### P0 — Production Foundations & Accessibility Blockers (Do First)
1. **AccessKit Completeness & `A11yDisabledExt`:** Wrap disabled controls (`GridCellButton`, `GridBoxedButton`, `GridNavRow`, `GridCheckOptionRow`, `GridInputBox`) with `node.set_disabled()`; add `aria_toggled` to `GridCheckOptionRow`, `aria_selected` to `GridNavRow`, `Role::Heading`/`aria_level` to `GridSectionHeader`, `Role::ProgressIndicator`/numeric attrs to `GridProgressTrack`, `aria_orientation`/range/step + `on_a11y_action` to `SplitSash`, and `Role::Alert`/`Status` + `LiveRegion` (`accesskit::Live`) wrapper for `AlertBanner`.
2. **Modal Focus Restoration & `2px` Focus Ring:** Save and restore trigger `FocusHandle` on `ModalBackdrop` open/close, support initial-focus targeting, expose `node.set_modal()`, and upgrade `focus_ring_overlay` to meet WCAG 2.2 SC 2.4.13 (`2px` perimeter / >= `3:1` contrast).
3. **`cx.reduce_motion()` Integration:** Wire `gpui_base::reduce_motion::apply_system_reduce_motion` and check `cx.reduce_motion()` inside `PanelMotion`, `InterpolatedScalar`, `DecayPulse`, and `ModalBackdrop`; replace `examples/gallery/main.rs`'s 16ms timer loop with `request_animation_frame` / `gpui_base::motion`.
4. **Token & Contrast Hardening:** Mark token/palette structs `#[non_exhaustive]`; add `warning` and explicit `disabled_*` / `shadow` roles; encode `line_height`, `font_weight`, and `letter_spacing` in `TypeScale` (fixing `GridSectionHeader` `0.02em` tracking); enforce `>= 4.5:1` on `chrome_muted`/`surface_muted` and worst-case Mica backdrop compositing; sync `window.rem_size()` with `ui_scale` (supporting up to `200%`).
5. **RTL (`LogicalStyledExt`) & High Contrast Support:** Migrate physical edge helpers (`pl`/`pr`/`border_l_1`/`border_r_1`) to `gpui_base::LogicalStyledExt` (`ps`/`pe`/`border_s`/`border_e`/`flex_row_dir`) and add dedicated Windows High Contrast (`SPI_GETHIGHCONTRAST`) / WCAG AAA palettes.

### P1 — Core Desktop Application Component Completeness
1. **Form & Input Suite (`components-forms`):** `FormField` (label + hint + error), `Checkbox` (with indeterminate), `RadioGroup`/`Radio`, `Switch`, `Slider` (single & range — essential for exposure/interval/timeline scrubbing), `NumberInput` (steppers + units), `Select`, `Combobox`, `Textarea`, and `DatePicker`/`TimeField`.
2. **Overlay, Popup, & Menu Suite (`components-overlays`, `components-menus`):** Anchored `Popover` (`gpui_base::Popup` + `Positioner` with `POPUP_PRIORITY`), `GridTooltip`, `AlertDialog`, `Sheet`/`Drawer`, `ContextMenu`, `DropdownMenu`, `AppMenuBar`, and `CommandPalette` (action/keymap-driven).
3. **Navigation & Layout Primitives (`components-navigation`, `components-layout`):** `Tabs` (wrapping `gpui_base::Tabs` roving tabindex), `Accordion`/`Collapsible`, `ResizablePanelGroup` (wrapping `SplitSash` + `PanelMotion` + persistence), `ScrollArea`/`Scrollbar`, `Toolbar` (`Role::Toolbar`), `StatusBar`, `Divider`, `EmptyState`, and `WindowTitleBar` (Mica-aware caption/drag chrome).
4. **Virtualized Data & Feedback (`components-data`, `components-feedback`):** `VirtualList`, `DataTable` (wrapping `gpui_base`/`gpui_component` virtualized table with `0px` construction-grid styling, sticky headers, sort, column resize), `Tree` (hierarchical sequence/asset browser), `Toast`/`ToastStack` (with `LiveRegion`), `Spinner`, and `Skeleton`.

### P2 — Ecosystem Polish & Chronophotographic Specialization
1. **DTCG 2025.10 Token Export/Import & Serde:** `serde` + `JsonSchema` on `ThemePalette` / `DesignTokens` and an `xtask export-tokens` command emitting DTCG 2025.10 JSON (`$value`, `$type`, `$description`).
2. **Domain Telemetry Primitives:** `IntervalTimeline` / scrubber track, `Sparkline` / histogram plate, and `DescriptionList` tuned to the Chronophotographic Interval Plate language.
3. **Font Fallback & i18n Polish:** `FontFallbacks` configuration in `ThemeTypography` for CJK/Arabic/Emoji, OpenType `tnum` tabular figures, and localization hooks for library strings (`MicaFallbackReason`).
4. **Gallery Workbench & Regression Suite Upgrade:** `gpui_kit::test` integration suite per component, `accesskit::Node` unit assertions, `200%` scale + RTL layout tests, doc-test coverage, and a streamlined `examples/gallery/` featuring live contrast, AccessKit, RTL, and reduced-motion inspection.

---

## 7. Primary Sources

### Repository & Crate Sources Inspected
- `chronophoto-ui` repository (`e:\Development\chronophoto-ui\`):
  - `Cargo.toml`, `DESIGN.md`, `README.md`, `docs/AUTHORING_ELEMENTS.md`, `.github/workflows/ci.yml`, `xtask/src/main.rs`
  - `src/lib.rs`, `src/prelude.rs`, `src/assets.rs`, `src/tokens/mod.rs`, `src/tokens/style.rs`
  - `src/theme/mod.rs`, `src/theme/sync.rs`
  - `src/palette/{mod.rs, types.rs, catalog.rs, color.rs}`, `src/palette/presets/{mod.rs, dark.rs, light.rs, mica.rs, accents.rs}`
  - `src/motion/{mod.rs, panel.rs, pulse.rs, scalar.rs}`
  - `src/platform/{mod.rs, coordinator.rs, probe.rs, win32.rs, stub.rs}`
  - `src/components/{mod.rs, hardening_tests.rs}`, `src/components/shared/{tones.rs, helpers.rs}`
  - `src/components/{actions, indicators, navigation, forms, layout, overlays}/*`
  - `examples/gallery/{main.rs, state.rs, sections/mod.rs}`
- Cargo Registry Primary Crate Sources (`C:\Users\prage\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\`):
  - `gpui-kit-0.10.0/{Cargo.toml, TESTING.md, src/lib.rs}`
  - `gpui-base-0.10.0/src/{lib.rs, a11y_disabled.rs, component_traits.rs, focus_trap.rs, layout_direction.rs, popup.rs, positioner.rs, reduce_motion.rs, styled.rs, tabs.rs, theme_tokens.rs, toast.rs, table.rs, tree.rs}`
  - `gpui-component-0.10.0/src/{lib.rs, theme/mod.rs, theme/motion.rs, theme/mono_font.rs, theme/system_font.rs, theme/theme_color.rs, menu/mod.rs, table/mod.rs}`
  - `gpui-kit-assets-0.10.0/src/`
  - `gpui-pre-0.3.12/src/{_accessibility.rs, app.rs, elements/div.rs, elements/animation.rs}`
  - `gpui-pre-windows-0.3.12/src/{direct_write.rs, events.rs, window.rs}`

### External Specifications & Official Documentation
- **W3C WCAG 2.2 Recommendation:** https://www.w3.org/TR/WCAG22/ (SC 1.4.3 Contrast Minimum, SC 1.4.4 Resize Text, SC 1.4.10 Reflow, SC 1.4.11 Non-text Contrast, SC 2.3.3 Animation from Interactions, SC 2.4.11 Focus Not Obscured (Minimum), SC 2.4.13 Focus Appearance, SC 2.5.8 Target Size (Minimum), SC 4.1.3 Status Messages)
- **W3C WAI-ARIA Authoring Practices Guide (APG) Patterns:** https://www.w3.org/WAI/ARIA/apg/patterns/ (including Dialog (Modal) `/dialogmodal/`, Combobox `/combobox/`, Tabs `/tabs/`, Treegrid `/treegrid/`, Window Splitter `/splitter/`, Alert, Tooltip, Menu/Menubar, Slider, Switch, Checkbox, Radio Group)
- **W3C Design Tokens Community Group (DTCG) Technical Reports 2025.10:** https://www.designtokens.org/TR/2025.10/
- **Open UI Community Group & Popover Explainer:** https://open-ui.org/ and https://open-ui.org/components/popover.research.explainer/
- **AccessKit Documentation & Crate Reference:** https://accesskit.dev/ and https://docs.rs/accesskit
- **Microsoft Learn — Mica Material & Win32 `DWM_SYSTEMBACKDROP_TYPE`:** https://learn.microsoft.com/en-us/windows/apps/design/style/mica
- **Microsoft Learn — Windows Contrast Themes (High Contrast):** https://learn.microsoft.com/en-us/windows/apps/design/accessibility/high-contrast-themes
- **Microsoft Fluent 2 Design System:** https://fluent2.microsoft.design/
- **GitHub Primer Design System:** https://primer.style/
- **Radix Primitives:** https://www.radix-ui.com/primitives
- **GPUI & `gpui-component` Official Resources:** https://www.gpui.rs/, https://github.com/zed-industries/zed, https://github.com/longbridge/gpui-kit, https://docs.rs/gpui-kit
