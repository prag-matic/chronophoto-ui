//! Mica-transparent [`WindowTitleBar`] wrapping `gpui_kit::component::TitleBar`.

use gpui_kit::base::{LogicalStyledExt, StyledExt as _, TestSupportExt as _};
use gpui_kit::component::TitleBar;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::resolve_mono_font;
use crate::palette::ThemeBackdrop;
use crate::theme::ChronoAppExt;

/// Visual layout variant for [`WindowTitleBar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TitleBarVariant {
    /// Classic full-height flush cell bar with `1px` bottom `chrome_border` rule
    /// and `transparent_under_mica(true)` default.
    #[default]
    Flush,
    /// `40px` borderless chrome bar (`8px` start / `6px` end padding, `chrome_bg` fill)
    /// aligned to host `24px` [`super::TitleBarPill`] items above a [`super::PaneBay`].
    Guttered,
}

/// Window title bar with `.transparent_under_mica(true)` default, macOS `80px` inset,
/// Windows caption controls, and [`WindowTitleBar::window_options()`].
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::layout::{TitleBarVariant, WindowTitleBar};
///
/// let options = WindowTitleBar::window_options();
/// let bar = WindowTitleBar::new("main-title")
///     .variant(TitleBarVariant::Guttered)
///     .title("CHRONOPHOTO");
/// let _ = (options, bar);
/// ```
#[derive(IntoElement)]
pub struct WindowTitleBar {
    id: ElementId,
    style: StyleRefinement,
    title: Option<SharedString>,
    variant: TitleBarVariant,
    transparent_under_mica: Option<bool>,
    bordered: Option<bool>,
    height: Option<Pixels>,
    start: Vec<AnyElement>,
    end: Vec<AnyElement>,
}

impl WindowTitleBar {
    /// Creates a new [`WindowTitleBar`] with [`TitleBarVariant::Flush`] and `.transparent_under_mica(true)` default.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            title: None,
            variant: TitleBarVariant::Flush,
            transparent_under_mica: None,
            bordered: None,
            height: None,
            start: Vec::new(),
            end: Vec::new(),
        }
    }

    /// Returns `TitleBar::window_options()` for `open_window`.
    pub fn window_options() -> WindowOptions {
        TitleBar::window_options()
    }

    /// Sets the [`TitleBarVariant`] (`Flush` or `Guttered`).
    pub fn variant(mut self, variant: TitleBarVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the centered or leading title label.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Makes the bar transparent when the active palette uses [`ThemeBackdrop::Mica`]
    /// (defaults to `true` for [`TitleBarVariant::Flush`], `false` for [`TitleBarVariant::Guttered`]).
    pub fn transparent_under_mica(mut self, transparent: bool) -> Self {
        self.transparent_under_mica = Some(transparent);
        self
    }

    /// Controls whether the `1px` bottom `chrome_border` rule is drawn
    /// (defaults to `true` for [`TitleBarVariant::Flush`], `false` for [`TitleBarVariant::Guttered`]).
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = Some(bordered);
        self
    }

    /// Overrides the unscaled titlebar height (defaults to `TitleBar` default for `Flush`, `40px` for `Guttered`).
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = Some(height);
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
        let is_guttered = self.variant == TitleBarVariant::Guttered;
        let transparent_under_mica = self.transparent_under_mica.unwrap_or(!is_guttered);
        let bordered = self.bordered.unwrap_or(!is_guttered);
        let is_mica = transparent_under_mica && palette.backdrop == ThemeBackdrop::Mica;
        let bar_bg = if is_mica {
            gpui_kit::transparent_black()
        } else if is_guttered {
            palette.chrome_bg.hsla()
        } else {
            palette.titlebar_bg.hsla()
        };
        let slot_gap = if is_guttered {
            chrono.tokens.spacing.sm
        } else {
            chrono.tokens.spacing.xs
        };
        let height = self
            .height
            .or_else(|| is_guttered.then_some(px(40.0)))
            .map(|h| chrono.typography.scale(h));

        let inner = div()
            .id(self.id)
            .w_full()
            .h_full()
            .flex_row_dir(cx)
            .when(is_guttered, |el| el.items_center())
            .when(!is_guttered, |el| el.items_stretch())
            .justify_between()
            .gap(chrono.tokens.spacing.sm)
            .font_family(mono)
            .text_size(micro)
            .text_color(palette.chrome_text.hsla())
            .child(
                div()
                    .h_full()
                    .flex_row_dir(cx)
                    .when(is_guttered, |el| el.items_center())
                    .when(!is_guttered, |el| el.items_stretch())
                    .gap(slot_gap)
                    .children(self.start)
                    .when_some(self.title, |el, t| {
                        el.child(div().flex().items_center().child(t))
                    }),
            )
            .child(
                div()
                    .h_full()
                    .flex_row_dir(cx)
                    .when(is_guttered, |el| el.items_center())
                    .when(!is_guttered, |el| el.items_stretch())
                    .gap(slot_gap)
                    .children(self.end),
            )
            .test_support();

        TitleBar::new()
            .when_some(height, |el, h| el.h(h))
            .when(is_guttered, |el| {
                el.ps(chrono.tokens.spacing.sm, cx).pe(px(6.0), cx)
            })
            .bg(bar_bg)
            .when(bordered, |el| {
                el.border_b_1().border_color(palette.chrome_border.hsla())
            })
            .when(!bordered, |el| el.border_b_0())
            .child(inner)
            .refine_style(&self.style)
    }
}
