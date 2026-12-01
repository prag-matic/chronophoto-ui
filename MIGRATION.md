# Migrating from `0.1.0` to `0.2.0`

`chronophoto-ui 0.2.0` aligns the crate with `gpui-kit 0.10.0`, logical RTL layout, WCAG 2.2 AA/AAA accessibility, `75%`–`200%` UI scaling, and modular Cargo feature categories.

## 1. Initialization (`chronophoto_ui::init(cx)`)

`0.2.0` introduces `chronophoto_ui::init(cx)` to register `ChronoRootPlugin` (syncing `window.rem_size()`, mounting `LiveRegion` announcements, and mounting `ToastStack`).

```rust
// Before (0.1.0)
gpui_kit::init(cx);
apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);

// After (0.2.0)
chronophoto_ui::init(cx);
apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
```

## 2. `prelude::*` & Modular Feature Flags

`chronophoto_ui::prelude::*` re-exports core theme, token, palette, and shared traits (`ControlSized`, `A11yExt`, `ChronoAppExt`, `ChronoToastExt`). Component categories can be imported from `chronophoto_ui::components::<category>` or enabled individually via Cargo features (`components-actions`, `components-forms`, etc.).

```rust
// Before (0.1.0)
use chronophoto_ui::components::*;

// After (0.2.0)
use chronophoto_ui::prelude::*;
use chronophoto_ui::components::actions::{GridBoxedButton, GridCellButton};
use chronophoto_ui::components::forms::{Checkbox, GridInputBox, Select, SelectState};
```

## 3. Explicit `ElementId` Constructors

Interactive components require an explicit `impl Into<ElementId>` as their first argument so focus handles, roving tabindex, and AccessKit snapshots remain deterministic.

```rust
// Before (0.1.0)
GridCellButton::new().label("EXPORT")
GridBoxedButton::new().label("SAVE")

// After (0.2.0)
GridCellButton::new("export-btn").label("EXPORT")
GridBoxedButton::new("save-btn").label("SAVE")
```

## 4. Logical `CellBorder::{Start, End}`

Physical `Left`/`Right` border variants are replaced by logical `Start`/`End` variants for automatic `LayoutDirection::Rtl` mirroring.

```rust
// Before (0.1.0)
GridCellButton::new("btn").border(CellBorder::Left)
GridCellButton::new("btn").border(CellBorder::Right)

// After (0.2.0)
GridCellButton::new("btn").border(CellBorder::Start)
GridCellButton::new("btn").border(CellBorder::End)
```

## 5. `Rc<dyn Fn>` Callbacks

Callbacks accept standard closures stored as `Rc<dyn Fn(...)>` (`(&mut Window, &mut App)` or `(Value, &mut Window, &mut App)`).

```rust
// Before (0.1.0)
GridCellButton::new("btn").on_click(cx.listener(|this, _ev, window, cx| { ... }))

// After (0.2.0)
GridCellButton::new("btn").on_click(cx.listener(|this, _ev, window, cx| { ... }))
Checkbox::new("chk").on_change(|next, _window, _cx| { /* CheckboxState */ })
```

## 6. `ControlSized` & `28px` Inputs

Use the `ControlSized` trait (`.xs()`, `.sm()`, `.md()`, `.lg()`) instead of ad-hoc pixel heights. Default (`md`) inputs are `28px` tall, and all interactive targets enforce a `>= 24px` WCAG 2.5.8 floor.

```rust
// Before (0.1.0)
GridInputBox::new(&state).h(px(28.0))

// After (0.2.0)
GridInputBox::new(&state).md() // 28px default, scales with ui_scale
```

## 7. `TypeScale`, `ThemeTypography`, and `#[non_exhaustive]`

`ThemeTypography` owns `ui_scale` (`0.75..=2.00`) and `TypeScale` helpers. Semantic enums (`GridTone`, `BadgeTone`, `AlertTone`, `NavRowTone`, `CellBorder`, `ControlSize`) are marked `#[non_exhaustive]`; include a wildcard `_ => ...` arm when matching externally.

```rust
// Before (0.1.0)
let typ = ThemeTypography::default();
ChronoTheme::apply(CHRONOPHOTOGRAPHIC, typ, cx);

// After (0.2.0)
let typ = ThemeTypography::default().with_ui_scale(1.25);
ChronoTheme::apply(CHRONOPHOTOGRAPHIC, typ, cx);
```

## 8. `GridTooltip`

Tooltips use `GridTooltip` with layer-ordered rendering at `LayerPriority::TOOLTIP`.

```rust
// Before (0.1.0)
GridCellButton::new("btn").tooltip("Export")

// After (0.2.0)
GridCellButton::new("btn").tooltip("Export") // uses GridTooltip internally
// Or standalone:
GridTooltip::new("Export Roll").shortcut("Ctrl+E")
```
