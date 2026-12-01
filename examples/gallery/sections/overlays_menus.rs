//! Overlays and menus specimen section (`Popover`, `Sheet`, `AlertDialog`, `CommandPalette`).

use chronophoto_ui::components::actions::GridBoxedButton;
use chronophoto_ui::components::indicators::GridBadge;
use chronophoto_ui::components::layout::{EmptyState, GridSectionHeader};
use chronophoto_ui::components::overlays::ModalPlate;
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
            count: Some(5),
        }
    }

    fn render(&self, app: &GalleryApp, cx: &mut Context<GalleryApp>) -> AnyElement {
        let palette = cx.chrono().palette;
        let disabled = app.specimen_state == SpecimenStateMode::Disabled;
        let empty = app.specimen_state == SpecimenStateMode::Empty;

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
                                    .label("OPEN MODAL PLATE")
                                    .disabled(disabled)
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.modal_open = true;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                GridBoxedButton::new("spec-open-palette")
                                    .label("COMMAND PALETTE (CTRL+K)")
                                    .disabled(disabled)
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.palette_open = true;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        ModalPlate::new(px(420.0)).child(
                            div()
                                .text_size(cx.chrono().typography.scale(TYPE_MICRO))
                                .text_color(palette.chrome_muted.hsla())
                                .child("Inline ModalPlate preview · supports AlertDialog, Sheet, Popover, and CommandPalette."),
                        ),
                    )
                    .into_any_element()
            })
            .into_any_element()
    }
}
