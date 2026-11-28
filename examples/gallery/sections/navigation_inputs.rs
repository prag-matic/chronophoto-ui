//! Navigation rows, selection bars, dropdown options, and form input specimens.

use chronophoto_ui::components::actions::GridCellButton;
use chronophoto_ui::components::forms::GridCompactInputRow;
use chronophoto_ui::components::indicators::{GridBadge, GridSelectionBar};
use chronophoto_ui::components::layout::GridSectionHeader;
use chronophoto_ui::components::navigation::{GridCheckOptionRow, GridDropdownSurface, GridNavRow};
use chronophoto_ui::components::shared::resolve_mono_font;
use chronophoto_ui::prelude::*;
use gpui_kit::Context;

use crate::GalleryApp;
use crate::specimen::{SpecimenMeta, SpecimenSection};

pub(crate) struct NavigationInputsSpecimen;

impl SpecimenSection for NavigationInputsSpecimen {
    fn meta(&self) -> SpecimenMeta {
        SpecimenMeta {
            id: "navigation-inputs",
            title: "NAV & DROPDOWN",
            icon: IconName::List,
            count: Some(4),
        }
    }

    fn render(&self, app: &GalleryApp, cx: &mut Context<GalleryApp>) -> AnyElement {
        let palette = cx.chrono().palette;
        let micro_size = cx.chrono().typography.scale(TYPE_MICRO);
        let mono = resolve_mono_font(cx);

        div()
            .border_1()
            .border_color(palette.surface_border.hsla())
            .flex()
            .flex_col()
            .child(
                GridSectionHeader::new("NAV ROWS, SELECTION BARS, DROPDOWN & INPUTS")
                    .tone(GridTone::Surface),
            )
            .child(
                div()
                    .p_3()
                    .flex()
                    .flex_wrap()
                    .gap_4()
                    .child(
                        div()
                            .w(px(240.0))
                            .border_1()
                            .border_color(palette.surface_border.hsla())
                            .flex()
                            .flex_col()
                            .child(
                                GridNavRow::new(
                                    "demo-nav-chrome",
                                    IconName::Folder,
                                    "CHROME RAIL (ACTIVE)",
                                )
                                .selected(true)
                                .trailing_count(Some(24))
                                .tone(NavRowTone::Chrome)
                                .on_click(cx.listener(
                                    |app, _, _, cx| {
                                        app.record_action("Selected Chrome Rail row", cx);
                                    },
                                )),
                            )
                            .child(
                                GridNavRow::new(
                                    "demo-nav-surface",
                                    IconName::Check,
                                    "WORK SURFACE (ACTIVE)",
                                )
                                .selected(true)
                                .trailing_count(Some(8))
                                .tone(NavRowTone::SurfaceSelection)
                                .on_click(cx.listener(
                                    |app, _, _, cx| {
                                        app.record_action("Selected Work Surface row", cx);
                                    },
                                )),
                            )
                            .child(
                                GridNavRow::new(
                                    "demo-nav-idle",
                                    IconName::Clock,
                                    "WORK SURFACE (IDLE)",
                                )
                                .selected(false)
                                .tone(NavRowTone::SurfaceSelection)
                                .on_click(cx.listener(
                                    |app, _, _, cx| {
                                        app.record_action("Selected Idle Work Surface row", cx);
                                    },
                                )),
                            ),
                    )
                    .child(
                        div().w(px(240.0)).child(
                            GridDropdownSurface::new("demo-dropdown").children(
                                ["Verify SHA-256", "Auto-resume", "Mica backdrop"]
                                    .into_iter()
                                    .enumerate()
                                    .map(|(idx, label)| {
                                        let checked = app.dropdown_selected[idx];
                                        GridCheckOptionRow::new(("dd-opt", idx), label)
                                            .selected(checked)
                                            .trailing(
                                                GridBadge::new(if checked { "ON" } else { "OFF" })
                                                    .tone(if checked {
                                                        BadgeTone::Accent
                                                    } else {
                                                        BadgeTone::Muted
                                                    }),
                                            )
                                            .on_click(cx.listener(move |app, _, _, cx| {
                                                app.dropdown_selected[idx] =
                                                    !app.dropdown_selected[idx];
                                                cx.notify();
                                            }))
                                    }),
                            ),
                        ),
                    )
                    .child(
                        div()
                            .w(px(140.0))
                            .border_1()
                            .border_color(palette.surface_border.hsla())
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .h(px(34.0))
                                    .w_full()
                                    .bg(palette.surface_selected.hsla())
                                    .border_b_1()
                                    .border_color(palette.surface_border.hsla())
                                    .flex()
                                    .items_center()
                                    .child(GridSelectionBar::new(true))
                                    .child(
                                        div()
                                            .px_3()
                                            .font_family(mono.clone())
                                            .text_size(micro_size)
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(palette.surface_text.hsla())
                                            .child("ACTIVE"),
                                    ),
                            )
                            .child(
                                div()
                                    .h(px(34.0))
                                    .w_full()
                                    .flex()
                                    .items_center()
                                    .child(GridSelectionBar::new(false))
                                    .child(
                                        div()
                                            .px_3()
                                            .font_family(mono)
                                            .text_size(micro_size)
                                            .text_color(palette.surface_muted.hsla())
                                            .child("IDLE"),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .px_3()
                    .pb_3()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(GridCompactInputRow::new("FILTER", &app.input_state))
                    .child(
                        GridCompactInputRow::new("SOURCE", &app.compact_input_state)
                            .trailing_action(
                                GridCellButton::new("compact-copy")
                                    .icon(IconName::Copy)
                                    .label("COPY")
                                    .tooltip("Copy input value to clipboard")
                                    .tone(GridTone::Chrome)
                                    .border(CellBorder::Start)
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        let value = app.compact_input_state.read(cx).value();
                                        if value.is_empty() {
                                            app.record_action(
                                                "Enter a source URL or path before copying.",
                                                cx,
                                            );
                                        } else {
                                            cx.write_to_clipboard(
                                                gpui_kit::ClipboardItem::new_string(
                                                    value.to_string(),
                                                ),
                                            );
                                            app.record_action(format!("Copied: {value}"), cx);
                                        }
                                    })),
                            ),
                    ),
            )
            .into_any_element()
    }
}
