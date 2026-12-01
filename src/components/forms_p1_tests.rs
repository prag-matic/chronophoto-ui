//! Behavioral, AccessKit (`ElementSnapshot` + `write_a11y_info`), RTL,
//! and `200%` scaling tests for Ticket 09 `forms` telemetry & pickers.

use gpui_kit::accesskit;
use gpui_kit::base::{LayoutDirection, Root, test_support};
use gpui_kit::component::input::InputState;
use gpui_kit::{
    AppContext as _, Context, Element, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, ParentElement as _, Render, RenderOnce as _,
    Role, Styled as _, TestAppContext, VisualTestContext, Window, WindowAppearance, div, px,
};

use super::forms::{
    Combobox, ComboboxState, NumberInput, Select, SelectOption, SelectState, Slider, SliderState,
    SliderValue, Textarea, TextareaState,
};
use super::shared::ControlSized;
use crate::palette::CHRONOPHOTOGRAPHIC;
use crate::theme::{ChronoTheme, ThemeTypography, apply_theme};

fn capture_a11y(el: impl IntoElement) -> accesskit::Node {
    let el = el.into_element();
    let mut node = accesskit::Node::new(el.a11y_role().unwrap_or(Role::Unknown));
    el.write_a11y_info(&mut node);
    node
}

struct TelemetryHarness {
    slider_single: Entity<SliderState>,
    slider_range: Entity<SliderState>,
    num_state: Entity<InputState>,
    ta_state: Entity<TextareaState>,
    select_state: Entity<SelectState<&'static str>>,
    combo_state: Entity<ComboboxState<&'static str>>,
    external_focus: FocusHandle,
}

impl Render for TelemetryHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let opts = vec![
            SelectOption::new("portra", "Portra 400"),
            SelectOption::new("hp5", "Ilford HP5").disabled(true),
            SelectOption::new("velvia", "Velvia 50"),
        ];

        div()
            .size_full()
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .id("ext-focus")
                    .track_focus(&self.external_focus)
                    .h(px(16.0)),
            )
            .child(
                Slider::new(&self.slider_single)
                    .id("sld-single")
                    .label("GAIN")
                    .default_value(50.0)
                    .sm(),
            )
            .child(
                Slider::new(&self.slider_range)
                    .id("sld-range")
                    .label("CLIP")
                    .lg(),
            )
            .child(
                NumberInput::new(&self.num_state)
                    .id("num-iso")
                    .step(10.0)
                    .min(50.0)
                    .max(6400.0)
                    .unit("ISO")
                    .invalid(true)
                    .aria_description("ISO sensitivity")
                    .md(),
            )
            .child(
                Textarea::new(&self.ta_state)
                    .id("ta-notes")
                    .max_length(40)
                    .aria_description("Film notes"),
            )
            .child(
                Textarea::new(&self.ta_state)
                    .id("ta-five")
                    .rows(5)
                    .readonly(true)
                    .disabled(true),
            )
            .child(
                Select::new(&self.select_state)
                    .id("sel-film")
                    .options(opts.clone())
                    .placeholder("Select stock")
                    .clearable(true)
                    .aria_description("Film stock"),
            )
            .child(
                Combobox::new(&self.combo_state)
                    .id("cmb-film")
                    .options(opts)
                    .placeholder("Pick stocks")
                    .multiple(true)
                    .empty_label("No match")
                    .aria_description("Multi film stock"),
            )
    }
}

fn setup_harness(cx: &mut TestAppContext) -> (&mut VisualTestContext, Entity<TelemetryHarness>) {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_reduce_motion(true);
        apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
    });
    let mut view_handle = None;
    let (_, vcx) = cx.add_window_view(|window, cx| {
        let slider_single = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(100.0)
                .step(1.0)
                .default_value(20.0)
        });
        let slider_range = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(100.0)
                .step(1.0)
                .default_value(SliderValue::Range(10.0, 90.0))
        });
        let num_state = cx.new(|cx| InputState::new(window, cx).default_value("400"));
        let ta_state = cx.new(|cx| TextareaState::new(window, cx).default_value("hello"));
        let select_state = cx.new(SelectState::new);
        let combo_state = cx.new(|cx| ComboboxState::new(window, cx));
        let view = cx.new(|cx| TelemetryHarness {
            slider_single,
            slider_range,
            num_state,
            ta_state,
            select_state,
            combo_state,
            external_focus: cx.focus_handle(),
        });
        view_handle = Some(view.clone());
        Root::new(view, window, cx)
    });
    vcx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    (vcx, view_handle.unwrap())
}

