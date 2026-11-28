# Chronophoto UI

Pure-Rust GPUI design system implementing the Chronophotographic Interval Plate visual language on top of `gpui-kit`.

## Language

**Primitive**:
An unstyled behavioral, accessibility, focus, layout, or motion building block (such as `gpui_kit::base` engines, `LiveRegion`, `RovingFocusGroup`, or `GridSelectionBar`) upon which styled widgets are built.
_Avoid_: Base widget, helper component, raw element

**Component**:
A public, styled `chronophoto-ui` widget implementing the Chronophotographic Interval Plate visual language and exposing a uniform builder, accessibility, and theme contract.
_Avoid_: Element (when referring to a public library widget), control

**Token**:
A named, scale- or geometry-level design constant (spacing, typography, radius, chrome metric, or motion timing) defined in `DesignTokens`.
_Avoid_: Magic number, hard-coded metric

**Role**:
A semantic color slot on `ThemePalette` (such as `chrome_bg`, `surface_text`, or `accent`) that decouples component styling from specific theme presets.
_Avoid_: Color constant, swatch
