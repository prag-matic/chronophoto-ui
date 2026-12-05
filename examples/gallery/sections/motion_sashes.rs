//! Motion primitives and sash animation specimen section.

use std::time::Instant;

use chronophoto_ui::components::actions::GridCellButton;
use chronophoto_ui::components::feedback::Spinner;
use chronophoto_ui::components::indicators::{GridBadge, GridProgressTrack, GridStatusDot};
use chronophoto_ui::components::layout::GridSectionHeader;
use chronophoto_ui::prelude::*;
use gpui_kit::{Context, relative};

use crate::GalleryApp;
use crate::specimen::{SpecimenMeta, SpecimenSection};

pub(crate) struct MotionSashesSpecimen;

impl SpecimenSection for MotionSashesSpecimen {
    fn meta(&self) -> SpecimenMeta {
        SpecimenMeta {
            id: "motion-sashes",
            title: "MOTION & SASHES",
            icon: IconName::Sparkles,
            count: None,
        }
    }

    fn render(&self, app: &GalleryApp, cx: &mut Context<GalleryApp>) -> AnyElement {
        let palette = cx.chrono().palette;
        let now = Instant::now();
        let pulse_val = app.pulse.intensity(now);
        let detent_val = app.motion.sash_detent_flash(now);
        let scalar_val = app.scalar.current() as f32;

        div()
            .border_1()
            .border_color(palette.surface_border.hsla())
            .flex()
            .flex_col()
            .child(
                GridSectionHeader::new("MOTION PRIMITIVES (DECAY PULSE & INTERPOLATED SCALAR)")
                    .tone(GridTone::Surface)
                    .trailing_badge(
                        GridBadge::new(format!("PULSE {:.2}", pulse_val)).tone(BadgeTone::Accent),
                    ),
            )
            .child(
                div()
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_2p5()
                    .child(
                        div()
                            .h(px(30.0))
                            .w_full()
                            .border_1()
                            .border_color(palette.surface_border.hsla())
                            .flex()
                            .items_stretch()
                            .child(
                                div().flex_1().min_w_0().h_full().child(
                                    GridCellButton::new("trigger-pulse")
                                        .icon(IconName::Zap)
                                        .label("TRIGGER PULSE & DETENT")
                                        .tone(GridTone::Primary)
                                        .border(CellBorder::End)
                                        .on_click(cx.listener(|app, _, _, cx| {
                                            app.trigger_pulse(cx);
                                        })),
                                ),
                            )
                            .child(
                                div().flex_1().min_w_0().h_full().child(
                                    GridCellButton::new("animate-sidebar")
                                        .icon(IconName::PanelLeft)
                                        .label("ANIMATE SIDEBAR")
                                        .tone(GridTone::Chrome)
                                        .on_click(cx.listener(|app, _, _, cx| {
                                            app.toggle_sidebar_preset(cx);
                                        })),
                                ),
                            ),
                    )
                    .child(
                        GridProgressTrack::new("motion-pulse-track")
                            .height(px(10.0))
                            .border_color(palette.surface_border.hsla())
                            .child(
                                div()
                                    .w(relative(pulse_val.clamp(0.0, 1.0)))
                                    .h_full()
                                    .bg(palette.accent.hsla()),
                            ),
                    )
                    .child(
                        GridProgressTrack::new("motion-scalar-track")
                            .height(px(10.0))
                            .border_color(palette.surface_border.hsla())
                            .child(
                                div()
                                    .w(relative(scalar_val.clamp(0.0, 1.0)))
                                    .h_full()
                                    .bg(palette.info.hsla()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .text_size(cx.chrono().typography.scale(TYPE_MICRO))
                                    .text_color(palette.surface_muted.hsla())
                                    .child(format!(
                                        "Pulse {:.2} · Scalar {:.2} · Detent flash {:.2}",
                                        pulse_val, scalar_val, detent_val
                                    )),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .child(
                                        GridStatusDot::new(palette.success.hsla())
                                            .id("motion-live-dot")
                                            .live(true)
                                            .label("SHUTTER READY"),
                                    )
                                    .child(Spinner::new("motion-shutter-spin").sm()),
                            ),
                    ),
            )
            .into_any_element()
    }
}
