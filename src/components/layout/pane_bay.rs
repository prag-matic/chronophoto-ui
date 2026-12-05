//! Recessed gutter bay ([`PaneBay`]) and framed plate ([`PanePlate`]) for separating
//! adjacent workspace regions (e.g. sidebar + `DataTable`) without competing hairlines.

use gpui_kit::base::{LogicalStyledExt as _, StyledExt as _, TestSupportExt as _};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::palette::ThemeBackdrop;
use crate::theme::ChronoAppExt;

/// Background tone for [`PaneBay`] recessed channels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PaneBayTone {
    /// Deep structural chrome ground (`chrome_bg`, `#141311`).
    #[default]
    Chrome,
    /// Deeper recessed track ground (`track_bg`, `#0d0c0b`).
    Recessed,
}

/// Surface tone for [`PanePlate`] containers hosted inside a [`PaneBay`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PanePlateTone {
    /// Primary work surface (`surface_bg` + `surface_border`).
    #[default]
    Surface,
    /// Work surface on opaque themes, or `ChromeElevated` under Mica / MicaAlt translucency.
    AdaptiveSurface,
    /// Elevated structural rail (`chrome_elevated` + `chrome_border`).
    ChromeElevated,
    /// Base structural chrome (`chrome_bg` + `chrome_border`).
    Chrome,
}

/// Workspace bay that separates child [`PanePlate`]s with a recessed `8px` (`spacing.sm`)
/// gutter and optional outer inset padding, eliminating touching double-borders.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::layout::{PaneBay, PanePlate, PanePlateTone};
///
/// let bay = PaneBay::new("workspace-bay")
///     .child(PanePlate::new("sidebar-plate").tone(PanePlateTone::ChromeElevated).w(px(220.0)))
///     .child(PanePlate::new("table-plate").flex_1());
/// let _ = bay;
/// ```
#[derive(IntoElement)]
pub struct PaneBay {
    id: ElementId,
    style: StyleRefinement,
    axis: Axis,
    tone: PaneBayTone,
    gutter: Option<Pixels>,
    inset: bool,
    top_inset: bool,
    children: Vec<AnyElement>,
}

impl PaneBay {
    /// Creates a horizontal [`PaneBay`] with `spacing.sm` (`8px`) gutter and inset padding.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            axis: Axis::Horizontal,
            tone: PaneBayTone::Chrome,
            gutter: None,
            inset: true,
            top_inset: true,
            children: Vec::new(),
        }
    }

    /// Sets the layout axis (`Axis::Horizontal` is RTL-aware via `flex_row_dir`).
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// Sets the recessed channel background tone.
    pub fn tone(mut self, tone: PaneBayTone) -> Self {
        self.tone = tone;
        self
    }

    /// Overrides the unscaled gutter width between plates (defaults to `tokens.spacing.sm`).
    pub fn gutter(mut self, gutter: Pixels) -> Self {
        self.gutter = Some(gutter);
        self
    }

    /// Controls whether the bay applies outer padding matching the gutter (default `true`).
    pub fn inset(mut self, inset: bool) -> Self {
        self.inset = inset;
        self
    }

    /// Controls whether the top outer inset padding is applied when [`Self::inset`] is `true`
    /// (default `true`). Set `false` directly beneath a [`super::TitleBarVariant::Guttered`] titlebar.
    pub fn top_inset(mut self, top_inset: bool) -> Self {
        self.top_inset = top_inset;
        self
    }
}

impl Styled for PaneBay {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for PaneBay {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PaneBay {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (bg, default_gap) = {
            let chrono = cx.chrono();
            let bg = match self.tone {
                PaneBayTone::Chrome => chrono.palette.chrome_bg.hsla(),
                PaneBayTone::Recessed => chrono.palette.track_bg.hsla(),
            };
            (bg, chrono.tokens.spacing.sm)
        };
        let gap = self.gutter.unwrap_or(default_gap);

