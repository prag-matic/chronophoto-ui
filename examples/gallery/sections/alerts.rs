//! Alert banner specimen section.

use chronophoto_ui::components::actions::GridCellButton;
use chronophoto_ui::components::indicators::{AlertBanner, GridBadge};
use chronophoto_ui::components::layout::GridSectionHeader;
use chronophoto_ui::prelude::*;
use gpui_kit::Context;

use crate::GalleryApp;
use crate::specimen::{SpecimenMeta, SpecimenSection};

pub(crate) struct AlertsSpecimen;

impl SpecimenSection for AlertsSpecimen {
    fn meta(&self) -> SpecimenMeta {
        SpecimenMeta {
            id: "alerts",
            title: "ALERT BANNERS",
            icon: IconName::TriangleAlert,
            count: Some(3),
        }
    }

    fn render(&self, _app: &GalleryApp, cx: &mut Context<GalleryApp>) -> AnyElement {
        let palette = cx.chrono().palette;
        div()
            .border_1()
            .border_color(palette.surface_border.hsla())
            .flex()
            .flex_col()
            .child(
                GridSectionHeader::new("ALERT BANNERS (ALL TONES)")
                    .tone(GridTone::Surface)
                    .trailing_badge(GridBadge::new("3 TONES").tone(BadgeTone::Accent)),
            )
            .child(
                div()
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        AlertBanner::new(
                            "alert-danger",
                            "Archive checksum mismatch — verification failed.",
                        )
                        .tone(AlertTone::Danger)
                        .on_surface(true)
                        .tooltip("Re-run SHA-256 verification to recover")
                        .action_cell(
                            GridCellButton::new("alert-danger-action")
                                .icon(IconName::RotateCcw)
                                .label("RETRY CHECK")
                                .on_click(cx.listener(|app, _, _, cx| {
                                    app.record_action("Re-ran archive checksum check", cx);
                                })),
                        ),
                    )
                    .child(
                        AlertBanner::new(
                            "alert-success",
                            "All palette contrast checks passed (WCAG AA).",
                        )
                        .tone(AlertTone::Success)
                        .on_surface(true)
                        .action_cell(
                            GridCellButton::new("alert-success-action")
                                .icon(IconName::X)
                                .label("DISMISS")
                                .on_click(cx.listener(|app, _, _, cx| {
                                    app.record_action("Dismissed verification notice", cx);
                                })),
                        ),
                    )
                    .child(
                        AlertBanner::new(
                            "alert-accent",
                            "Theme and scale updates synchronize across all open windows.",
                        )
                        .tone(AlertTone::Accent)
                        .on_surface(true)
                        .action_cell(
                            GridCellButton::new("alert-accent-action")
                                .icon(IconName::X)
                                .label("DISMISS")
                                .on_click(cx.listener(|app, _, _, cx| {
                                    app.record_action("Dismissed window sync notice", cx);
                                })),
                        ),
                    ),
            )
            .into_any_element()
    }
}
