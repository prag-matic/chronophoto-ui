//! Bottom [`StatusBar`] with `Role::ContentInfo` / `Region`, `.start`/`.center`/`.end`
//! slots, and automatic wrapping.

use gpui_kit::base::{LogicalStyledExt, StyledExt as _, TestSupportExt as _};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::resolve_mono_font;
use crate::theme::ChronoAppExt;

/// Workbench bottom status bar with `Role::ContentInfo` (or `Region`), logical
/// `.start`/`.center`/`.end` slots, and wrapping support.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::layout::StatusBar;
///
/// let bar = StatusBar::new("workbench-status")
///     .start(div().child("CATALOG: READY"))
///     .end(div().child("142 FRAMES"));
/// let _ = bar;
/// ```
#[derive(IntoElement)]
pub struct StatusBar {
    id: ElementId,
    style: StyleRefinement,
    role: Role,
    wrap: bool,
    start: Vec<AnyElement>,
    center: Vec<AnyElement>,
    end: Vec<AnyElement>,
}

impl StatusBar {
    /// Creates a new [`StatusBar`] with `Role::ContentInfo` and `.wrap(true)`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            role: Role::ContentInfo,
            wrap: true,
            start: Vec::new(),
            center: Vec::new(),
            end: Vec::new(),
        }
    }

    /// Overrides the semantic role (e.g. `Role::Region`).
    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }

    /// Controls wrapping across narrow viewports or high `ui_scale` (defaults to `true`).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Appends an element to the logical start slot.
    pub fn start(mut self, child: impl IntoElement) -> Self {
        self.start.push(child.into_any_element());
        self
    }

    /// Appends an element to the center slot.
    pub fn center(mut self, child: impl IntoElement) -> Self {
        self.center.push(child.into_any_element());
        self
    }

    /// Appends an element to the logical end slot.
    pub fn end(mut self, child: impl IntoElement) -> Self {
        self.end.push(child.into_any_element());
        self
    }
}

impl Styled for StatusBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for StatusBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = chrono.palette;
        let mono = resolve_mono_font(cx);
        let micro = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let min_h = chrono.typography.scale(px(24.0));

        div()
            .id(self.id)
            .role(self.role)
            .w_full()
            .min_h(min_h)
            .px(chrono.tokens.spacing.md)
            .py(chrono.tokens.spacing.xs)
            .bg(palette.chrome_bg.hsla())
            .border_t_1()
            .border_color(palette.chrome_border.hsla())
            .flex_row_dir(cx)
            .when(self.wrap, |el| el.flex_wrap())
            .items_center()
            .justify_between()
            .gap(chrono.tokens.spacing.md)
            .font_family(mono)
            .text_size(micro)
            .text_color(palette.chrome_muted.hsla())
            .child(
                div()
                    .flex_row_dir(cx)
                    .items_center()
                    .gap(chrono.tokens.spacing.sm)
                    .children(self.start),
            )
            .when(!self.center.is_empty(), |el| {
                el.child(
                    div()
                        .flex_row_dir(cx)
                        .items_center()
                        .gap(chrono.tokens.spacing.sm)
                        .children(self.center),
                )
            })
            .child(
                div()
                    .flex_row_dir(cx)
                    .items_center()
                    .gap(chrono.tokens.spacing.sm)
                    .children(self.end),
            )
            .refine_style(&self.style)
            .test_support()
    }
}
