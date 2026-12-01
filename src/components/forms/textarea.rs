//! Multi-line `Textarea` primitive (`0px` `input_bg` / `chrome_border` frame, scaled rows).

use gpui_kit::base::input::Textarea as BaseTextarea;
pub use gpui_kit::base::input::TextareaState;
use gpui_kit::base::{
    Disableable, FocusableExt, LogicalStyledExt, StyledExt as _, TestSupportExt as _,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::a11y::A11yExt as _;
use crate::components::shared::{FocusRing, resolve_mono_font};
use crate::theme::ChronoAppExt;

/// Multi-line text area (`0px` `input_bg` / `chrome_border` frame) defaulting to `3` scaled
/// body lines (`.rows(usize)` + `Styled` height overrides), `.readonly(bool)`, `.invalid(bool)`,
/// `.aria_description(...)`, optional `.max_length(usize)` `[ cur / max ]` readout, and `-2px`
/// outer focus halo.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::forms::{Textarea, TextareaState};
///
/// # fn example(state: &Entity<TextareaState>) {
/// let area = Textarea::new(state)
///     .rows(4)
///     .max_length(240)
///     .aria_description("Notes");
/// let _ = area;
/// # }
/// ```
#[derive(IntoElement)]
pub struct Textarea {
    id: Option<ElementId>,
    style: StyleRefinement,
    state: Entity<TextareaState>,
    rows: usize,
    readonly: bool,
    disabled: bool,
    invalid: bool,
    max_length: Option<usize>,
    focus_ring_enabled: bool,
    accessibility_label: Option<SharedString>,
    aria_description: Option<SharedString>,
}

impl Textarea {
    /// Creates a new [`Textarea`] bound to `state` (defaults to `3` rows).
    pub fn new(state: &Entity<TextareaState>) -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            state: state.clone(),
            rows: 3,
            readonly: false,
            disabled: false,
            invalid: false,
            max_length: None,
            focus_ring_enabled: true,
            accessibility_label: None,
            aria_description: None,
        }
    }

    /// Overrides the auto-derived element ID.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the minimum visible line count (default `3`).
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    /// Marks the textarea as read-only without applying disabled palette dimming.
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Disables editing and applies `disabled_*` palette roles.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Highlights the outer border in `danger`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Displays a `[ cur / max ]` character counter in the bottom-end corner.
    pub fn max_length(mut self, max_len: usize) -> Self {
        self.max_length = Some(max_len);
        self
    }

    /// Sets an accessible name (`aria_label`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets an accessible description (`aria_description`).
    pub fn aria_description(mut self, description: impl Into<SharedString>) -> Self {
        self.aria_description = Some(description.into());
        self
    }
}

impl Styled for Textarea {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for Textarea {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl FocusableExt for Textarea {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl RenderOnce for Textarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self
            .id
            .unwrap_or_else(|| ("textarea", self.state.entity_id().as_u64()).into());
        let (is_focused, char_count) = {
            let s = self.state.read(cx);
            (
                !self.disabled && s.focus_handle(cx).is_focused(window),
                s.value().chars().count(),
            )
        };
        let lock_editing = self.disabled || self.readonly;
        if self.state.read(cx).is_editable() == lock_editing {
            self.state.update(cx, |s, cx| {
                s.set_disabled(lock_editing, cx);
            });
        }

        let mono = resolve_mono_font(cx);
        let chrono = cx.chrono();
        let palette = chrono.palette;
        let body = chrono.tokens.typography.body;
        let text_size = chrono.typography.scale_token(body);
        let micro_size = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let pad = chrono.tokens.spacing.sm;
        let radius = chrono.tokens.radii.control;
        let line_h = text_size * body.line_height;
        let min_height = line_h * self.rows as f32 + pad * 2.0;

        let over_limit = self.max_length.is_some_and(|max| char_count > max);
        let border_col = if self.disabled {
            palette.disabled_border
        } else if self.invalid || over_limit {
            palette.danger
        } else {
            palette.chrome_border
        }
        .hsla();
        let bg = if self.disabled {
            palette.disabled_bg
        } else {
            palette.input_bg
        }
        .hsla();
        let text_col = if self.disabled {
            palette.disabled_text
        } else {
            palette.chrome_text
        }
        .hsla();
        let counter_col = if over_limit {
            palette.danger
        } else {
            palette.chrome_muted
        }
        .hsla();

        div()
            .id(id)
            .when_some(self.accessibility_label, |el, l| el.aria_label(l))
            .when_some(self.aria_description, |el, d| el.aria_description(d))
            .relative()
            .w_full()
            .min_h(min_height)
            .p(pad)
            .bg(bg)
            .border_1()
            .border_color(border_col)
            .rounded(radius)
            .flex()
            .flex_col()
            .gap(chrono.tokens.spacing.xs)
            .font_family(mono.clone())
            .text_size(text_size)
            .line_height(relative(body.line_height))
            .text_color(text_col)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(BaseTextarea::new(&self.state)),
            )
            .when_some(self.max_length, |el, max| {
                el.child(
                    div()
                        .w_full()
                        .flex_row_dir(cx)
                        .justify_end()
                        .font_family(mono)
                        .text_size(micro_size)
                        .text_color(counter_col)
                        .child(format!("[ {char_count} / {max} ]")),
                )
            })
            .when(!self.disabled, |el| {
                el.child(
                    FocusRing::outer_halo()
                        .focused(is_focused)
                        .focus_ring(self.focus_ring_enabled)
                        .radius(radius),
                )
            })
            .refine_style(&self.style)
            .a11y_disabled(self.disabled)
            .test_support()
    }
}
