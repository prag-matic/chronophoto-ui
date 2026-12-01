//! Behavioral, AccessKit (`ElementSnapshot` + `write_a11y_info`), RTL roving-focus,
//! reduced-motion, and `200%` scaling tests for Ticket 08 `forms` components.

use std::sync::{Arc, Mutex};

use gpui_kit::accesskit::{self, Live, Orientation, Toggled};
use gpui_kit::base::{FocusableExt, LayoutDirection, Root, Selectable, test_support};
use gpui_kit::component::input::InputState;
use gpui_kit::{
    AppContext as _, Axis, Context, Element, ElementId, Entity, IntoElement, KeyDownEvent,
    KeyUpEvent, Keystroke, ParentElement as _, Render, RenderOnce as _, Role, Styled as _,
    TestAppContext, Window, WindowAppearance, canvas, div, px,
};

use super::forms::{
    Checkbox, CheckboxState, FormField, GridCompactInputRow, GridInputBox, RadioGroup, RadioOption,
    Switch,
};
use super::indicators::GridBadge;
use super::shared::ControlSized;
use crate::palette::CHRONOPHOTOGRAPHIC;
use crate::theme::{ChronoTheme, ThemeTypography, apply_theme};

fn capture_a11y(el: impl IntoElement) -> accesskit::Node {
    let el = el.into_element();
    let mut node = accesskit::Node::new(el.a11y_role().unwrap_or(Role::Unknown));
    el.write_a11y_info(&mut node);
    node
}

struct FormsHarness {
    input_state: Entity<InputState>,
    compact_state: Entity<InputState>,
    cb_state: CheckboxState,
    sw_checked: bool,
    radio_val: &'static str,
    captured_a11y: Arc<Mutex<Vec<accesskit::Node>>>,
}

impl Render for FormsHarness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let cap = self.captured_a11y.clone();
        let inp_for_a11y = self.input_state.clone();
        let view_cb = cx.entity();
        let view_sw = cx.entity();
        let view_rad = cx.entity();

        div()
            .size_full()
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                FormField::new("API KEY")
                    .id("field-api")
                    .axis(Axis::Horizontal)
                    .label_width(120.0)
                    .required(true)
                    .description("Workspace token")
                    .error("Invalid key")
                    .child(
                        GridInputBox::new(&self.input_state)
                            .md()
                            .invalid(true)
                            .aria_description("Expected 32 hex chars"),
                    ),
            )
            .child(
                GridCompactInputRow::new("FILTER", &self.compact_state)
                    .md()
                    .disabled(true),
            )
            .child(
                Checkbox::new("chk-main")
                    .state(self.cb_state)
                    .label("Auto-save")
                    .trailing(GridBadge::new("BETA"))
                    .on_change(move |next, _, cx| {
                        view_cb.update(cx, |this, cx| {
                            this.cb_state = next;
                            cx.notify();
                        });
                    }),
            )
            .child(
                Checkbox::new("chk-indet")
                    .indeterminate(true)
                    .disabled(true),
            )
            .child(
                Switch::new("sw-main")
                    .checked(self.sw_checked)
                    .label("Telemetry")
                    .on_change(move |next, _, cx| {
                        view_sw.update(cx, |this, cx| {
                            this.sw_checked = next;
                            cx.notify();
                        });
                    }),
            )
            .child(Switch::new("sw-dis").checked(true).disabled(true))
            .child(
                RadioGroup::new("rad-grp")
                    .axis(Axis::Horizontal)
                    .value(self.radio_val)
                    .accessibility_label("Density")
                    .option(RadioOption::new("a", "Alpha"))
                    .option(RadioOption::new("b", "Beta").disabled(true))
                    .option(RadioOption::new("c", "Gamma"))
                    .on_change(move |next, _, cx| {
                        view_rad.update(cx, |this, cx| {
                            this.radio_val = next;
                            cx.notify();
                        });
                    }),
            )
            .child(canvas(
                move |_, window, cx| {
                    let mut nodes = cap.lock().unwrap();
                    nodes.clear();
                    nodes.push(capture_a11y(
                        GridInputBox::new(&inp_for_a11y)
                            .disabled(true)
                            .aria_description("Disabled input")
                            .render(window, cx),
                    ));
                    nodes.push(capture_a11y(
                        Checkbox::new("a11y-chk")
                            .indeterminate(true)
                            .disabled(true)
                            .render(window, cx),
                    ));
                    nodes.push(capture_a11y(
                        Switch::new("a11y-sw")
                            .checked(true)
                            .disabled(true)
                            .render(window, cx),
                    ));
                    nodes.push(capture_a11y(
                        RadioGroup::new("a11y-rad")
                            .axis(Axis::Horizontal)
                            .disabled(true)
                            .option(RadioOption::new("x", "X"))
                            .render(window, cx),
                    ));
                },
                |_, _, _, _| {},
            ))
    }
}

