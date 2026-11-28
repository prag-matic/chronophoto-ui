# Centralized `LayerPriority` Ordering & `ChronoRootPlugin` Bootstrap

Status: accepted

All deferred overlays route through a single `LayerPriority` table (`SHEET = 15 < MODAL = 20 < POPUP = 100 < TOAST = 150 < TOOLTIP = 200`), and `chronophoto_ui::init(cx)` registers `ChronoRootPlugin` (via `gpui_base::RootPlugin`) to synchronize `window.set_rem_size(...)` from `ui_scale` and host `Announcer`, root `ToastStack`, and imperative `AlertDialog`/`Sheet` layers—while leaving `apply_theme(cx)` standalone-safe without panicking if `init(cx)` was not called.

## Considered Options

- **Scatter ad-hoc `deferred(...).with_priority(...)` integers per widget or keep `ModalBackdrop`/`Sheet` non-deferred:** Rejected because non-deferred overlays clip inside `overflow_hidden` / scroll containers and mismatched constants cause `AlertDialog`s opened inside a `Sheet` to paint behind the `Sheet`, or critical error toasts to hide behind popups.
- **Require `chronophoto_ui::init(cx)` with a panic on `apply_theme(cx)`:** Rejected to preserve drop-in ergonomics for simple theme-only or isolated specimen callers.

## Consequences

- `SHEET (15)` sits above `gpui_base::Dialog` (`10`) and below `MODAL (20)` so modal confirmations opened from a `Sheet` layer cleanly on top.
- Both declarative `RenderOnce` overlays (`ModalBackdrop`, `AlertDialog`, `Sheet`, `ToastStack`) and `ChronoRootPlugin` imperative helpers share identical `LayerPriority` tiers and `Presence` / `previous_focus` restoration rules.
