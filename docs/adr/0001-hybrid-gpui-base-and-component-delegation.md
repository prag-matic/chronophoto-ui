# Hybrid `gpui-base` and `gpui-component` Delegation Boundary

Status: accepted

`chronophoto-ui` delegates headless state, accessibility primitives, motion, and logical RTL layout directly to `gpui_kit::base` (`gpui-base`)—while introducing thin internal `Primitive`s (`A11yNode`/`A11yExt`, `LiveRegion`, `Announcer`, `RovingFocusGroup`) where `gpui-base` leaves gaps (`pub(crate)` `A11yDisabled`, missing arrow roving on `RadioGroup`, missing popup/filter wiring on `Select`/`Combobox`)—and selectively wraps `gpui_component` only for rich engines (`Input`/`Textarea`, `PopupMenu`/`ContextMenu`/`DropdownMenu`, `Command`, `DataTable`, and `TitleBar` window options).

## Considered Options

- **Wrap all `gpui_component` widgets directly:** Rejected because `gpui_component::{Select, Button, Checkbox, Switch, RadioGroup, Dialog, Sheet, List, Resizable}` impose their own rounded geometry, spacing, and state types that conflict with Chronophoto's `0px` grid aesthetic, `SelectOption<T>` model, and `SplitSash` magnetic detents.
- **Reimplement everything from raw `gpui`:** Rejected because `gpui-base 0.10.0` already provides battle-tested `Checkbox`, `Switch`, `SliderState`, `Tabs`, `Accordion`, `Popover`/`Positioner`, `VirtualList`, `Tree`, `Scrollbar`, `Presence`/`MotionReveal`, `LogicalStyledExt`, and `TestSupportExt` snapshots.

## Consequences

- `Select<T>`, `Combobox<T>`, `RadioGroup<T>`, `VirtualList`, and `ResizablePaneGroup` build directly on `gpui_base` + `chronophoto-ui` surfaces rather than `gpui_component` equivalents.
- Custom raw-`div` `Component`s apply `.a11y_*()` before `.test_support()` and `.track_focus()` so `TestSupportExt` captures AccessKit disabled/live/modal flags identically to `gpui_base` primitives.
