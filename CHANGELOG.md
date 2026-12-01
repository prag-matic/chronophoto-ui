# Changelog

All notable changes to `chronophoto-ui` are documented in this file.

## [0.2.0] - 2026-12-02

### Added
- **Unified Initialization (`chronophoto_ui::init(cx)`) & `ChronoRootPlugin`**: Registers theme/typography sync (`window.rem_size()`), global `Announcer` live regions (`LiveRegion` / `A11yExt`), and `ToastStack` (`ChronoToastExt::push_toast`) inside `gpui_kit::base::Root`.
- **Modular 9-Category Component Library** (`src/components/`):
  - `actions`: `GridCellButton`, `GridBoxedButton`
  - `indicators`: `GridBadge`, `GridStatusDot`, `GridProgressTrack`, `GridSelectionBar`, `AlertBanner`
  - `layout`: `WindowTitleBar`, `Toolbar` (`ToolbarGroup`), `StatusBar`, `BrandPlate`, `Divider`, `EmptyState`, `GridKvRow`, `GridSectionHeader`, `ResizablePaneGroup` (`ResizablePane`, `ResizableState`), `SplitSash`
  - `navigation`: `Tabs` (`TabItem`, `TabsVariant`), `Accordion` (`AccordionItem`, `AccordionMode`), `Collapsible`, `ScrollArea` (`Scrollbar`, `ScrollbarMode`), `GridNavRow`, `GridCheckOptionRow`, `GridDropdownSurface`
  - `overlays`: `AlertDialog`, `Sheet`, `Popover`, `ModalBackdrop`, `ModalPlate`, `GridModalFooter`
  - `forms`: `Checkbox`, `Switch`, `RadioGroup` (`RadioOption`), `FormField`, `GridInputBox`, `GridCompactInputRow`, `NumberInput`, `Slider` (`SliderState`, `SliderValue`), `Textarea` (`TextareaState`), `Select` (`SelectState`, `SelectOption`), `Combobox` (`ComboboxState`)
  - `menus`: `ChronoDropdownMenu` (`ChronoDropdownMenuPopover`, `ChronoContextMenuExt`, `PopupMenuItem`), `CommandPalette` (`CommandItem`, `CommandState`)
  - `data`: `DataTable` (`TableDelegate`), `Tree`, `VirtualList` (`VirtualListState`)
  - `feedback`: `Spinner`, `Skeleton`, `ToastCard`, `ToastStack` (`ToastItem`, `ToastStackState`)
  - `shared`: `ControlSized`, `FocusRing`, `RovingFocusGroup` (`RovingFocusItem`, `RovingAxis`), `GridTooltip`, `Kbd`, `LayerPriority`
- **Cargo Feature Matrix**: Granular `components-actions`, `components-indicators`, `components-layout`, `components-navigation`, `components-overlays`, `components-forms`, `components-menus`, `components-data`, `components-feedback`, `components-core`, `full`, `test-support`, and `inspector`.
- **High-Contrast & WCAG Calibration**: Built-in `HIGH_CONTRAST_DARK` and `HIGH_CONTRAST_LIGHT` presets, WCAG 2.2 AA/AAA contrast tests, `24px` minimum interactive target floor, `200%` reflow & `LayoutDirection::Rtl` bounds suite.
- **Dogfooded `0.2.0` Gallery Workbench** (`examples/gallery/`): Uses `chronophoto_ui::init(cx)`, `WindowTitleBar`, `ResizablePaneGroup`, `ScrollArea`, `StatusBar`, `CommandPalette` (`Ctrl+K`/`Cmd+K`), `75%`–`200%` `ui_scale` presets, `RTL`, `Reduce Motion`, `High Contrast`, and tabbed `DIAGNOSTICS` (`Telemetry`, `WCAG Contrast Matrix`, `Focus / A11y Tree`).

### Changed (Breaking in `0.2.0`)
- Component constructors require explicit `ElementId` (e.g., `GridCellButton::new(id)`, `GridBoxedButton::new(id)`).
- `CellBorder::{Left, Right}` replaced by logical `CellBorder::{Start, End}` for RTL support.
- Event handlers normalized to `Rc<dyn Fn(...)>` via `.on_click(...)` / `.on_change(...)`.
- Control sizing standardized on `ControlSized` (`.xs()`, `.sm()`, `.md()`, `.lg()`), with `28px` default (`md`) inputs and `>= 24px` interactive floor.
- `TypeScale` and `ThemeTypography` updated with `#[non_exhaustive]` on semantic enums (`GridTone`, `BadgeTone`, `AlertTone`, `NavRowTone`, `CellBorder`, `ControlSize`).
- Tooltip helper upgraded to `GridTooltip` with layer priority and `A11yExt`.
- See [MIGRATION.md](./MIGRATION.md) for full before/after upgrade snippets.
