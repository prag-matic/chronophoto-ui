//! Forms & shared focus specimen section (`FormField`, `Checkbox`, `Switch`, `RadioGroup`,
//! `NumberInput`, `Slider`, `Textarea`, `Select`, `Combobox`, `Kbd`, `RovingFocusGroup`).

use chronophoto_ui::components::actions::GridBoxedButton;
use chronophoto_ui::components::forms::{
    Checkbox, CheckboxState, Combobox, FormField, NumberInput, RadioGroup, RadioOption, Select,
    SelectOption, Slider, Switch, Textarea,
};
use chronophoto_ui::components::indicators::GridBadge;
use chronophoto_ui::components::layout::{EmptyState, GridSectionHeader};
use chronophoto_ui::components::shared::{Kbd, RovingAxis, RovingFocusGroup, RovingFocusItem};
use chronophoto_ui::prelude::*;
use gpui_kit::{Context, Keystroke, div, px};

use crate::GalleryApp;
use crate::specimen::{SpecimenMeta, SpecimenSection};
use crate::state::SpecimenStateMode;

pub(crate) struct FormsControlsSpecimen;

impl SpecimenSection for FormsControlsSpecimen {
    fn meta(&self) -> SpecimenMeta {
        SpecimenMeta {
            id: "forms-controls",
            title: "FORMS & CONTROLS",
            icon: IconName::Settings,
            count: Some(11),
        }
    }

