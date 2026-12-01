# Coding Standards

Enforced during `code-review` (Standards axis) for rules that require judgement beyond `clippy`, `rustfmt`, and `cargo xtask check-size`:

- **RTL Layout:** Use `LogicalStyledExt` (`flex_row_dir(cx)`, `inset_s(...)`, `CellBorder::{Start, End}`) for directional containers. In `#[gpui_kit::test]` tests, always restore `LayoutDirection::Ltr.set_global(cx)` before returning.
- **Interactive Target Floor:** Interactive controls must maintain a `>= 24px` hit target at `100%` scale (`ControlSized` or explicit `min_h(px(24.0))`).
- **Style Refinement:** Apply `.refine_style(&self.style)` last on the root element of every `Styled` component so callers can override defaults cleanly.
- **Doc-Tests & Gallery:** Every public `Component` and `*State` struct needs a `/// # Examples` doc-test (`rust,no_run` for windowed `RenderOnce` types) and a corresponding specimen in `examples/gallery/`.
- **Callback Ergonomics:** `Component` event handlers (`on_click`, `on_change`, `on_close`, `on_confirm`) accept `impl Fn(...) + 'static` (`Rc<dyn Fn(...)>`), not `cx.listener(...)`; inside `Render` implementations, clone `cx.entity()` and call `entity.update(cx, ...)`.
