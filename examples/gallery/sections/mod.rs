//! Central registry of gallery specimen sections.
//!
//! Adding a new element specimen requires creating a new file in `sections/`
//! and appending its static instance to [`all`].

mod alerts;
mod badges_status;
mod buttons;
mod data_feedback;
mod forms_controls;
mod layout_nav;
mod motion_sashes;
mod navigation_inputs;
mod overlays_menus;
mod temporal_forms;
mod themes;

use crate::specimen::SpecimenSection;

static THEMES: themes::ThemesSpecimen = themes::ThemesSpecimen;
static ALERTS: alerts::AlertsSpecimen = alerts::AlertsSpecimen;
static BUTTONS: buttons::ButtonsSpecimen = buttons::ButtonsSpecimen;
static BADGES_STATUS: badges_status::BadgesStatusSpecimen = badges_status::BadgesStatusSpecimen;
static FORMS_CONTROLS: forms_controls::FormsControlsSpecimen =
    forms_controls::FormsControlsSpecimen;
static TEMPORAL_FORMS: temporal_forms::TemporalFormsSpecimen =
    temporal_forms::TemporalFormsSpecimen;
static LAYOUT_NAV: layout_nav::LayoutNavSpecimen = layout_nav::LayoutNavSpecimen;
static NAVIGATION_INPUTS: navigation_inputs::NavigationInputsSpecimen =
    navigation_inputs::NavigationInputsSpecimen;
static OVERLAYS_MENUS: overlays_menus::OverlaysMenusSpecimen =
    overlays_menus::OverlaysMenusSpecimen;
static DATA_FEEDBACK: data_feedback::DataFeedbackSpecimen = data_feedback::DataFeedbackSpecimen;
static MOTION_SASHES: motion_sashes::MotionSashesSpecimen = motion_sashes::MotionSashesSpecimen;

const SECTIONS: &[&dyn SpecimenSection] = &[
    &THEMES,
    &ALERTS,
    &BUTTONS,
    &BADGES_STATUS,
    &FORMS_CONTROLS,
    &TEMPORAL_FORMS,
    &LAYOUT_NAV,
    &NAVIGATION_INPUTS,
    &OVERLAYS_MENUS,
    &DATA_FEEDBACK,
    &MOTION_SASHES,
];

pub(crate) fn all() -> &'static [&'static dyn SpecimenSection] {
    SECTIONS
}
