//! Temporal form controls specimen (`Calendar`, `DatePicker`, `TimeField`).

use chronophoto_ui::components::forms::{
    Calendar, DatePicker, FormField, HourCycle, TimeField, TimePrecision,
};
use chronophoto_ui::components::indicators::GridBadge;
use chronophoto_ui::components::layout::GridSectionHeader;
use chronophoto_ui::prelude::*;
use gpui_kit::{Context, div};

use crate::GalleryApp;
use crate::specimen::{SpecimenMeta, SpecimenSection};

pub(crate) struct TemporalFormsSpecimen;

impl SpecimenSection for TemporalFormsSpecimen {
    fn meta(&self) -> SpecimenMeta {
        SpecimenMeta {
            id: "temporal-forms",
            title: "TEMPORAL FORMS",
            icon: IconName::Calendar,
            count: Some(3),
        }
    }

    fn render(&self, app: &GalleryApp, cx: &mut Context<GalleryApp>) -> AnyElement {
        let palette = cx.chrono().palette;
        let entity_cal = cx.entity();
        let entity_dp = entity_cal.clone();
        let entity_tf = entity_cal.clone();

        div()
            .w_full()
            .border_1()
            .border_color(palette.chrome_border.hsla())
            .bg(palette.surface_bg.hsla())
            .flex()
            .flex_col()
            .child(
                GridSectionHeader::new("CALENDAR, DATE PICKER & TIME FIELD")
                    .tone(GridTone::Surface)
                    .trailing_badge(GridBadge::new("3").tone(BadgeTone::Neutral)),
            )
            .child(
                div()
                    .p_3()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .gap_4()
                    .child(
                        Calendar::new("gal-calendar")
                            .control_size(ControlSize::Sm)
                            .value(app.spec.calendar_val)
                            .on_change(move |next, _, cx| {
                                entity_cal.update(cx, |app, cx| {
                                    app.spec.calendar_val = next;
                                    app.record_action("Updated Calendar date", cx);
                                });
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .w(px(240.0))
                            .child(
                                FormField::new("Shoot Date").child(
                                    DatePicker::new("gal-date-picker")
                                        .value(app.spec.date_picker_val)
                                        .on_change(move |next, _, cx| {
                                            entity_dp.update(cx, |app, cx| {
                                                app.spec.date_picker_val = next;
                                                app.record_action("Updated DatePicker", cx);
                                            });
                                        }),
                                ),
                            )
                            .child(
                                FormField::new("Exposure Timestamp (24h ms)").child(
                                    TimeField::new("gal-time-field")
                                        .hour_cycle(HourCycle::H23)
                                        .precision(TimePrecision::Millisecond)
                                        .value(app.spec.time_val)
                                        .on_change(move |next, _, cx| {
                                            entity_tf.update(cx, |app, cx| {
                                                app.spec.time_val = next;
                                                cx.notify();
                                            });
                                        }),
                                ),
                            )
                            .child(
                                FormField::new("12h Clock").child(
                                    TimeField::new("gal-time-12h")
                                        .hour_cycle(HourCycle::H12)
                                        .precision(TimePrecision::Second)
                                        .value(app.spec.time_val),
                                ),
                            ),
                    ),
            )
            .into_any_element()
    }
}
