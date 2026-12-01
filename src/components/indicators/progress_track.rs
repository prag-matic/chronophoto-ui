//! Square-ended recessed progress and meter track component with `Role::ProgressIndicator`.

use std::time::Duration;

use gpui_kit::base::{LayoutDirection, LogicalStyledExt as _, StyledExt as _, TestSupportExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::components::shared::GridTone;
use crate::theme::ChronoAppExt;

/// Recessed `0px`-radius progress / meter track (`track_bg`) with a `1px` outer border,
/// controlled or indeterminate progress bar, and optional multi-segment `ParentElement` children.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::indicators::GridProgressTrack;
///
/// let bar = GridProgressTrack::new("upload-progress")
///     .min(0.0)
///     .max(100.0)
///     .value(42.0)
///     .tone(GridTone::Primary)
///     .accessibility_label("Upload progress");
/// let _styled = bar.h(px(10.0));
/// ```
#[derive(IntoElement)]
pub struct GridProgressTrack {
    id: ElementId,
    style: StyleRefinement,
    height: Pixels,
    tone: GridTone,
    border_color: Option<Hsla>,
    fill_color: Option<Hsla>,
    min: f32,
    max: f32,
    value: Option<f32>,
    indeterminate: bool,
    accessibility_label: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl GridProgressTrack {
    /// Creates a new [`GridProgressTrack`] with `id` and default `6px` height.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            height: px(6.0),
            tone: GridTone::Primary,
            border_color: None,
            fill_color: None,
            min: 0.0,
            max: 100.0,
            value: None,
            indeterminate: false,
            accessibility_label: None,
            children: Vec::new(),
        }
    }

    /// Sets the unscaled track height (scaled by `ui_scale` during render).
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }

    /// Sets the semantic tone used for default fill and border colors.
    pub fn tone(mut self, tone: GridTone) -> Self {
        self.tone = tone;
        self
    }

    /// Overrides the `1px` border color around the track.
    pub fn border_color(mut self, color: Hsla) -> Self {
        self.border_color = Some(color);
        self
    }

    /// Overrides the progress fill bar color.
    pub fn fill_color(mut self, color: Hsla) -> Self {
        self.fill_color = Some(color);
        self
    }

    /// Sets the minimum numeric bound (default `0.0`).
    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }

    /// Sets the maximum numeric bound (default `100.0`).
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    /// Sets the controlled progress value (clamped to `min..=max` when rendered).
    pub fn value(mut self, value: f32) -> Self {
        self.value = Some(value);
        self
    }

    /// Enables indeterminate progress mode (`cx.reduce_motion()` settles statically).
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Sets an accessible label for screen readers.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl Styled for GridProgressTrack {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for GridProgressTrack {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GridProgressTrack {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_rtl = LayoutDirection::global(cx).is_rtl();
        let reduce_motion = cx.reduce_motion();
        let (palette, track_height) = {
            let chrono = cx.chrono();
            (chrono.palette, chrono.typography.scale(self.height))
        };

        let border_col = self
            .border_color
            .unwrap_or_else(|| self.tone.border_color(&palette));
        let fill_col = self.fill_color.unwrap_or_else(|| match self.tone {
            GridTone::Danger => palette.danger.hsla(),
            GridTone::Surface | GridTone::SurfaceSubtle => palette.info.hsla(),
            GridTone::Chrome | GridTone::Primary => palette.accent.hsla(),
        });

        let (min_val, max_val) = if self.max > self.min {
            (self.min, self.max)
        } else {
            (self.min, self.min + 100.0)
        };
        let clamped_value = self.value.map(|v| v.clamp(min_val, max_val));
        let ratio = clamped_value
            .map(|v| ((v - min_val) / (max_val - min_val)).clamp(0.0, 1.0))
            .unwrap_or(0.0);
        let pct_label = format!("{}%", (ratio * 100.0).round() as i32);

        let has_children = !self.children.is_empty();
        let indeterminate_bar = (!has_children && self.indeterminate).then(|| {
            let bar = div().h_full().w(relative(0.35)).bg(fill_col);
            if reduce_motion {
                bar.into_any_element()
            } else {
                let anim_id = (self.id.clone(), "indeterminate");
                bar.with_animation(
                    anim_id,
                    Animation::new(Duration::from_millis(1200)).repeat(),
                    move |el, delta| {
                        let offset = relative(-0.35 + delta * 1.35);
                        if is_rtl { el.mr(offset) } else { el.ml(offset) }
                    },
                )
                .into_any_element()
            }
        });

        div()
            .id(self.id)
            .role(Role::ProgressIndicator)
            .when_some(self.accessibility_label, |el, label| el.aria_label(label))
            .aria_min_numeric_value(f64::from(min_val))
            .aria_max_numeric_value(f64::from(max_val))
            .when(!self.indeterminate, |el| {
                el.when_some(clamped_value, |el, val| {
                    el.aria_numeric_value(f64::from(val)).aria_value(pct_label)
                })
            })
            .h(track_height)
            .w_full()
            .bg(palette.track_bg.hsla())
            .border_1()
            .border_color(border_col)
            .flex_row_dir(cx)
            .when(!has_children && self.indeterminate && reduce_motion, |el| {
                el.justify_center()
            })
            .overflow_hidden()
            .when(has_children, |el| el.children(self.children))
            .when_some(indeterminate_bar, |el, bar| el.child(bar))
            .when(
                !has_children && !self.indeterminate && clamped_value.is_some(),
                |el| el.child(div().h_full().w(relative(ratio)).bg(fill_col)),
            )
            .refine_style(&self.style)
            .test_support()
    }
}
