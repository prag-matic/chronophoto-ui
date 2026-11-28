# Authoring & Promoting Elements in `chronophoto-ui`

`chronophoto-ui` is structured so multiple downstream applications can prototype new UI elements locally and graduate them into the shared library without creating large monolithic files.

## 1. Prototype in Your Application

Build new `RenderOnce` components in your project using the unified authoring prelude:

```rust
use chronophoto_ui::prelude::*;

#[derive(IntoElement)]
pub struct TelemetryCard {
    id: ElementId,
    title: SharedString,
}

impl RenderOnce for TelemetryCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let mono = resolve_mono_font(cx);

        div()
            .id(self.id)
            .bg(palette.surface_bg.hsla())
            .border_1()
            .border_color(palette.surface_border.hsla())
            .rounded(chrono.tokens.radii.control)
            .p(chrono.tokens.spacing.md)
            .font_family(mono)
            .text_size(chrono.typography.scale(chrono.tokens.typography.body))
            .text_color(palette.surface_text.hsla())
            .child(self.title)
    }
}
```

Because `chronophoto_ui::prelude::*` exports the exact same tokens, palette roles, tone enums (`GridTone`, `BadgeTone`, `AlertTone`, etc.), callback aliases (`ClickHandler`, `MouseDownHandler`, `DoubleClickHandler`), and font helpers (`resolve_mono_font`) used internally, your prototype needs minimal edits when promoted.

## 2. Promote into `chronophoto-ui`

Use `cargo xtask new-element` to scaffold a clean file in `src/components/<category>/`:

```sh
# Add to an existing category (actions, indicators, navigation, forms, layout, overlays)
cargo xtask new-element layout TelemetryCard --specimen

# Or create a brand-new category (e.g. charts, data_grid)
cargo xtask new-element charts IntervalSparkline --specimen
```

If you created a new category:
1. Add its Cargo feature flag in `Cargo.toml` (e.g., `components-charts = []`) and include it in `full` (or `components-core` if universal).
2. Add `#[cfg(feature = "components-<category>")] pub mod <category>;` to `src/components/mod.rs`.
3. Register the generated specimen in `examples/gallery/sections/mod.rs`.

## 3. Extending Designs (Palettes & Tokens)

- **New built-in palettes:** Add a preset file or entry under `src/palette/presets/` and include it in `BUILTIN_OPAQUE_THEMES` / `BUILTIN_THEME_PRESETS`. The contrast tests in `src/palette/presets/wcag_tests.rs` automatically enforce WCAG `>= 4.5:1` / `>= 3.0:1` bounds.
- **Per-app palettes & accents without modifying the library:** Use `ThemeCatalog::new().with_palettes(...).with_presets(...).with_accents(...)` with `apply_theme_with_catalog(...)`.
- **Density / geometry variants:** Pass `DesignTokens::COMPACT` or a custom `DesignTokens` struct to `ChronoTheme::apply_with_tokens(...)`.

## 4. Keep Files Small

Run the full verification suite plus the file-size budget check before opening a PR:

```sh
cargo fmt --all -- --check
cargo test
cargo test --no-default-features
cargo test --features test-support
cargo check --examples --features inspector
cargo clippy --all-targets -- -D warnings
cargo xtask check-size
```
