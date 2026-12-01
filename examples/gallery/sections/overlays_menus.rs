//! Overlays & menus specimen section (`AlertDialog`, `Sheet`, `Popover`, `ModalPlate`,
//! `ChronoDropdownMenu`, `ChronoContextMenuExt`, `CommandPalette`).

use chronophoto_ui::components::actions::{GridBoxedButton, GridCellButton};
use chronophoto_ui::components::indicators::GridBadge;
use chronophoto_ui::components::layout::{EmptyState, GridSectionHeader};
use chronophoto_ui::components::menus::{
    ChronoContextMenuExt as _, ChronoDropdownMenu as _, PopupMenuItem,
};
use chronophoto_ui::components::overlays::{
    AlertDialog, GridModalFooter, ModalPlate, Popover, PopoverAlign, Sheet, SheetSide,
};
use chronophoto_ui::prelude::*;
use gpui_kit::{Context, div, px};

use crate::GalleryApp;
use crate::specimen::{SpecimenMeta, SpecimenSection};
use crate::state::SpecimenStateMode;

pub(crate) struct OverlaysMenusSpecimen;

impl SpecimenSection for OverlaysMenusSpecimen {
    fn meta(&self) -> SpecimenMeta {
        SpecimenMeta {
            id: "overlays-menus",
            title: "OVERLAYS & MENUS",
            icon: IconName::Layers,
            count: Some(7),
        }
    }

    fn render(&self, app: &GalleryApp, cx: &mut Context<GalleryApp>) -> AnyElement {
        let palette = cx.chrono().palette;
        let disabled = app.specimen_state == SpecimenStateMode::Disabled;
        let empty = app.specimen_state == SpecimenStateMode::Empty;
        let entity_alert = cx.entity().clone();
        let entity_sheet = cx.entity().clone();
        let entity_sheet_btn = cx.entity().clone();

        div()
            .w_full()
            .border_1()
            .border_color(palette.chrome_border.hsla())
            .bg(palette.surface_bg.hsla())
            .flex()
            .flex_col()
            .child(
                GridSectionHeader::new("OVERLAYS & MENUS")
                    .tone(GridTone::Surface)
                    .trailing_badge(
                        GridBadge::new(app.specimen_state.label()).tone(BadgeTone::Accent),
                    ),
            )
            .child(if empty {
                EmptyState::new("overlays-empty", "NO OVERLAYS OPEN")
                    .description("Switch specimen state to NORM to inspect triggers.")
                    .into_any_element()
            } else {
                div()
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                GridBoxedButton::new("spec-open-modal")
                                    .label("MODAL PLATE")
                                    .disabled(disabled)
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.modal_open = true;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                GridBoxedButton::new("spec-open-alert")
                                    .label("ALERT DIALOG")
                                    .disabled(disabled)
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.spec.alert_open = true;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                GridBoxedButton::new("spec-open-sheet")
                                    .label("SHEET")
                                    .disabled(disabled)
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.spec.sheet_open = true;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Popover::new("spec-popover")
                                    .align(PopoverAlign::BottomStart)
                                    .arrow(true)
                                    .trigger(
                                        GridBoxedButton::new("spec-pop-btn")
                                            .label("POPOVER")
                                            .disabled(disabled),
                                    )
                                    .content(|_, _, _| {
                                        div().p_2().child("Popover calibration surface")
                                    }),
                            )
                            .child(
                                GridBoxedButton::new("spec-dd-menu")
                                    .label("DROPDOWN MENU")
                                    .disabled(disabled)
                                    .dropdown_menu(|m, _, _| {
                                        m.item(PopupMenuItem::new("Export DNG"))
                                            .item(PopupMenuItem::new("Inspect EXIF"))
                                    }),
                            )
                            .child(
                                GridBoxedButton::new("spec-open-palette")
                                    .label("PALETTE (CTRL+K)")
                                    .disabled(disabled)
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.palette_open = true;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .id("spec-ctx-surface")
                            .p_2()
                            .bg(palette.chrome_elevated.hsla())
                            .border_1()
                            .border_color(palette.surface_border.hsla())
                            .cursor_pointer()
                            .chrono_context_menu(|m, _, _| {
                                m.item(PopupMenuItem::new("Copy Frame ID"))
                                    .item(PopupMenuItem::new("Flag Negative"))
                            })
                            .child(
                                div()
                                    .text_size(cx.chrono().typography.scale(TYPE_MICRO))
                                    .text_color(palette.surface_muted.hsla())
                                    .child("Right-click here for ChronoContextMenuExt specimen."),
                            ),
                    )
                    .child(
                        ModalPlate::new(px(420.0)).child(
                            div()
                                .text_size(cx.chrono().typography.scale(TYPE_MICRO))
                                .text_color(palette.chrome_muted.hsla())
                                .child("Inline ModalPlate preview · AlertDialog and Sheet mount when triggered."),
                        ),
                    )
                    .child(
                        AlertDialog::new("spec-alert-dialog")
                            .open(app.spec.alert_open)
                            .title("DELETE NEGATIVE?")
                            .description("This removes the raw scan from the catalog.")
                            .destructive(true)
                            .on_close(move |_, cx| {
                                entity_alert.update(cx, |app, cx| {
                                    app.spec.alert_open = false;
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        Sheet::new("spec-side-sheet")
                            .side(SheetSide::End)
                            .size(px(320.0))
                            .open(app.spec.sheet_open)
                            .title("EXIF INSPECTOR")
                            .footer(
                                GridModalFooter::new().child(
                                    GridCellButton::new("spec-sheet-close")
                                        .label("DONE")
                                        .tone(GridTone::Primary)
                                        .border(CellBorder::Start)
                                        .on_click(move |_, _, cx| {
                                            entity_sheet_btn.update(cx, |app, cx| {
                                                app.spec.sheet_open = false;
                                                cx.notify();
                                            });
                                        }),
                                ),
                            )
                            .on_close(move |_, cx| {
                                entity_sheet.update(cx, |app, cx| {
                                    app.spec.sheet_open = false;
                                    cx.notify();
                                });
                            }),
                    )
                    .into_any_element()
            })
            .into_any_element()
    }
}
