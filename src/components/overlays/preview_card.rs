//! Floating [`PreviewCard`] for dynamic-offset hover previews (thumbnails, timestamps, captions).

use gpui_kit::base::StyledExt as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::components::shared::{
    LayerPriority, apply_shadow_for_palette, resolve_mono_font, resolve_sans_font,
};
use crate::theme::ChronoAppExt;

/// `0px` floating preview card positioned at a dynamic horizontal offset `x_offset`
/// inside its parent container, at [`LayerPriority::TOOLTIP`].
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::overlays::PreviewCard;
///
/// let card = PreviewCard::new("seek-preview", "00:12:34")
///     .caption("Chapter 3 — Opening")
///     .x_offset(px(140.0))
///     .visible(true);
/// let _ = card;
/// ```
#[derive(IntoElement)]
pub struct PreviewCard {
    id: ElementId,
    style: StyleRefinement,
    readout: SharedString,
    caption: Option<SharedString>,
    media: Option<AnyElement>,
    x_offset: Pixels,
    bottom_offset: Pixels,
    max_width: Pixels,
    visible: bool,
}

impl PreviewCard {
    /// Creates a new [`PreviewCard`] with `id` and primary monospace `readout`.
    pub fn new(id: impl Into<ElementId>, readout: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            readout: readout.into(),
            caption: None,
            media: None,
            x_offset: px(0.0),
            bottom_offset: px(8.0),
            max_width: px(220.0),
            visible: true,
        }
    }

    /// Sets an optional secondary caption below the readout.
    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Sets an optional visual preview slot (e.g., thumbnail `img(...)` or placeholder).
    pub fn media(mut self, media: impl IntoElement) -> Self {
        self.media = Some(media.into_any_element());
        self
    }

    /// Sets the horizontal left offset in pixels within the parent container.
    pub fn x_offset(mut self, x: Pixels) -> Self {
        self.x_offset = x;
        self
    }

    /// Sets the bottom offset above the anchor edge (defaults to `8px` scaled by `ui_scale`).
    pub fn bottom_offset(mut self, bottom: Pixels) -> Self {
        self.bottom_offset = bottom;
        self
    }

    /// Sets the maximum unscaled card width (defaults to `220px`).
    pub fn max_width(mut self, width: Pixels) -> Self {
        self.max_width = width;
        self
    }

    /// Controls whether the card is rendered (`true` by default).
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }
}

impl Styled for PreviewCard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for PreviewCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        if !self.visible {
            return div().into_any_element();
        }
        let chrono = cx.chrono();
        let palette = chrono.palette;
        let mono = resolve_mono_font(cx);
        let sans = resolve_sans_font(cx);
        let max_w = chrono.typography.scale(self.max_width);
        let bottom = chrono.typography.scale(self.bottom_offset);
        let pad_x = chrono.typography.scale(chrono.tokens.spacing.sm);
        let pad_y = chrono.typography.scale(chrono.tokens.spacing.xs);
        let readout_sz = chrono.typography.scale_token(chrono.tokens.typography.body);
        let caption_sz = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);

        deferred(
            div()
                .id(self.id)
                .absolute()
                .left(self.x_offset)
                .bottom(bottom)
                .max_w(max_w)
                .bg(palette.popover_bg.hsla())
                .border_1()
                .border_color(palette.chrome_border.hsla())
                .rounded(chrono.tokens.radii.modal)
                .flex()
                .flex_col()
                .overflow_hidden()
                .map(|el| apply_shadow_for_palette(el, &palette))
                .when_some(self.media, |el, media| {
                    el.child(
                        div()
                            .w_full()
                            .border_b_1()
                            .border_color(palette.chrome_border.hsla())
                            .bg(palette.track_bg.hsla())
                            .child(media),
                    )
                })
                .child(
                    div()
                        .px(pad_x)
                        .py(pad_y)
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .font_family(mono)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(readout_sz)
                                .text_color(palette.chrome_text.hsla())
                                .child(self.readout),
                        )
                        .when_some(self.caption, |el, cap| {
                            el.child(
                                div()
                                    .font_family(sans)
                                    .text_size(caption_sz)
                                    .text_color(palette.chrome_muted.hsla())
                                    .truncate()
                                    .child(cap),
                            )
                        }),
                )
                .refine_style(&self.style),
        )
        .with_priority(LayerPriority::TOOLTIP)
        .into_any_element()
    }
}