    fn render(&self, app: &GalleryApp, cx: &mut Context<GalleryApp>) -> AnyElement {
        let palette = cx.chrono().palette;
        let mode = app.specimen_state;
        let disabled = mode == SpecimenStateMode::Disabled;
        let invalid = mode == SpecimenStateMode::Invalid;
        let entity_chk = cx.entity().clone();
        let entity_sw = cx.entity().clone();
        let entity_rad = cx.entity().clone();

        let body: AnyElement = if mode == SpecimenStateMode::Empty {
            EmptyState::new("forms-empty", "NO FORM FIELDS ACTIVE")
                .description("Switch specimen state to NORM to interact with form controls.")
                .into_any_element()
        } else {
            let opts = vec![
                SelectOption::new("portra", "Portra 400"),
                SelectOption::new("hp5", "Ilford HP5"),
                SelectOption::new("velvia", "Velvia 50"),
            ];
            div()
                .p_3()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex_row_dir(cx)
                        .flex_wrap()
                        .gap_4()
                        .items_center()
                        .child(
                            Checkbox::new("spec-chk")
                                .label("RAW + JPEG")
                                .checked(app.spec.checkbox_checked)
                                .disabled(disabled)
                                .on_change(move |next, _, cx| {
                                    entity_chk.update(cx, |app, cx| {
                                        app.spec.checkbox_checked = next == CheckboxState::Checked;
                                        cx.notify();
                                    });
                                }),
                        )
                        .child(
                            Switch::new("spec-sw")
                                .label("HDR Preview")
                                .checked(app.spec.switch_checked)
                                .disabled(disabled)
                                .on_change(move |next, _, cx| {
                                    entity_sw.update(cx, |app, cx| {
                                        app.spec.switch_checked = next;
                                        cx.notify();
                                    });
                                }),
                        )
                        .child(
                            RadioGroup::new("spec-rad")
                                .selected(Some(app.spec.radio_value))
                                .disabled(disabled)
                                .option(RadioOption::new("dng", "DNG"))
                                .option(RadioOption::new("tiff", "TIFF"))
                                .on_change(move |val: &'static str, _, cx| {
                                    entity_rad.update(cx, |app, cx| {
                                        app.spec.radio_value = val;
                                        cx.notify();
                                    });
                                }),
                        ),
                )
                .child(
                    div()
                        .flex_row_dir(cx)
                        .flex_wrap()
                        .gap_3()
                        .child(
                            div().flex_1().min_w(px(220.0)).child(
                                FormField::new("ISO")
                                    .id("spec-ff-iso")
                                    .when(invalid, |f| f.error("ISO must be 50–6400"))
                                    .child(
                                        NumberInput::new(&app.spec.num_state)
                                            .id("spec-num-iso")
                                            .step(100.0)
                                            .min(50.0)
                                            .max(6400.0)
                                            .unit("ISO")
                                            .disabled(disabled)
                                            .invalid(invalid),
                                    ),
                            ),
                        )
                        .child(
                            div().flex_1().min_w(px(220.0)).child(
                                FormField::new("EXPOSURE BIAS").id("spec-ff-ev").child(
                                    Slider::new(&app.spec.slider_state)
                                        .id("spec-slider-ev")
                                        .label("EV")
                                        .disabled(disabled),
                                ),
                            ),
                        ),
                )
                .child(
                    div()
                        .flex_row_dir(cx)
                        .flex_wrap()
                        .gap_3()
                        .child(
                            div().flex_1().min_w(px(220.0)).child(
                                FormField::new("FILM STOCK")
                                    .id("spec-ff-sel")
                                    .when(invalid, |f| f.error("Select a film stock"))
                                    .child(
                                        Select::new(&app.spec.select_state)
                                            .options(opts.clone())
                                            .id("spec-select-stock")
                                            .disabled(disabled)
                                            .invalid(invalid),
                                    ),
                            ),
                        )
                        .child(
                            div().flex_1().min_w(px(220.0)).child(
                                FormField::new("FILTER STOCK")
                                    .id("spec-ff-combo")
                                    .when(invalid, |f| f.error("No matching stock"))
                                    .child(
                                        Combobox::new(&app.spec.combo_state)
                                            .options(opts)
                                            .id("spec-combo-stock")
                                            .disabled(disabled)
                                            .invalid(invalid),
                                    ),
                            ),
                        ),
                )
                .child(
                    FormField::new("ROLL NOTES")
                        .id("spec-ff-notes")
                        .when(invalid, |f| f.error("Notes exceed 280 chars"))
                        .child(
                            Textarea::new(&app.spec.ta_state)
                                .id("spec-textarea-notes")
                                .rows(2)
                                .disabled(disabled)
                                .invalid(invalid),
                        ),
                )
                .child(
                    div()
                        .flex_row_dir(cx)
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .flex_row_dir(cx)
                                .items_center()
                                .gap_1p5()
                                .child(Kbd::new(Keystroke::parse("ctrl-k").unwrap()))
                                .child(
                                    div()
                                        .text_size(cx.chrono().typography.scale(TYPE_MICRO))
                                        .text_color(palette.surface_muted.hsla())
                                        .child("Palette"),
                                ),
                        )
                        .child(
                            RovingFocusGroup::new("spec-roving")
                                .axis(RovingAxis::Horizontal)
                                .wrap(true)
                                .flex_row_dir(cx)
                                .gap_1()
                                .child(
                                    RovingFocusItem::new("rov-1").disabled(disabled).child(
                                        GridBoxedButton::new("rov-btn-1")
                                            .label("PREV")
                                            .disabled(disabled)
                                            .on_click(cx.listener(|app, _, _, cx| {
                                                app.record_action("Roving focus: PREV", cx);
                                            })),
                                    ),
                                )
                                .child(
                                    RovingFocusItem::new("rov-2").disabled(disabled).child(
                                        GridBoxedButton::new("rov-btn-2")
                                            .label("NEXT")
                                            .disabled(disabled)
                                            .on_click(cx.listener(|app, _, _, cx| {
                                                app.record_action("Roving focus: NEXT", cx);
                                            })),
                                    ),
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
                GridSectionHeader::new("FORMS & CONTROLS")
                    .tone(GridTone::Surface)
                    .trailing_badge(GridBadge::new(mode.label()).tone(BadgeTone::Accent)),
            )
            .child(body)
            .into_any_element()
    }
}
