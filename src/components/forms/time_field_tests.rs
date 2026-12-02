//! Behavioral, AccessKit (`Role::SpinButton`), keyboard, and scaling tests for `TimeField`.

use std::sync::{Arc, Mutex};

use gpui_kit::base::{LayoutDirection, Root, test_support};
use gpui_kit::{
    AppContext as _, Context, ElementId, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke,
    Modifiers, ParentElement as _, Render, Role, Styled as _, TestAppContext, VisualTestContext,
    Window, div, px,
};

use super::{HourCycle, TimeField, TimePrecision, TimeValue};
use crate::components::shared::{ControlSize, ControlSized as _};
use crate::palette::CHRONOPHOTOGRAPHIC;
use crate::theme::{ChronoTheme, ThemeTypography, apply_theme};

fn press_key(cx: &mut VisualTestContext, key: &'static str) {
    let keystroke = Keystroke::parse(key).unwrap();
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
}

#[gpui_kit::test]
fn time_field_supports_12h_24h_seconds_millis_spinbuttons_and_numeric_entry(
    cx: &mut TestAppContext,
) {
    struct Harness {
        t24: Arc<Mutex<TimeValue>>,
        t12: Arc<Mutex<TimeValue>>,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let v24 = *self.t24.lock().unwrap();
            let v12 = *self.t12.lock().unwrap();
            let r24 = self.t24.clone();
            let r12 = self.t12.clone();
            let entity_24 = cx.entity();
            let entity_12 = entity_24.clone();

            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_3()
                .p_3()
                .child(
                    TimeField::new("tf-24")
                        .control_size(ControlSize::Sm)
                        .hour_cycle(HourCycle::H23)
                        .precision(TimePrecision::Millisecond)
                        .value(v24)
                        .on_change(move |next, _, cx| {
                            *r24.lock().unwrap() = next;
                            cx.notify(entity_24.entity_id());
                        }),
                )
                .child(
                    TimeField::new("tf-12")
                        .hour_cycle(HourCycle::H12)
                        .precision(TimePrecision::Second)
                        .value(v12)
                        .on_change(move |next, _, cx| {
                            *r12.lock().unwrap() = next;
                            cx.notify(entity_12.entity_id());
                        }),
                )
        }
    }

    cx.update(crate::init);
    let t24 = Arc::new(Mutex::new(TimeValue::hms_ms(14, 30, 5, 120)));
    let t12 = Arc::new(Mutex::new(TimeValue::hms(9, 15, 0)));
    let r24 = t24.clone();
    let r12 = t12.clone();

    let (root, cx) = cx.add_window_view(move |window, cx| {
        apply_theme("chronophotographic", window.appearance(), false, cx);
        let inner = cx.new(|_| Harness { t24: r24, t12: r12 });
        Root::new(inner, window, cx)
    });
    cx.run_until_parked();

    let (hour_bounds, ms_bounds, period_bounds) = cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);

        let id24: ElementId = "tf-24".into();
        let hr = test_support::find(window, &[], &(id24.clone(), "seg-hour").into()).unwrap();
        assert_eq!(hr.role(), Some(Role::SpinButton));
        assert!(hr.bounds().size.height >= px(24.0));

        let ms = test_support::find(window, &[], &(id24, "seg-millis").into()).unwrap();
        assert_eq!(ms.role(), Some(Role::SpinButton));

        let id12: ElementId = "tf-12".into();
        let per = test_support::find(window, &[], &(id12, "seg-period").into()).unwrap();
        assert_eq!(per.role(), Some(Role::SpinButton));
        (hr.bounds(), ms.bounds(), per.bounds())
    });

    cx.simulate_click(hour_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    press_key(cx, "up");
    cx.run_until_parked();
    assert_eq!(t24.lock().unwrap().hour, 15);

    press_key(cx, "right");
    press_key(cx, "4");
    press_key(cx, "5");
    cx.run_until_parked();
    assert_eq!(t24.lock().unwrap().minute, 45);

    cx.simulate_click(ms_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    press_key(cx, "down");
    cx.run_until_parked();
    assert_eq!(t24.lock().unwrap().millis, 119);

    cx.simulate_click(period_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    press_key(cx, "p");
    cx.run_until_parked();
    assert_eq!(t12.lock().unwrap().hour, 21);

    cx.update(|window, cx| {
        LayoutDirection::Rtl.set_global(cx);
        ChronoTheme::apply(
            CHRONOPHOTOGRAPHIC,
            ThemeTypography::default().with_ui_scale(1.5),
            cx,
        );
        window.draw(cx).clear(cx);
        let id24: ElementId = "tf-24".into();
        let hr = test_support::find(window, &[], &(id24.clone(), "seg-hour").into()).unwrap();
        let min = test_support::find(window, &[], &(id24, "seg-minute").into()).unwrap();
        assert!(hr.bounds().size.height >= px(35.5));
        assert!(hr.bounds().origin.x > min.bounds().origin.x);
        LayoutDirection::Ltr.set_global(cx);
    });

    let _ = root;
}