fn send_key(vcx: &mut VisualTestContext, spec: &str) {
    let ks = vcx.update(|_, cx| Keystroke::parse_with_os(spec, cx.platform_info().os).unwrap());
    vcx.simulate_event(KeyDownEvent {
        keystroke: ks.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    vcx.simulate_event(KeyUpEvent { keystroke: ks });
}

#[gpui_kit::test]
fn slider_single_range_step_and_a11y(cx: &mut TestAppContext) {
    let (vcx, view) = setup_harness(cx);
    let center = vcx.update(|window, _| {
        let sld = test_support::find(window, &[], &"sld-single".into()).unwrap();
        assert_eq!(sld.bounds().size.height, px(24.0));
        assert_eq!(
            test_support::find(window, &[], &"sld-range".into())
                .unwrap()
                .bounds()
                .size
                .height,
            px(34.0)
        );
        sld.bounds().center()
    });

    let sld = vcx.update(|_, cx| view.read(cx).slider_single.clone());
    vcx.simulate_click(center, Modifiers::default());
    vcx.update(|window, cx| sld.update(cx, |s, cx| s.set_value(75.0, window, cx)));

    send_key(vcx, "shift-right");
    vcx.update(|_, cx| assert_eq!(sld.read(cx).value(), SliderValue::Single(85.0)));

    send_key(vcx, "alt-right");
    vcx.update(|_, cx| assert!((sld.read(cx).value().end() - 85.1).abs() < 0.01));

    // Double-click resets to .default_value(50.0)
    vcx.simulate_click(center, Modifiers::default());
    vcx.simulate_click(center, Modifiers::default());
    vcx.update(|_, cx| assert_eq!(sld.read(cx).value(), SliderValue::Single(50.0)));
}

#[gpui_kit::test]
fn number_input_and_textarea_a11y_rows_and_scaling(cx: &mut TestAppContext) {
    let (vcx, view) = setup_harness(cx);
    vcx.update(|window, cx| {
        let snap = |id: &'static str| test_support::find(window, &[], &id.into()).unwrap();
        let spin = snap("num-iso");
        assert_eq!(spin.role(), Some(Role::SpinButton));
        assert_eq!(spin.description(), Some("ISO sensitivity"));

        let ta_notes = snap("ta-notes");
        let ta_5 = snap("ta-five");
        assert!(ta_5.bounds().size.height > ta_notes.bounds().size.height);
        assert_eq!(ta_5.disabled(), Some(true));
        assert_eq!(ta_notes.description(), Some("Film notes"));

        let (num_st, ta_st) = {
            let v = view.read(cx);
            (v.num_state.clone(), v.ta_state.clone())
        };
        let n_node = capture_a11y(
            NumberInput::new(&num_st)
                .id("a11y-num")
                .disabled(true)
                .aria_description("Disabled ISO")
                .render(window, cx),
        );
        assert!(n_node.is_disabled());
        assert_eq!(n_node.description(), Some("Disabled ISO"));
        let t_node = capture_a11y(
            Textarea::new(&ta_st)
                .id("a11y-ta")
                .disabled(true)
                .aria_description("Disabled notes")
                .render(window, cx),
        );
        assert!(t_node.is_disabled());
        assert_eq!(t_node.description(), Some("Disabled notes"));
    });

    // 200% scaling + RTL verification
    vcx.update(|window, cx| {
        LayoutDirection::Rtl.set_global(cx);
        ChronoTheme::apply(
            CHRONOPHOTOGRAPHIC,
            ThemeTypography::default().with_ui_scale(2.0),
            cx,
        );
        window.draw(cx).clear(cx);
        let h = test_support::find(window, &[], &"sld-single".into())
            .unwrap()
            .bounds()
            .size
            .height;
        assert_eq!(h, px(48.0));
        LayoutDirection::Ltr.set_global(cx);
    });
}

#[gpui_kit::test]
fn select_and_combobox_pickers_and_focus_restore(cx: &mut TestAppContext) {
    let (vcx, view) = setup_harness(cx);
    let (ext, sel, cmb) = vcx.update(|_, cx| {
        let v = view.read(cx);
        (
            v.external_focus.clone(),
            v.select_state.clone(),
            v.combo_state.clone(),
        )
    });

    vcx.update(|window, cx| {
        ext.focus(window, cx);
        sel.update(cx, |s, cx| s.set_open(true, window, cx));
        window.draw(cx).clear(cx);
        assert!(test_support::find(window, &[], &"sel-film".into()).is_some());
    });

    vcx.update(|window, cx| {
        sel.update(cx, |s, cx| {
            s.set_selected(Some("velvia"), cx);
            s.set_open(false, window, cx);
        });
        assert_eq!(sel.read(cx).selected(), Some(&"velvia"));
        assert!(ext.is_focused(window));
    });

    vcx.update(|window, cx| {
        cmb.update(cx, |s, cx| {
            s.set_open(true, window, cx);
            s.toggle("portra", true, cx);
            s.toggle("velvia", true, cx);
            s.set_open(false, window, cx);
        });
        assert_eq!(cmb.read(cx).selected(), &["portra", "velvia"]);
        assert!(ext.is_focused(window));
    });
}
