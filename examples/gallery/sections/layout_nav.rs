//! Layout & navigation primitives specimen (`Toolbar`, `Divider`, `Accordion`, `Collapsible`).

use chronophoto_ui::components::actions::GridBoxedButton;
use chronophoto_ui::components::indicators::GridBadge;
use chronophoto_ui::components::layout::{
    Card, Divider, DividerStyle, EmptyState, GridSectionHeader, GroupBox, Toolbar, ToolbarGroup,
};
use chronophoto_ui::components::navigation::{
    Accordion, AccordionItem, AccordionMode, Breadcrumb, BreadcrumbItem, Collapsible,
};
use chronophoto_ui::prelude::*;
use gpui_kit::{Context, div};

use crate::GalleryApp;
use crate::specimen::{SpecimenMeta, SpecimenSection};
use crate::state::SpecimenStateMode;

pub(crate) struct LayoutNavSpecimen;

impl SpecimenSection for LayoutNavSpecimen {
    fn meta(&self) -> SpecimenMeta {
        SpecimenMeta {
            id: "layout-nav",
            title: "LAYOUT & NAVIGATION",
            icon: IconName::Layers,
            count: Some(4),
        }
    }

    fn render(&self, app: &GalleryApp, cx: &mut Context<GalleryApp>) -> AnyElement {
        let palette = cx.chrono().palette;
        let mode = app.specimen_state;
        let disabled = mode == SpecimenStateMode::Disabled;
        let entity_acc = cx.entity().clone();
        let entity_bc = entity_acc.clone();
        let entity_card = entity_acc.clone();

        let body: AnyElement = if mode == SpecimenStateMode::Empty {
            EmptyState::new("layout-empty", "NO PANELS CONFIGURED")
                .description("Switch specimen state to NORM to inspect Toolbar, Divider, Accordion, and Collapsible.")
                .into_any_element()
        } else {
            div()
                .p_3()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    Toolbar::new("spec-toolbar").child(
                        ToolbarGroup::new()
                            .child(
                                GridBoxedButton::new("spec-tb-crop")
                                    .label("CROP")
                                    .tooltip("Crop frame")
                                    .disabled(disabled)
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.record_action("Toolbar: Crop", cx);
                                    })),
                            )
                            .child(
                                GridBoxedButton::new("spec-tb-rot")
                                    .label("ROTATE")
                                    .tooltip("Rotate 90°")
                                    .disabled(disabled)
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.record_action("Toolbar: Rotate", cx);
                                    })),
                            )
                            .child(GridBadge::new("TOOLBAR").tone(BadgeTone::Muted)),
                    ),
                )
                .child(
                    Divider::new()
                        .label("METERING & COLLAPSIBLE")
                        .divider_style(DividerStyle::Dashed),
                )
                .child(
                    Accordion::new("spec-accordion")
                        .mode(AccordionMode::Single)
                        .expanded(app.spec.acc_expanded.clone())
                        .item(AccordionItem::new(
                            "exp",
                            "EXPOSURE",
                            div()
                                .text_size(cx.chrono().typography.scale(TYPE_BODY))
                                .text_color(palette.surface_text.hsla())
                                .child("1/125s · f/4.0"),
                        ))
                        .item(AccordionItem::new(
                            "lens",
                            "OPTICS",
                            div()
                                .text_size(cx.chrono().typography.scale(TYPE_BODY))
                                .text_color(palette.surface_text.hsla())
                                .child("35mm Summicron"),
                        ))
                        .on_expand_change(move |keys: &[&'static str], _, cx| {
                            let keys = keys.to_vec();
                            entity_acc.update(cx, |app, cx| {
                                app.spec.acc_expanded = keys;
                                app.all_list_state.remeasure();
                                cx.notify();
                            });
                        }),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div().flex().child(
                                GridBoxedButton::new("spec-col-toggle")
                                    .label(if app.spec.collapsible_open {
                                        "HIDE HISTOGRAM"
                                    } else {
                                        "SHOW HISTOGRAM"
                                    })
                                    .disabled(disabled)
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.spec.collapsible_open = !app.spec.collapsible_open;
                                        app.all_list_state.remeasure();
                                        cx.notify();
                                    })),
                            ),
                        )
                        .child(
                            Breadcrumb::new("gal-breadcrumb")
                                .max_items(3)
                                .items([
                                    BreadcrumbItem::new("Archive"),
                                    BreadcrumbItem::new("2026"),
                                    BreadcrumbItem::new("December"),
                                    BreadcrumbItem::new("Roll 042"),
                                ])
                                .on_select(move |idx, _, cx| {
                                    entity_bc.update(cx, |app, cx| {
                                        app.record_action(format!("Breadcrumb segment {idx}"), cx);
                                    });
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_3()
                                .child(
                                    Card::new("gal-card")
                                        .w(px(220.0))
                                        .title("Roll 042")
                                        .subtitle("PORTRA 400")
                                        .selected(app.spec.card_selected)
                                        .on_click(move |_, cx| {
                                            entity_card.update(cx, |app, cx| {
                                                app.spec.card_selected = !app.spec.card_selected;
                                                app.record_action("Toggled Card selection", cx);
                                            });
                                        })
                                        .child(div().child("36 frames · C-41"))
                                        .footer(div().child("Click to toggle")),
                                )
                                .child(
                                    GroupBox::new("gal-group-box")
                                        .w(px(220.0))
                                        .title("EXPORT")
                                        .child(div().child("TIFF 16-bit · ProPhoto"))
                                        .footer(div().child("Ready")),
                                ),
                        )
                        .child(
                            Collapsible::new("spec-collapsible")
                                .open(app.spec.collapsible_open)
                                .keep_mounted(true)
                                .child(
                                    div()
                                        .p_2()
                                        .bg(palette.chrome_elevated.hsla())
                                        .border_1()
                                        .border_color(palette.surface_border.hsla())
                                        .text_size(cx.chrono().typography.scale(TYPE_MICRO))
                                        .text_color(palette.surface_text.hsla())
                                        .child("RGB Histogram · Peak 128 EV"),
                                ),
                        ),
                )
                .into_any_element()
        };

        div()
            .w_full()
            .border_1()
            .border_color(palette.chrome_border.hsla())
            .bg(palette.surface_bg.hsla())
            .flex()
            .flex_col()
            .child(
                GridSectionHeader::new("LAYOUT & NAVIGATION")
                    .tone(GridTone::Surface)
                    .trailing_badge(GridBadge::new(mode.label()).tone(BadgeTone::Neutral)),
            )
            .child(body)
            .into_any_element()
    }
}
