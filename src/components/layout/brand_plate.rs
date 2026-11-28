//! Titlebar brand cell with optional SVG mark, wordmark, and subtitle.

use gpui_kit::assets::IconNamed;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::resolve_mono_font;
use crate::theme::ChronoAppExt;

/// Canonical titlebar brand cell with optional SVG mark, wordmark, and optional subtitle,
/// bounded by a `1px` `chrome_border` right rule.
#[derive(IntoElement)]
pub struct BrandPlate {
    wordmark: SharedString,
    logo_svg: Option<SharedString>,
    subtitle: Option<SharedString>,
}

impl BrandPlate {
    /// Creates a new [`BrandPlate`] displaying `wordmark`.
    pub fn new(wordmark: impl Into<SharedString>) -> Self {
        Self {
            wordmark: wordmark.into(),
            logo_svg: None,
            subtitle: None,
        }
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
}

impl RenderOnce for BrandPlate {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let text_size = chrono.typography.scale(chrono.tokens.typography.micro.size);
        let mono = resolve_mono_font(cx);

        div()
            .h_full()
            .pr_3()
            .border_r_1()
            .border_color(palette.chrome_border.hsla())
            .flex()
            .items_center()
            .gap_2()
            .when_some(self.logo_svg, |el, path| {
                el.child(
                    svg()
                        .path(path)
                        .size(px(22.0))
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
    }
}
