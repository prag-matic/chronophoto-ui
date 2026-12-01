//! Grid cell button and boxed button matrix specimen section.

use chronophoto_ui::components::actions::{GridBoxedButton, GridCellButton};
use chronophoto_ui::components::indicators::GridBadge;
use chronophoto_ui::components::layout::GridSectionHeader;
use chronophoto_ui::prelude::*;
use gpui_kit::Context;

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

    fn render(&self, _app: &GalleryApp, cx: &mut Context<GalleryApp>) -> AnyElement {
        let palette = cx.chrono().palette;
        let tones = [
            ("Surface", GridTone::Surface),
            ("SurfaceSubtle", GridTone::SurfaceSubtle),
            ("Chrome", GridTone::Chrome),
            ("Primary", GridTone::Primary),
            ("Danger", GridTone::Danger),
        ];
        let borders = [
            ("None", CellBorder::None),
            ("Start", CellBorder::Start),
            ("End", CellBorder::End),
            ("Both", CellBorder::Both),
        ];

        let mut rows = Vec::new();
        for (row_idx, (tone_name, tone)) in tones.into_iter().enumerate() {
            let mut cells = Vec::new();
            for (col_idx, (border_name, border)) in borders.into_iter().enumerate() {
                cells.push(
                    GridCellButton::new(("cell-btn", row_idx * 4 + col_idx))
                        .icon(IconName::Plus)
                        .label(border_name)
                        .tooltip(format!("{tone_name} / {border_name}"))
                        .tone(tone)
                        .border(border)
                        .on_click(cx.listener(move |app, _, _, cx| {
                            app.record_action(
                                format!("Clicked {tone_name} ({border_name}) cell"),
                                cx,
                            );
                        })),
                );
            }
            rows.push(
                div()
                    .h(px(32.0))
                    .when(row_idx + 1 < tones.len(), |el| {
                        el.border_b_1().border_color(palette.surface_border.hsla())
                    })
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .w(px(120.0))
                            .px_2()
                            .text_size(cx.chrono().typography.scale(TYPE_MICRO))
                            .text_color(palette.surface_muted.hsla())
                            .child(tone_name),
                    )
                    .children(cells),
            );
        }

        let mut boxed = Vec::new();
        for (idx, (tone_name, tone)) in tones.into_iter().enumerate() {
            boxed.push(
                GridBoxedButton::new(("boxed-btn", idx))
                    .icon(IconName::Sparkles)
                    .label(format!("Boxed {tone_name}"))
                    .tone(tone)
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.record_action(format!("Clicked Boxed {tone_name} button"), cx);
                    })),
            );
        }

        div()
            .border_1()
            .border_color(palette.surface_border.hsla())
            .flex()
            .flex_col()
            .child(
                GridSectionHeader::new("GRID CELL BUTTONS (TONE x BORDER)")
                    .tone(GridTone::Surface)
                    .trailing_badge(GridBadge::new("5 x 4").tone(BadgeTone::Neutral)),
            )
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
            .into_any_element()
    }
}
