//! Mica-transparent [`WindowTitleBar`] wrapping `gpui_kit::component::TitleBar`.

use gpui_kit::base::{LogicalStyledExt, StyledExt as _, TestSupportExt as _};
use gpui_kit::component::TitleBar;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::resolve_mono_font;
use crate::palette::ThemeBackdrop;
use crate::theme::ChronoAppExt;

/// Window title bar with `.transparent_under_mica(true)` default, macOS `80px` inset,
/// Windows caption controls, and [`WindowTitleBar::window_options()`].
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::layout::WindowTitleBar;
///
/// let options = WindowTitleBar::window_options();
/// let bar = WindowTitleBar::new("main-title").title("CHRONOPHOTO");
/// let _ = (options, bar);
/// ```
#[derive(IntoElement)]
pub struct WindowTitleBar {
    id: ElementId,
    style: StyleRefinement,
    title: Option<SharedString>,
    transparent_under_mica: bool,
    start: Vec<AnyElement>,
    end: Vec<AnyElement>,
}

impl WindowTitleBar {
    /// Creates a new [`WindowTitleBar`] with `.transparent_under_mica(true)` default.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            title: None,
            transparent_under_mica: true,
            start: Vec::new(),
            end: Vec::new(),
        }
    }

    /// Returns `TitleBar::window_options()` for `open_window`.
    pub fn window_options() -> WindowOptions {
        TitleBar::window_options()
    }

    /// Sets the centered or leading title label.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Makes the bar transparent when the active palette uses [`ThemeBackdrop::Mica`] (default `true`).
    pub fn transparent_under_mica(mut self, transparent: bool) -> Self {
        self.transparent_under_mica = transparent;
        self
    }

    /// Appends a leading slot item.
    pub fn start(mut self, child: impl IntoElement) -> Self {
        self.start.push(child.into_any_element());
        self
    }

    /// Appends a trailing slot item.
    pub fn end(mut self, child: impl IntoElement) -> Self {
        self.end.push(child.into_any_element());
        self
    }
}

impl Styled for WindowTitleBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for WindowTitleBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = chrono.palette;
        let mono = resolve_mono_font(cx);
        let micro = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let is_mica = self.transparent_under_mica && palette.backdrop == ThemeBackdrop::Mica;

        let inner = div()
            .id(self.id)
            .w_full()
            .h_full()
            .flex_row_dir(cx)
            .items_stretch()
            .justify_between()
            .gap(chrono.tokens.spacing.sm)
            .font_family(mono)
            .text_size(micro)
            .text_color(palette.chrome_text.hsla())
            .child(
                div()
                    .h_full()
                    .flex_row_dir(cx)
                    .items_stretch()
                    .gap(chrono.tokens.spacing.xs)
                    .children(self.start)
                    .when_some(self.title, |el, t| {
                        el.child(div().flex().items_center().child(t))
                    }),
            )
            .child(
                div()
                    .h_full()
                    .flex_row_dir(cx)
                    .items_stretch()
                    .gap(chrono.tokens.spacing.xs)
                    .children(self.end),
            )
            .test_support();

        TitleBar::new()
            .when(is_mica, |el| el.bg(gpui_kit::transparent_black()))
            .when(!is_mica, |el| el.bg(palette.titlebar_bg.hsla()))
            .border_b_1()
            .border_color(palette.chrome_border.hsla())
            .child(inner)
            .refine_style(&self.style)
    }
}