        div()
            .id(self.id)
            .size_full()
            .min_h_0()
            .min_w_0()
            .bg(bg)
            .gap(gap)
            .when(self.inset && self.top_inset, |el| el.p(gap))
            .when(self.inset && !self.top_inset, |el| el.px(gap).pb(gap))
            .when(self.axis == Axis::Horizontal, |el| el.flex_row_dir(cx))
            .when(self.axis == Axis::Vertical, |el| el.flex().flex_col())
            .children(self.children)
            .refine_style(&self.style)
            .test_support()
    }
}

/// Self-contained `0px` framed plate for hosting sidebars, tables, or inspectors inside [`PaneBay`].
#[derive(IntoElement)]
pub struct PanePlate {
    id: ElementId,
    style: StyleRefinement,
    tone: PanePlateTone,
    bordered: bool,
    children: Vec<AnyElement>,
}

impl PanePlate {
    /// Creates a new bordered [`PanePlate`] with [`PanePlateTone::Surface`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            tone: PanePlateTone::Surface,
            bordered: true,
            children: Vec::new(),
        }
    }

    /// Sets the plate surface and border palette role.
    pub fn tone(mut self, tone: PanePlateTone) -> Self {
        self.tone = tone;
        self
    }

    /// Controls whether the `1px` perimeter border is drawn (default `true`).
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }
}

impl Styled for PanePlate {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for PanePlate {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PanePlate {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (bg, border, radius) = {
            let chrono = cx.chrono();
            let resolved_tone = match self.tone {
                PanePlateTone::AdaptiveSurface => {
                    if chrono.palette.backdrop != ThemeBackdrop::Opaque {
                        PanePlateTone::ChromeElevated
                    } else {
                        PanePlateTone::Surface
                    }
                }
                other => other,
            };
            let (bg, border) = match resolved_tone {
                PanePlateTone::Surface | PanePlateTone::AdaptiveSurface => (
                    chrono.palette.surface_bg.hsla(),
                    chrono.palette.surface_border.hsla(),
                ),
                PanePlateTone::ChromeElevated => (
                    chrono.palette.chrome_elevated.hsla(),
                    chrono.palette.chrome_border.hsla(),
                ),
                PanePlateTone::Chrome => (
                    chrono.palette.chrome_bg.hsla(),
                    chrono.palette.chrome_border.hsla(),
                ),
            };
            (bg, border, chrono.tokens.radii.control)
        };

        div()
            .id(self.id)
            .size_full()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .bg(bg)
            .rounded(radius)
            .when(self.bordered, |el| el.border_1().border_color(border))
            .children(self.children)
            .refine_style(&self.style)
            .test_support()
    }
}

#[cfg(all(test, feature = "test-support"))]
mod tests {
    use super::{PaneBay, PanePlate, PanePlateTone};
    use crate::theme::apply_theme;
    use gpui_kit::base::{Root, test_support};
    use gpui_kit::{
        AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _,
        TestAppContext, Window, WindowAppearance, px,
    };

    #[gpui_kit::test]
    fn pane_bay_separates_plates_with_recessed_gutter(cx: &mut TestAppContext) {
        struct BayHarness;
        impl Render for BayHarness {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                PaneBay::new("test-bay")
                    .child(
                        PanePlate::new("side-plate")
                            .tone(PanePlateTone::ChromeElevated)
                            .w(px(200.0)),
                    )
                    .child(PanePlate::new("main-plate").flex_1())
            }
        }

        let (_, vcx) = cx.add_window_view(|window, cx| {
            crate::init(cx);
            apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
            let view = cx.new(|_| BayHarness);
            Root::new(view, window, cx)
        });

        vcx.update(|window, cx| {
            window.draw(cx).clear(cx);
            let bay = test_support::find(window, &[], &"test-bay".into())
                .unwrap()
                .bounds();
            let side = test_support::find(window, &[], &"side-plate".into())
                .unwrap()
                .bounds();
            let main = test_support::find(window, &[], &"main-plate".into())
                .unwrap()
                .bounds();
            assert_eq!(side.left() - bay.left(), px(8.0));
            assert_eq!(main.left() - side.right(), px(8.0));
            assert_eq!(bay.right() - main.right(), px(8.0));
        });
    }
}
