//! Badges, status dots, progress tracks, and typography specimens.

use chronophoto_ui::components::indicators::{
    GridBadge, GridProgressTrack, GridStatusDot, Tag, TagGroup, TagItem,
};
use chronophoto_ui::components::layout::{GridKvRow, GridSectionHeader};
use chronophoto_ui::prelude::*;
use gpui_kit::Context;

use crate::GalleryApp;
use crate::specimen::{SpecimenMeta, SpecimenSection};

pub(crate) struct BadgesStatusSpecimen;

impl SpecimenSection for BadgesStatusSpecimen {
    fn meta(&self) -> SpecimenMeta {
        SpecimenMeta {
            id: "badges-status",
            title: "BADGES & STATUS",
            icon: IconName::Tag,
            count: Some(5),
        }
    }

    fn render(&self, app: &GalleryApp, cx: &mut Context<GalleryApp>) -> AnyElement {
        let palette = cx.chrono().palette;
        let entity_sel = cx.entity();
        let entity_rem = entity_sel.clone();
        let tag_items: Vec<TagItem> = app
            .spec
            .tags
            .iter()
            .map(|(lbl, sel)| {
                TagItem::new(*lbl)
                    .tone(BadgeTone::Accent)
                    .selected(*sel)
                    .removable(true)
                    .dot(true)
            })
            .collect();
        let badge_tones = [
            ("NEUTRAL", BadgeTone::Neutral),
            ("MUTED", BadgeTone::Muted),
            ("ACCENT", BadgeTone::Accent),
            ("SUCCESS", BadgeTone::Success),
            ("DANGER", BadgeTone::Danger),
        ];
        let statuses = [
            (
                "dot-standby",
                "STANDBY",
                palette.accent.hsla(),
                "Calibration standby",
            ),
            (
                "dot-verified",
                "VERIFIED",
                palette.success.hsla(),
                "WCAG contrast verified",
            ),
            (
                "dot-syncing",
                "SYNCING",
                palette.info.hsla(),
                "Theme synchronization active",
            ),
            (
                "dot-fault",
                "FAULT",
                palette.danger.hsla(),
                "Backdrop check rejected",
            ),
        ];

        div()
            .border_1()
            .border_color(palette.surface_border.hsla())
            .flex()
            .flex_col()
            .child(GridSectionHeader::new("BADGES, STATUS & PROGRESS").tone(GridTone::Surface))
            .child(
                div()
                    .h(px(36.0))
                    .w_full()
                    .border_b_1()
                    .border_color(palette.surface_border.hsla())
                    .flex()
                    .items_stretch()
                    .children(
                        badge_tones
                            .into_iter()
                            .enumerate()
                            .map(|(idx, (label, tone))| {
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .h_full()
                                    .when(idx < 4, |el| {
                                        el.border_r_1().border_color(palette.surface_border.hsla())
                                    })
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(GridBadge::new(label).tone(tone))
                            }),
                    ),
            )
            .child(
                div()
                    .h(px(30.0))
                    .w_full()
                    .border_b_1()
                    .border_color(palette.surface_border.hsla())
                    .flex()
                    .items_stretch()
                    .children(statuses.into_iter().enumerate().map(
                        |(idx, (id, label, color, tip))| {
                            div()
                                .flex_1()
                                .min_w_0()
                                .h_full()
                                .when(idx < 3, |el| {
                                    el.border_r_1().border_color(palette.surface_border.hsla())
                                })
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    GridStatusDot::new(color)
                                        .id(id)
                                        .size(10.0)
                                        .label(label)
                                        .tooltip(tip),
                                )
                        },
                    )),
            )
            .child(
                div()
                    .p_3()
                    .border_b_1()
                    .border_color(palette.surface_border.hsla())
                    .child(
                        GridProgressTrack::new("specimen-segmented-progress")
                            .height(px(8.0))
                            .border_color(palette.surface_border.hsla())
                            .child(div().w(px(140.0)).h_full().bg(palette.success.hsla()))
                            .child(div().w(px(90.0)).h_full().bg(palette.accent.hsla()))
                            .child(div().w(px(45.0)).h_full().bg(palette.info.hsla())),
                    ),
            )
            .child(
                GridKvRow::new("DISPLAY TYPE", {
                    div()
                        .text_size(cx.chrono().typography.scale(TYPE_DISPLAY))
                        .text_color(palette.surface_text.hsla())
                        .child("Chronophotographic Interval Plate")
                })
                .tone(GridTone::Surface)
                .border_0(),
            )
            .child(
                GridKvRow::new("BODY TYPE", {
                    div()
                        .text_size(cx.chrono().typography.scale(TYPE_BODY))
                        .text_color(palette.surface_text.hsla())
                        .child("1px construction-grid rules & tabular monospace")
                })
                .tone(GridTone::Surface)
                .border_0()
                .border_t_1()
                .border_color(palette.surface_border.hsla()),
            )
            .child(
                GridKvRow::new("TAGS & CHIPS", {
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            Tag::new("gal-solo-tag", "ISO 400")
                                .tone(BadgeTone::Warning)
                                .dot(true)
                                .selected(true),
                        )
                        .child(
                            TagGroup::new("gal-tag-group")
                                .items(tag_items)
                                .on_select(move |idx, _, cx| {
                                    entity_sel.update(cx, |app, cx| {
                                        if let Some(entry) = app.spec.tags.get_mut(idx) {
                                            entry.1 = !entry.1;
                                        }
                                        cx.notify();
                                    });
                                })
                                .on_remove(move |idx, _, cx| {
                                    entity_rem.update(cx, |app, cx| {
                                        if idx < app.spec.tags.len() {
                                            app.spec.tags.remove(idx);
                                        }
                                        cx.notify();
                                    });
                                }),
                        )
                })
                .tone(GridTone::Surface)
                .border_0()
                .border_t_1()
                .border_color(palette.surface_border.hsla()),
            )
            .into_any_element()
    }
}
