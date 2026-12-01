# chronophoto-ui

Pure-Rust GPUI design system (`0.2.0`) implementing the **Chronophotographic Interval Plate** visual language on top of `gpui-kit`. See [DESIGN.md](DESIGN.md) for the complete token, color, and Windows 11 Mica specification, and [MIGRATION.md](MIGRATION.md) for upgrading from `0.1.0`.

## Quickstart

```rust,no_run
use chronophoto_ui::components::actions::GridBoxedButton;
use chronophoto_ui::prelude::*;
use gpui_kit::base::Root;
use gpui_kit::*;

fn main() {
    gpui_kit::application().run(|cx| {
        chronophoto_ui::init(cx);
        apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
        gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            let view = cx.new(|_| MyView);
            cx.new(|cx| Root::new(view, window, cx))
        })
        .unwrap();
    });
}
```

## Component Categories (9 Categories + Shared Primitives)

- `components::actions` — `GridCellButton`, `GridBoxedButton`
- `components::indicators` — `GridBadge`, `GridStatusDot`, `GridProgressTrack`, `GridSelectionBar`, `AlertBanner`
- `components::layout` — `WindowTitleBar`, `Toolbar`, `StatusBar`, `BrandPlate`, `Divider`, `EmptyState`, `GridKvRow`, `GridSectionHeader`, `ResizablePaneGroup`, `SplitSash`
- `components::navigation` — `Tabs`, `Accordion`, `Collapsible`, `ScrollArea`, `GridNavRow`, `GridDropdownSurface`, `GridCheckOptionRow`
- `components::overlays` — `AlertDialog`, `Sheet`, `Popover`, `ModalBackdrop`, `ModalPlate`, `GridModalFooter`
- `components::forms` — `Checkbox`, `Switch`, `RadioGroup`, `FormField`, `GridInputBox`, `GridCompactInputRow`, `NumberInput`, `Slider`, `Textarea`, `Select`, `Combobox`
- `components::menus` — `ChronoDropdownMenu`, `ChronoContextMenuExt`, `CommandPalette`
- `components::data` — `DataTable`, `Tree`, `VirtualList`
- `components::feedback` — `Spinner`, `Skeleton`, `ToastCard`, `ToastStack`
- `components::shared` — `ControlSized`, `FocusRing`, `RovingFocusGroup`, `GridTooltip`, `Kbd`, `LayerPriority`

## Theme & Accent Presets

- **Opaque Dark:** `Chronophotographic` (default), `Blueprint Cyanotype`, `Phosphor Amber`, `Nordic Frost`
- **Opaque Light:** `Archival Paper`
- **High Contrast:** `High Contrast Dark`, `High Contrast Light`
- **Windows 11 Mica (Variant C):** `Mica (System)`, `Mica Dark`, `Mica Light` with automatic opaque fallbacks
- **Accent Overrides:** `Selenium Amber`, `Cyanotype Blue`, `Halide Emerald`, `Phosphor Cyan`, `Errata Crimson`

## Cargo Feature Matrix

- `default = ["mica", "components-core"]`
- `mica` — Windows 11 DWM Mica backdrop support (`windows-sys`, `raw-window-handle` on Windows targets).
- `components-core` — enables all 9 component categories (`actions`, `indicators`, `layout`, `navigation`, `overlays`, `forms`, `menus`, `data`, `feedback`).
- Individual category features (`default-features = false`): `components-actions`, `components-indicators`, `components-layout`, `components-navigation`, `components-overlays`, `components-forms`, `components-menus`, `components-data`, `components-feedback`.
- `full` — enables `mica` and `components-core`.
- `test-support` — forwards `gpui-kit/test-support` for displayless `#[gpui_kit::test]` integration tests.
- `inspector` — forwards `gpui-kit/inspector` for UI inspection in examples and dev builds.

## Running the Gallery Workbench

```sh
cargo run -p chronophoto-ui --example gallery --features inspector
```

## Extending the Library

See [docs/AUTHORING_ELEMENTS.md](docs/AUTHORING_ELEMENTS.md) for element authoring conventions (`Styled`, 3-tier `ElementId`, `A11yExt`, `GridTooltip`, `ControlSized`, and `cargo xtask check-size`).

## Verification

```sh
cargo fmt --all -- --check
cargo xtask check-size
cargo test --features test-support
cargo test --no-default-features
cargo test --examples --features inspector
cargo clippy --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
```
