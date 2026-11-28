# Shared-Hosted `GridTooltip`/`Kbd` Feature DAG & `#[non_exhaustive]` SemVer Contract

Status: accepted

`GridTooltip` and `Kbd` live in the unconditionally compiled `components::shared` module (and are re-exported from `components::overlays` and `prelude::*`) so `actions`, `indicators`, `layout`, `navigation`, and `forms` can attach `.tooltip(...)` hints without creating a circular dependency on `components-overlays` in the 9-category Cargo feature DAG. In addition, `0.2.0` takes a clean SemVer break with zero `#[deprecated]` shims while marking `ThemePalette`, `DesignTokens`, sub-scale token structs, and extensible semantic tone enums `#[non_exhaustive]` with `const fn` mutation helpers.

## Considered Options

- **Place `GridTooltip` solely inside `components-overlays`:** Rejected because `GridStatusDot`, `AlertBanner`, `GridBoxedButton`, and form controls require tooltip integration even when built under `--no-default-features --features components-actions` or `components-indicators`.
- **Keep `#[deprecated]` `0.1.0` shims and exhaustive `ThemePalette`/`DesignTokens`:** Rejected because shims perpetuate dual `Box`/`Rc` callback and `CellBorder::{Left, Right}` ambiguities, while exhaustive structs make adding a single `Role` or `Token` in `0.2.x` a SemVer-breaking change.

## Consequences

- Every individual `components-<category>` Cargo feature compiles cleanly in isolation (`--no-default-features --features <flag>`), and `prelude::*` remains a lean authoring foundation rather than a concrete-widget glob dump.
- External crates construct or customize `DesignTokens` and `ThemePalette` via preset constants and `with_*` helpers rather than `..BASE` struct-literal update syntax.