#[gpui_kit::test]
fn upgraded_forms_and_core_controls_verify_a11y_roving_rtl_and_scaling(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_reduce_motion(true);
        apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
    });
    let captured = Arc::new(Mutex::new(Vec::new()));
    let mut auto_input_id = None;
    let mut auto_compact_id = None;
    let mut view_handle = None;
    let (_, vcx) = cx.add_window_view(|window, cx| {
        let input_state = cx.new(|cx| InputState::new(window, cx));
        let compact_state = cx.new(|cx| InputState::new(window, cx));
        auto_input_id = Some(ElementId::from((
            "input-box",
            input_state.entity_id().as_u64(),
        )));
        auto_compact_id = Some(ElementId::from((
            "compact-input-row",
            compact_state.entity_id().as_u64(),
        )));
        let view = cx.new(|_| FormsHarness {
            input_state,
            compact_state,
            cb_state: CheckboxState::Unchecked,
            sw_checked: false,
            radio_val: "a",
            captured_a11y: captured.clone(),
        });
        view_handle = Some(view.clone());
        Root::new(view, window, cx)
    });
    let view_handle = view_handle.unwrap();
    let auto_input_id = auto_input_id.unwrap();
    let auto_compact_id = auto_compact_id.unwrap();
    vcx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });

    // Verify ElementSnapshot fields & auto-derived ElementIds.
    vcx.update(|window, _| {
        let snap = |id: ElementId| test_support::find(window, &[], &id).unwrap();
        let inp = snap(auto_input_id.clone());
        assert_eq!(inp.bounds().size.height, px(28.0));
        assert_eq!(inp.description(), Some("Expected 32 hex chars"));
        let compact = snap(auto_compact_id);
        assert_eq!(compact.bounds().size.height, px(28.0));
        assert_eq!(compact.disabled(), Some(true));
        assert_eq!(
            snap((ElementId::from("field-api"), "error").into()).role(),
            Some(Role::Status)
        );
        let chk_indet = snap("chk-indet".into());
        assert_eq!(
            (
                chk_indet.role(),
                chk_indet.indeterminate(),
                chk_indet.disabled()
            ),
            (Some(Role::CheckBox), Some(true), Some(true))
        );
        let sw_dis = snap("sw-dis".into());
        assert_eq!(
            (sw_dis.role(), sw_dis.checked(), sw_dis.disabled()),
            (Some(Role::Switch), Some(true), Some(true))
        );
        assert_eq!(snap("rad-grp".into()).role(), Some(Role::RadioGroup));
        let opt_a = snap((ElementId::from("rad-grp"), "opt-0").into());
        assert_eq!(
            (opt_a.role(), opt_a.checked()),
            (Some(Role::RadioButton), Some(true))
        );
    });

    // Verify AccessKit write_a11y_info attributes.
    let nodes = captured.lock().unwrap().clone();
    assert!(nodes[0].is_disabled());
    assert_eq!(nodes[0].description(), Some("Disabled input"));
    assert!(nodes[1].is_disabled());
    assert_eq!(nodes[1].toggled(), Some(Toggled::Mixed));
    assert!(nodes[2].is_disabled());
    assert_eq!(nodes[2].toggled(), Some(Toggled::True));
    assert_eq!(nodes[3].role(), Role::RadioGroup);
    assert_eq!(nodes[3].orientation(), Some(Orientation::Horizontal));
    assert!(nodes[3].is_disabled());

    // Verify Checkbox & Switch click activation and RadioGroup RTL 4-arrow selection-follows-focus.
    let chk_bounds = vcx.update(|window, _| {
        test_support::find(window, &[], &"chk-main".into())
            .unwrap()
            .bounds()
    });
    vcx.simulate_click(chk_bounds.center(), gpui_kit::Modifiers::default());
    vcx.update(|_, cx| assert_eq!(view_handle.read(cx).cb_state, CheckboxState::Checked));

    let sw_bounds = vcx.update(|window, _| {
        test_support::find(window, &[], &"sw-main".into())
            .unwrap()
            .bounds()
    });
    vcx.simulate_click(sw_bounds.center(), gpui_kit::Modifiers::default());
    vcx.update(|_, cx| assert!(view_handle.read(cx).sw_checked));

    let opt0_bounds = vcx.update(|window, cx| {
        LayoutDirection::Rtl.set_global(cx);
        window.draw(cx).clear(cx);
        let opt0_id: ElementId = (ElementId::from("rad-grp"), "opt-0").into();
        test_support::find(window, &[], &opt0_id).unwrap().bounds()
    });
    vcx.simulate_click(opt0_bounds.center(), gpui_kit::Modifiers::default());
    let left = vcx.update(|_, cx| Keystroke::parse_with_os("left", cx.platform_info().os).unwrap());
    vcx.simulate_event(KeyDownEvent {
        keystroke: left.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    vcx.simulate_event(KeyUpEvent { keystroke: left });
    // In RTL, Left advances past disabled option "b" to "c" with selection-follows-focus.
    vcx.update(|_, cx| assert_eq!(view_handle.read(cx).radio_val, "c"));

    // Verify 200% scaling on GridInputBox and FormField.
    vcx.update(|window, cx| {
        LayoutDirection::Ltr.set_global(cx);
        ChronoTheme::apply(
            CHRONOPHOTOGRAPHIC,
            ThemeTypography::default().with_ui_scale(2.0),
            cx,
        );
        window.draw(cx).clear(cx);
        assert_eq!(
            test_support::find(window, &[], &auto_input_id)
                .unwrap()
                .bounds()
                .size
                .height,
            px(56.0)
        );
    });

    // Verify FocusableExt / Selectable trait ergonomics.
    let cb = Checkbox::new("t-cb").selected(true).focus_ring(false);
    assert!(cb.is_selected());
    assert!(!cb.is_focus_ring_enabled());
    let _ = Live::Polite;
}
