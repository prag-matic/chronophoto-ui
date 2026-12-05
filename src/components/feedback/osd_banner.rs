//! Non-interactive transient [`OsdBanner`] readout plate with [`Presence`] fade transitions.

use std::time::Duration;

use gpui_kit::base::{
    LayoutDirection, LogicalStyledExt as _, Presence, StyledExt as _, Transition,
};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::components::shared::{
    AlertTone, LayerPriority, apply_shadow_for_palette, resolve_mono_font,
};
use crate::theme::ChronoAppExt;

/// Viewport corner placement for [`OsdBanner`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum OsdPosition {
    /// Leading top corner (`top-left` in LTR, `top-right` in RTL).
    #[default]
    TopStart,
    /// Trailing top corner (`top-right` in LTR, `top-left` in RTL).
    TopEnd,
    /// Leading bottom corner (`bottom-left` in LTR, `bottom-right` in RTL).
    BottomStart,
    /// Trailing bottom corner (`bottom-right` in LTR, `bottom-left` in RTL).
    BottomEnd,
}

/// Non-interactive `0px` instrument readout banner for transient status messages
/// (e.g., playback state, volume, rate, or mode changes) at [`LayerPriority::TOAST`].
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::feedback::{OsdBanner, OsdPosition};
///
/// let osd = OsdBanner::new("osd-play", "PLAY")
///     .icon(IconName::Play)
///     .value("00:14:22")
///     .position(OsdPosition::TopStart)
///     .visible(true);
/// let _ = osd;
/// ```
#[derive(IntoElement)]
pub struct OsdBanner {
    id: ElementId,
    style: StyleRefinement,
    label: SharedString,
    value: Option<SharedString>,
    icon: Option<Icon>,
    tone: AlertTone,
    position: OsdPosition,
    visible: bool,
    inset: Option<Pixels>,
}

impl OsdBanner {
    /// Creates a new [`OsdBanner`] with `id` and `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            label: label.into(),
            value: None,
            icon: None,
            tone: AlertTone::Info,
            position: OsdPosition::TopStart,
            visible: true,
            inset: None,
        }
    }

    /// Sets an optional monospace value readout next to `label`.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Sets a leading icon from `IconName` or any [`Into<Icon>`].
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Sets the semantic accent bar tone (defaults to [`AlertTone::Info`]).
    pub fn tone(mut self, tone: AlertTone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets the corner placement inside the parent container (defaults to [`OsdPosition::TopStart`]).
    pub fn position(mut self, position: OsdPosition) -> Self {
        self.position = position;
        self
    }

    /// Controls visibility via [`Presence`] enter/exit fade transitions (defaults to `true`).
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Overrides the corner inset distance (defaults to `16px` scaled by `ui_scale`).
    pub fn inset(mut self, inset: Pixels) -> Self {
        self.inset = Some(inset);
        self
    }
}

impl Styled for OsdBanner {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for OsdBanner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let reduce_motion = cx.reduce_motion();
        let fade_ms = if reduce_motion { 0 } else { 120 };
        let sample = Presence::new((self.id.clone(), "presence"), self.visible)
            .transition(Transition::new(Duration::from_millis(fade_ms)))
            .sample(window, cx);
        if !self.visible && sample.progress <= 0.001 {
            return div().into_any_element();
        }

        let chrono = cx.chrono();
        let palette = chrono.palette;
        let mono = resolve_mono_font(cx);
        let inset = chrono.typography.scale(self.inset.unwrap_or(px(16.0)));
        let bar_w = chrono.typography.scale(px(3.0));
        let icon_sz = chrono.typography.scale(px(14.0));
        let text_sz = chrono
            .typography
            .scale_token(chrono.tokens.typography.row_primary);
        let val_sz = chrono.typography.scale_token(chrono.tokens.typography.body);
        let pad_x = chrono.typography.scale(chrono.tokens.spacing.md);
        let pad_y = chrono.typography.scale(chrono.tokens.spacing.xs);
        let accent = self.tone.accent_color(&palette);

        let plate = div()
            .id(self.id)
            .flex_row_dir(cx)
            .items_center()
            .gap(chrono.tokens.spacing.sm)
            .bg(palette.popover_bg.hsla())
            .border_1()
            .border_color(palette.chrome_border.hsla())
            .rounded(chrono.tokens.radii.badge)
            .pe(pad_x, cx)
            .py(pad_y)
            .opacity(sample.progress.clamp(0.0, 1.0))
            .map(|el| apply_shadow_for_palette(el, &palette))
            .child(div().w(bar_w).self_stretch().bg(accent))
            .when_some(self.icon, |el, icon| {
                el.child(icon.size(icon_sz).text_color(accent))
            })
            .child(
                div()
                    .font_family(mono.clone())
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(text_sz)
                    .text_color(palette.chrome_text.hsla())
                    .child(self.label),
            )
            .when_some(self.value, |el, val| {
                el.child(
                    div()
                        .font_family(mono)
                        .text_size(val_sz)
                        .text_color(palette.chrome_muted.hsla())
                        .child(val),
                )
            })
            .refine_style(&self.style);

        let is_top = matches!(self.position, OsdPosition::TopStart | OsdPosition::TopEnd);
        let is_start = matches!(
            self.position,
            OsdPosition::TopStart | OsdPosition::BottomStart
        );
        let place_left = if rtl { !is_start } else { is_start };

        deferred(
            div()
                .absolute()
                .when(is_top, |el| el.top(inset))
                .when(!is_top, |el| el.bottom(inset))
                .when(place_left, |el| el.left(inset))
                .when(!place_left, |el| el.right(inset))
                .child(plate),
        )
        .with_priority(LayerPriority::TOAST)
        .into_any_element()
    }
}
