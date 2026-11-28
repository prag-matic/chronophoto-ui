# Dual `0px` Focus Indicator Geometry (Rail Focus vs. `-2px` Outer Halo)

Status: accepted

`chronophoto-ui` intentionally uses two distinct `0px` keyboard focus geometries via a shared `FocusRing` `Primitive`: flush table-grid cells (`GridCellButton`, `GridNavRow`, `GridCheckOptionRow`, active `Tabs`/`Tree` rows) render **Rail Focus** (`3px` leading-edge bar plus `2px` top and bottom horizontal rails), while standalone controls (`GridBoxedButton`, `Checkbox`, `Switch`, `Slider`, `GridInputBox`, `NumberInput`, `Textarea`, `Select`, `Combobox`) render a **`-2px` outer halo** (requiring `GridBoxedButton` to drop `.overflow_hidden()`).

## Considered Options

- **Uniform `-2px` outer halo everywhere:** Rejected because flush table-grid cells share `1px` `CellBorder` dividers and sit inside clipped rows where an outer halo clips or overlaps adjacent cells.
- **Uniform inner `2px` box border everywhere:** Rejected because dense `24px`–`28px` standalone controls lose interior label/icon room and shift content geometry when `2px` borders toggle on focus.

## Consequences

- Future contributors must route focus drawing through `FocusRing` / `FocusableExt` (`window.last_input_was_keyboard()`) rather than "unifying" flush cells and standalone controls onto one ring geometry.
- Parent containers of standalone controls must reserve at least `2px` clearance (or avoid `.overflow_hidden()` directly on the control edge) so `-2px` outer halos never clip.
