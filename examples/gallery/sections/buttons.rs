//! Grid cell button and boxed button matrix specimen section.

use chronophoto_ui::components::actions::{
    GridBoxedButton, GridCellButton, Link, SegmentItem, SegmentedControl, SegmentedSelectionMode,
    ToggleButton,
};
use chronophoto_ui::components::indicators::GridBadge;
use chronophoto_ui::components::layout::GridSectionHeader;
use chronophoto_ui::prelude::*;
use gpui_kit::{Context, FontWeight, div, px};

use crate::GalleryApp;
use crate::specimen::{SpecimenMeta, SpecimenSection};

pub(crate) struct ButtonsSpecimen;

impl SpecimenSection for ButtonsSpecimen {
    fn meta(&self) -> SpecimenMeta {
        SpecimenMeta {
            id: "buttons",
            title: "CELL BUTTONS",
            icon: IconName::MousePointer,
            count: Some(5),
        }
    }

    fn render(&self, app: &GalleryApp, cx: &mut Context<GalleryApp>) -> AnyElement {
        let palette = cx.chrono().palette;
        let micro = cx.chrono().typography.scale(TYPE_MICRO);
        let tones = [
            ("Surface", GridTone::Surface),
            ("SurfaceSubtle", GridTone::SurfaceSubtle),
            ("Chrome", GridTone::Chrome),
            ("Primary", GridTone::Primary),
            ("Danger", GridTone::Danger),
        ];
        let borders = [
            ("NONE", CellBorder::None),
            ("START", CellBorder::Start),
            ("END", CellBorder::End),
            ("BOTH", CellBorder::Both),
        ];

        let e1 = cx.entity();
        let e2 = e1.clone();
        let e3 = e1.clone();
        let header_row = div()
            .h(px(26.0))
            .w_full()
            .bg(palette.surface_header_bg.hsla())
            .border_b_1()
            .border_color(palette.surface_border.hsla())
            .flex_row_dir(cx)
            .items_stretch()
            .child(
                div()
                    .w(px(136.0))
                    .flex_shrink_0()
                    .px_3()
                    .border_e(px(1.0), cx)
                    .border_color(palette.surface_border.hsla())
                    .flex()
                    .items_center()
                    .text_size(micro)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(palette.surface_muted.hsla())
                    .child("TONE"),
            )
            .children(borders.into_iter().map(|(label, _)| {
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .px_3()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(micro)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(palette.surface_muted.hsla())
                    .child(label)
            }));

        let mut rows = Vec::new();
        for (row_idx, (tone_name, tone)) in tones.into_iter().enumerate() {
            let mut cells = Vec::new();
            for (col_idx, (border_name, border)) in borders.into_iter().enumerate() {
                cells.push(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .px_3()
                        .flex()
                        .items_stretch()
                        .child(
                            GridCellButton::new(("cell-btn", row_idx * 4 + col_idx))
                                .icon(IconName::Plus)
                                .label(border_name)
                                .tooltip(format!("{tone_name} / {border_name}"))
                                .tone(tone)
                                .border(border)
                                .w_full()
                                .on_click(cx.listener(move |app, _, _, cx| {
                                    app.record_action(
                                        format!("Clicked {tone_name} ({border_name}) cell"),
                                        cx,
                                    );
                                })),
                        ),
                );
            }
            rows.push(
                div()
                    .h(px(32.0))
                    .w_full()
                    .border_b_1()
                    .border_color(palette.surface_border.hsla())
                    .flex_row_dir(cx)
                    .items_stretch()
                    .child(
                        div()
                            .w(px(136.0))
                            .flex_shrink_0()
                            .px_3()
                            .bg(palette.surface_header_bg.hsla())
                            .border_e(px(1.0), cx)
                            .border_color(palette.surface_border.hsla())
                            .flex()
                            .items_center()
                            .text_size(micro)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(palette.surface_muted.hsla())
                            .child(tone_name),
                    )
                    .children(cells),
            );
        }

        let boxed = tones
            .into_iter()
            .enumerate()
            .map(|(idx, (tone_name, tone))| {
                GridBoxedButton::new(("boxed-btn", idx))
                    .icon(IconName::Sparkles)
                    .label(format!("Boxed {tone_name}"))
                    .tone(tone)
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.record_action(format!("Clicked Boxed {tone_name} button"), cx);
                    }))
            });

        div()
            .w_full()
            .bg(palette.surface_bg.hsla())
            .border_1()
            .border_color(palette.surface_border.hsla())
            .flex()
            .flex_col()
            .child(
                GridSectionHeader::new("GRID CELL BUTTONS (TONE x BORDER)")
                    .tone(GridTone::Surface)
                    .trailing_badge(GridBadge::new("5 x 4").tone(BadgeTone::Neutral)),
            )
            .child(header_row)
            .children(rows)
            .child(
                div()
                    .p_3()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .children(boxed),
            )
            .child(
                div()
                    .px_3()
                    .pb_3()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(
                        ToggleButton::new("gal-toggle")
                            .icon(IconName::LayoutGrid)
                            .label("Grid Overlay")
                            .pressed(app.spec.toggle_pressed)
                            .on_change(move |next, _, _, cx| {
                                e1.update(cx, |app, cx| {
                                    app.spec.toggle_pressed = next;
                                    app.record_action("Toggled Grid Overlay", cx);
                                });
                            }),
                    )
                    .child(
                        SegmentedControl::new("gal-seg")
                            .selection_mode(SegmentedSelectionMode::Single)
                            .items([
                                SegmentItem::new("grid", "Grid"),
                                SegmentItem::new("list", "List"),
                                SegmentItem::new("strip", "Strip"),
                            ])
                            .selected_index(Some(app.spec.segmented_idx))
                            .on_select(move |idx, _, cx| {
                                e2.update(cx, |app, cx| {
                                    app.spec.segmented_idx = idx;
                                    app.record_action(format!("Selected segment {idx}"), cx);
                                });
                            }),
                    )
                    .child(
                        Link::new("gal-link")
                            .label("Release notes")
                            .href("https://example.com/notes")
                            .external(true)
                            .on_activate(move |_, _, cx| {
                                e3.update(cx, |app, cx| {
                                    app.record_action("Activated Link", cx);
                                });
                            }),
                    ),
            )
            .into_any_element()
    }
}
