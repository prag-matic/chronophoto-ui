//! Titlebar brand cell with optional SVG mark, wordmark, and subtitle.

use gpui_kit::assets::IconNamed;
use gpui_kit::base::{LogicalStyledExt, StyledExt as _, TestSupportExt as _};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::resolve_mono_font;
use crate::theme::ChronoAppExt;

/// Canonical titlebar brand cell with optional SVG mark, wordmark, and optional subtitle,
/// bounded by a `1px` `chrome_border` logical end rule.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::layout::BrandPlate;
///
/// let plate = BrandPlate::new("CHRONO")
///     .id("brand")
///     .logo_icon(IconName::Aperture)
///     .subtitle("0.2")
///     .px_2();
/// let _ = plate;
/// ```
#[derive(IntoElement)]
pub struct BrandPlate {
    id: Option<ElementId>,
    style: StyleRefinement,
    wordmark: SharedString,
    logo_svg: Option<SharedString>,
    subtitle: Option<SharedString>,
    bordered: bool,
}

impl BrandPlate {
    /// Creates a new [`BrandPlate`] displaying `wordmark`.
    pub fn new(wordmark: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            wordmark: wordmark.into(),
            logo_svg: None,
            subtitle: None,
            bordered: true,
        }
    }

    /// Assigns an optional element ID (enabling `test-support` snapshots).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets an SVG asset path for the brand mark (`22px`).
    pub fn logo_svg(mut self, path: impl Into<SharedString>) -> Self {
        self.logo_svg = Some(path.into());
        self
    }

    /// Sets the brand mark from an [`IconNamed`] value.
    pub fn logo_icon(mut self, icon: impl IconNamed) -> Self {
        self.logo_svg = Some(icon.path());
        self
    }

    /// Sets an optional muted subtitle displayed beside the wordmark.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Controls whether the `1px` trailing `chrome_border` divider, `spacing.lg` end padding,
    /// and `h_full()` stretch are applied (default `true`). Set `false` inside a [`super::TitleBarPill`].
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }
}

impl Styled for BrandPlate {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for BrandPlate {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let text_size = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let mark_size = chrono.typography.scale(px(22.0));
        let end_pad = chrono.tokens.spacing.lg;
        let mono = resolve_mono_font(cx);

        let root = div()
            .when(self.bordered, |el| {
                el.h_full()
                    .pe(end_pad, cx)
                    .border_e(px(1.0), cx)
                    .border_color(palette.chrome_border.hsla())
            })
            .flex_row_dir(cx)
            .items_center()
            .gap_2()
            .when_some(self.logo_svg, |el, path| {
                el.child(
                    svg()
                        .path(path)
                        .size(mark_size)
                        .flex_shrink_0()
                        .text_color(palette.accent.hsla()),
                )
            })
            .child(
                div()
                    .font_family(mono.clone())
                    .text_size(text_size)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(palette.chrome_text.hsla())
                    .child(self.wordmark),
            )
            .when_some(self.subtitle, |el, sub| {
                el.child(
                    div()
                        .font_family(mono)
                        .text_size(text_size)
                        .text_color(palette.chrome_muted.hsla())
                        .child(sub),
                )
            })
            .refine_style(&self.style);

        if let Some(id) = self.id {
            root.id(id).test_support().into_any_element()
        } else {
            root.into_any_element()
        }
    }
}
