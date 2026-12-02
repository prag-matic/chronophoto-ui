//! Sectioned `0px` `1px`-bordered group box (`GroupBox`) with header strip,
//! body, and optional footer region.

use gpui_kit::base::{LogicalStyledExt as _, StyledExt as _, TestSupportExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::components::shared::{resolve_mono_font, resolve_sans_font};
use crate::theme::ChronoAppExt;

/// Sectioned `0px` `1px`-bordered `GroupBox` (`Role::Region`) with optional
/// header strip, body, and footer slots.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::layout::GroupBox;
///
/// let gb = GroupBox::new("export-group")
///     .title("Export Settings")
///     .child(div().child("TIFF 16-bit"));
/// let _ = gb;
/// ```
#[derive(IntoElement)]
pub struct GroupBox {
    id: ElementId,
    style: StyleRefinement,
    title: Option<SharedString>,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    children: Vec<AnyElement>,
    accessibility_label: Option<SharedString>,
}

impl GroupBox {
    /// Creates a new [`GroupBox`] with the given element `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            title: None,
            header: None,
            footer: None,
            children: Vec::new(),
            accessibility_label: None,
        }
    }

    /// Sets a section title string in the header strip.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets a custom header element (replaces `title` when provided).
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// Sets an optional footer element separated by a `1px` top border.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Sets an explicit accessibility label.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl Styled for GroupBox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for GroupBox {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GroupBox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = cx.chrono().palette;
        let chrono = cx.chrono();
        let pad = chrono.tokens.spacing.md;
        let h_pad = chrono.tokens.spacing.md;
        let v_pad = chrono.tokens.spacing.sm;
        let gap = chrono.tokens.spacing.xs;
        let radius = chrono.tokens.radii.control;
        let hdr_size = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let body_size = chrono.typography.scale_token(chrono.tokens.typography.body);
        let mono = resolve_mono_font(cx);
        let sans = resolve_sans_font(cx);

        let a11y_label = self.accessibility_label.or_else(|| self.title.clone());
        let header_el = if let Some(custom) = self.header {
            Some(custom)
        } else {
            self.title.map(|t| {
                div()
                    .font_family(mono.clone())
                    .text_size(hdr_size)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(palette.surface_muted.hsla())
                    .child(t)
                    .into_any_element()
            })
        };

        div()
            .id(self.id)
            .role(Role::Region)
            .when_some(a11y_label, |el, lbl| el.aria_label(lbl))
            .rounded(radius)
            .border_1()
            .border_color(palette.surface_border.hsla())
            .bg(palette.surface_bg.hsla())
            .flex()
            .flex_col()
            .when_some(header_el, |el, hdr| {
                el.child(
                    div()
                        .px(h_pad)
                        .py(v_pad)
                        .bg(palette.surface_header_bg.hsla())
                        .flex_row_dir(cx)
                        .items_center()
                        .when(!self.children.is_empty() || self.footer.is_some(), |h| {
                            h.border_b_1().border_color(palette.surface_border.hsla())
                        })
                        .child(hdr),
                )
            })
            .when(!self.children.is_empty(), |el| {
                el.child(
                    div()
                        .p(pad)
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(gap)
                        .font_family(sans)
                        .text_size(body_size)
                        .text_color(palette.surface_text.hsla())
                        .children(self.children),
                )
            })
            .when_some(self.footer, |el, ftr| {
                el.child(
                    div()
                        .px(h_pad)
                        .py(v_pad)
                        .bg(palette.surface_header_bg.hsla())
                        .border_t_1()
                        .border_color(palette.surface_border.hsla())
                        .flex_row_dir(cx)
                        .items_center()
                        .font_family(mono)
                        .text_size(hdr_size)
                        .text_color(palette.surface_muted.hsla())
                        .child(ftr),
                )
            })
            .refine_style(&self.style)
            .test_support()
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_card_header(
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    title_size: Pixels,
    sub_size: Pixels,
    gap: Pixels,
    fg: Hsla,
    muted: Hsla,
    sans: SharedString,
    mono: SharedString,
    cx: &App,
) -> Option<AnyElement> {
    (title.is_some() || subtitle.is_some()).then(|| {
        div()
            .flex_row_dir(cx)
            .items_center()
            .justify_between()
            .gap(gap)
            .when_some(title, |el, t| {
                el.child(
                    div()
                        .font_family(sans)
                        .text_size(title_size)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child(t),
                )
            })
            .when_some(subtitle, |el, s| {
                el.child(
                    div()
                        .font_family(mono)
                        .text_size(sub_size)
                        .text_color(muted)
                        .child(s),
                )
            })
            .into_any_element()
    })
}
