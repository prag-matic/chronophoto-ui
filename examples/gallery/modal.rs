//! ModalPlate specimen for the gallery workbench.

use chronophoto_ui::components::actions::GridCellButton;
use chronophoto_ui::components::layout::GridKvRow;
use chronophoto_ui::components::overlays::{GridModalFooter, ModalBackdrop, ModalPlate};
use chronophoto_ui::prelude::*;
use gpui_kit::*;

use crate::GalleryApp;

impl GalleryApp {
    pub(crate) fn render_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = cx.chrono().palette;
        let entity_btn = cx.entity().clone();
        let entity_close = cx.entity().clone();
        ModalBackdrop::new(
            "calibration-modal",
            ModalPlate::new(px(440.0))
                .child(
                    div()
                        .text_size(cx.chrono().typography.scale(TYPE_DISPLAY))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(palette.chrome_text.hsla())
                        .child("Calibration Summary"),
                )
                .child(
                    div()
                        .child(GridKvRow::new("Theme", palette.name))
                        .child(
                            GridKvRow::new(
                                "UI Scale",
                                format!("{}%", (self.config.ui_scale * 100.0).round() as i32),
                            )
                            .flush_top(true),
                        )
                        .child(
                            GridKvRow::new("Direction", if self.rtl { "RTL" } else { "LTR" })
                                .flush_top(true),
                        ),
                )
                .footer(
                    GridModalFooter::new().child(
                        GridCellButton::new("modal-close")
                            .label("CLOSE")
                            .tone(GridTone::Primary)
                            .border(CellBorder::Start)
                            .on_click(move |_, _, cx| {
                                entity_btn.update(cx, |app, cx| {
                                    app.modal_open = false;
                                    cx.notify();
                                });
                            }),
                    ),
                ),
        )
        .on_close(move |_, cx| {
            entity_close.update(cx, |app, cx| {
                app.modal_open = false;
                cx.notify();
            });
        })
    }
}
