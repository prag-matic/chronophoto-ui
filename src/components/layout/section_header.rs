//! Modular grid section header bar with `1px` bottom rule.

use gpui_kit::base::{LogicalStyledExt, StyledExt as _, TestSupportExt as _};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::indicators::GridBadge;
use crate::components::shared::{GridTone, resolve_mono_font};
use crate::theme::ChronoAppExt;

enum HeaderTrailing {
    Badge(Box<GridBadge>),
    Custom(AnyElement),
}

/// `28px` (minimum) modular grid section header bar with `1px` bottom rule.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::layout::GridSectionHeader;
///
/// let header = GridSectionHeader::new("CALIBRATION")
///     .id("cal-header")
///     .tone(GridTone::Chrome)
///     .mt_1();
/// let _ = header;
/// ```
#[derive(IntoElement)]
pub struct GridSectionHeader {
    id: Option<ElementId>,
    style: StyleRefinement,
    title: SharedString,
    tone: GridTone,
    trailing: Option<HeaderTrailing>,
}

impl GridSectionHeader {
    /// Creates a new [`GridSectionHeader`] with the given `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            title: title.into(),
            tone: GridTone::Chrome,
            trailing: None,
        }
    }

    /// Assigns an optional element ID (enabling `test-support` snapshots).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the surface polarity tone.
    pub fn tone(mut self, tone: GridTone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets an optional right-aligned trailing element (padded from the right edge).
    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(HeaderTrailing::Custom(trailing.into_any_element()));
        self
    }

    /// Sets a flush full-height right-hand [`GridBadge`] cell separated by a `1px` vertical rule.
    pub fn trailing_badge(mut self, badge: GridBadge) -> Self {
        self.trailing = Some(HeaderTrailing::Badge(Box::new(badge)));
        self
    }
}

impl Styled for GridSectionHeader {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for GridSectionHeader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let header_token = chrono.tokens.typography.header;
        let text_size = chrono.typography.scale_token(header_token);
        let header_height = chrono
            .typography
            .scale(chrono.tokens.chrome.section_header_height);
        let h_pad = chrono.tokens.spacing.md;
        let mono = resolve_mono_font(cx);

        let bg = self.tone.header_bg(palette);
        let border_col = self.tone.border_color(palette);
        let fg = self.tone.muted_fg(palette);

        let trailing_el = self.trailing.map(|t| match t {
            HeaderTrailing::Badge(badge) => (*badge).into_flush_cell(border_col, cx),
            HeaderTrailing::Custom(el) => div()
                .h_full()
                .pe(h_pad, cx)
                .flex_row_dir(cx)
                .items_center()
                .child(el)
                .into_any_element(),
        });

        let root = div()
            .min_h(header_height)
            .w_full()
            .bg(bg)
            .border_b_1()
            .border_color(border_col)
            .flex_row_dir(cx)
            .items_stretch()
            .justify_between()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px(h_pad)
                    .py_1()
                    .flex_row_dir(cx)
                    .items_center()
                    .font_family(mono)
                    .text_size(text_size)
                    .line_height(relative(header_token.line_height))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(fg)
                    .child(div().min_w_0().truncate().child(self.title)),
            )
            .when_some(trailing_el, |el, right| el.child(right))
            .refine_style(&self.style);

        if let Some(id) = self.id {
            root.id(id).test_support().into_any_element()
        } else {
            root.into_any_element()
        }
    }
}
