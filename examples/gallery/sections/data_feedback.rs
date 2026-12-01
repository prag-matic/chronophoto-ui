//! Virtualized data and feedback specimen section (`DataTable`, `Tree`, `VirtualList`,
//! `Spinner`, `Skeleton`, `ToastCard`, `EmptyState`).

use chronophoto_ui::ChronoToastExt as _;
use chronophoto_ui::components::actions::GridBoxedButton;
use chronophoto_ui::components::data::{DataTable, Tree, VirtualList};
use chronophoto_ui::components::feedback::{Skeleton, Spinner, ToastCard, ToastItem};
use chronophoto_ui::components::indicators::{AlertBanner, GridBadge};
use chronophoto_ui::components::layout::{EmptyState, GridSectionHeader};
use chronophoto_ui::prelude::*;
use gpui_kit::{Context, div, px};

use crate::GalleryApp;
use crate::specimen::{SpecimenMeta, SpecimenSection};
use crate::state::SpecimenStateMode;

pub(crate) struct DataFeedbackSpecimen;

impl SpecimenSection for DataFeedbackSpecimen {
    fn meta(&self) -> SpecimenMeta {
        SpecimenMeta {
            id: "data-feedback",
            title: "DATA & FEEDBACK",
            icon: IconName::Activity,
            count: Some(7),
        }
    }

    fn render(&self, app: &GalleryApp, cx: &mut Context<GalleryApp>) -> AnyElement {
        let palette = cx.chrono().palette;
        let mode = app.specimen_state;

        let body: AnyElement = match mode {
            SpecimenStateMode::Empty => EmptyState::new("data-empty", "NO RECORDS IN ROLL")
                .description("Empty state specimen for DataTable / Tree / VirtualList.")
                .into_any_element(),
            SpecimenStateMode::Loading => div()
                .p_3()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(Spinner::new("spec-spin"))
                        .child(GridBadge::new("LOADING").tone(BadgeTone::Accent)),
                )
                .child(Skeleton::new("spec-skel-1").w(px(260.0)).h(px(12.0)))
                .child(Skeleton::lines("spec-skel-2", 2).w(px(180.0)))
                .into_any_element(),
            _ => {
                let disabled = mode == SpecimenStateMode::Disabled;
                let invalid = mode == SpecimenStateMode::Invalid;
                div()
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .when(invalid, |el| {
                        el.child(
                            AlertBanner::new(
                                "data-invalid",
                                "Validation failed: invalid frame checksum",
                            )
                            .tone(AlertTone::Danger),
                        )
                    })
                    .child(
                        div()
                            .h(px(130.0))
                            .child(DataTable::new(&app.spec.table_state).sm()),
                    )
                    .child(
                        div()
                            .flex_row_dir(cx)
                            .gap_3()
                            .child(
                                div()
                                    .flex_1()
                                    .h(px(120.0))
                                    .border_1()
                                    .border_color(palette.surface_border.hsla())
                                    .child(Tree::new(&app.spec.tree_state).id("spec-tree").sm()),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .h(px(120.0))
                                    .border_1()
                                    .border_color(palette.surface_border.hsla())
                                    .child(
                                        VirtualList::new(&app.spec.vlist_state)
                                            .id("spec-vlist")
                                            .sm()
                                            .selectable(true)
                                            .render_item(|ix, _, _, _, _| {
                                                div()
                                                    .px_2()
                                                    .child(format!("Frame #{:03}", ix + 1))
                                                    .into_any_element()
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(Spinner::new("spec-spin-idle"))
                            .child(
                                GridBoxedButton::new("spec-push-toast")
                                    .label("PUSH TOAST")
                                    .disabled(disabled)
                                    .on_click(cx.listener(|app, _, window, cx| {
                                        app.spec.toast_seq += 1;
                                        let seq = app.spec.toast_seq;
                                        cx.push_toast(
                                            window,
                                            ToastItem::new(
                                                format!("spec-live-toast-{seq}"),
                                                format!("Sample Toast #{seq}"),
                                            )
                                            .description("Pushed via ChronoToastExt::push_toast"),
                                        );
                                        app.record_action(format!("Pushed Toast #{seq}"), cx);
                                    })),
                            ),
                    )
                    .child(ToastCard::new(
                        ToastItem::new("spec-toast-card", "Export Complete")
                            .description("Exported 36 negatives to DNG"),
                    ))
                    .into_any_element()
            }
        };

        div()
            .w_full()
            .border_1()
            .border_color(palette.chrome_border.hsla())
            .bg(palette.surface_bg.hsla())
            .flex()
            .flex_col()
            .child(
                GridSectionHeader::new("DATA & FEEDBACK")
                    .tone(GridTone::Surface)
                    .trailing_badge(GridBadge::new(mode.label()).tone(BadgeTone::Neutral)),
            )
            .child(body)
            .into_any_element()
    }
}
