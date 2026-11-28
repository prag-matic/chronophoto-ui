# chronophoto-ui

Pure-Rust GPUI design system implementing the **Chronophotographic Interval Plate** visual language on top of `gpui-kit`. See [DESIGN.md](DESIGN.md) for the complete token, color, and Windows 11 Mica specification.

## Component Categories

- `components::actions` — `GridCellButton`, `GridBoxedButton`
- `components::indicators` — `GridBadge`, `GridStatusDot`, `GridProgressTrack`, `GridSelectionBar`, `AlertBanner`
- `components::navigation` — `GridNavRow`, `GridDropdownSurface`, `GridCheckOptionRow`
- `components::forms` — `GridInputBox`, `GridCompactInputRow`
- `components::layout` — `BrandPlate`, `GridSectionHeader`, `GridKvRow`, `SplitSash`
- `components::overlays` — `ModalBackdrop`, `ModalPlate`, `GridModalFooter`

## Theme & Accent Presets

- **Opaque Dark:** `Chronophotographic` (default), `Blueprint Cyanotype`, `Phosphor Amber`, `Nordic Frost`
- **Opaque Light:** `Archival Paper`
- **Windows 11 Mica (Variant C):** `Mica (System)`, `Mica Dark`, `Mica Light` with automatic opaque fallbacks
- **Accent Overrides:** `Selenium Amber`, `Cyanotype Blue`, `Halide Emerald`, `Phosphor Cyan`, `Errata Crimson` (automatically luminance-calibrated for light palettes)

## Running the Gallery Workbench

```sh
cargo run -p chronophoto-ui --example gallery --features inspector
```

## Features

- `default = ["mica", "components-core"]` — enables Windows 11 DWM Mica backdrop support and all core component categories.
- `mica` — Windows 11 DWM Mica backdrop support (`windows-sys`, `raw-window-handle` on Windows targets).
- `components-core` — enables `components-actions`, `components-indicators`, `components-navigation`, `components-forms`, `components-layout`, and `components-overlays`. Each category can also be enabled individually with `default-features = false`.
- `full` — enables `mica` and all component categories.
- `test-support` — forwards `gpui-kit/test-support` for displayless `#[gpui_kit::test]` integration tests.
- `inspector` — forwards `gpui-kit/inspector` for UI inspection in examples and dev builds.

## Extending the Library

See [docs/AUTHORING_ELEMENTS.md](docs/AUTHORING_ELEMENTS.md) for how downstream projects prototype elements with `chronophoto_ui::prelude::*` and promote them into `chronophoto-ui` using `cargo xtask new-element`.

## Verification

```sh
cargo test -p chronophoto-ui --features test-support
cargo test -p chronophoto-ui --no-default-features
cargo test -p chronophoto-ui --example gallery
cargo clippy -p chronophoto-ui --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc -p chronophoto-ui --no-deps
cargo xtask check-size
```
