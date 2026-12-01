# Authoring Elements in `chronophoto-ui`

This guide covers the conventions used across all 9 component categories in `chronophoto-ui 0.2.0`.

## 1. Initialization & Root Host

Applications initialize once with `chronophoto_ui::init(cx)` and wrap their root view in `gpui_kit::base::Root`. `ChronoRootPlugin` keeps `window.rem_size()` synchronized with `ThemeTypography.ui_scale` (`0.75..=2.00`) and mounts the `Announcer` live region and `ToastStack`.

## 2. `Styled` & Style Refinement

Every component owns a `style: StyleRefinement` field, implements `gpui_kit::Styled`, and applies `.refine_style(&self.style)` on its root container **last** (after default sizing, padding, and borders) so downstream callers can override layout without wrapping extra `div`s.

```rust,ignore
impl Styled for MyComponent {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
```

## 3. Three-Tier `ElementId` Strategy

Deterministic `ElementId`s are required for keyed focus state, roving tabindex, and `ElementSnapshot` testing:

1. **Caller-supplied `id`:** Interactive constructors take `id: impl Into<ElementId>` (e.g., `GridBoxedButton::new("save-btn")`).
2. **State-backed `Entity<S>`:** Stateful controls (`Select`, `Combobox`, `VirtualList`) derive a fallback ID from `("prefix", state.entity_id().as_u64())` and allow overriding via `.id(...)`.
3. **Internal sub-elements:** Child parts compose tuple IDs from the parent ID (e.g., `(parent_id.clone(), "tab-0")`, `(parent_id, "close-0")`).

## 4. `ControlSized` & `24px` Interactive Floor

Controls implement `ControlSized` (`.xs()`, `.sm()`, `.md()`, `.lg()`). Interactive targets must maintain at least `24px` height/width at `100%` scale (WCAG 2.5.8) and scale proportionally via `cx.chrono().typography.scale(...)` up to `200%` (`ui_scale = 2.0`).

## 5. `A11yExt`, Focus Rings, & `GridTooltip`

- Expose semantic roles and live state via `A11yExt` / `write_a11y_info` (`Role::Button`, `Role::Tab`, `Role::Alert`, etc.).
- Use `FocusRing::rail()` for flush table-grid cells (`0px` layout shift) and `FocusRing::outer_halo()` for standalone bordered controls.
- Use `GridTooltip` (or `.tooltip(...)` on buttons) so tooltips render at `LayerPriority::TOOLTIP` with keyboard shortcut hints (`Kbd`).
- Use logical spacing and directional helpers (`CellBorder::{Start, End}`, `flex_row_dir(cx)`, `inset_s(...)`) so `LayoutDirection::Rtl` mirrors automatically.

## 6. File Size Budget & Doc-Tests

- Every `.rs` file in `src/` and `examples/` must stay within the `300`-line `cargo xtask check-size` budget.
- Every public `Component` and `*State` type must include a `/// # Examples` doc-test that compiles cleanly under `cargo test --doc` and `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`.
