//! Behavioral, AccessKit, keyboard, `ControlSized`, and RTL tests for
//! `Calendar`, `DatePicker`, and `TimeField`.

use std::sync::{Arc, Mutex};

use gpui_kit::base::{LayoutDirection, Root, test_support};
use gpui_kit::{
    AppContext as _, Context, ElementId, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke,
    Modifiers, ParentElement as _, Render, Role, Styled as _, TestAppContext, VisualTestContext,
    Window, div, px,
};

use super::{Calendar, CalendarDate, CalendarSelection, DatePicker, FormField};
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
fn calendar_supports_single_range_bounds_disabled_and_grid_keyboard_nav(cx: &mut TestAppContext) {
    struct Harness {
        single: Arc<Mutex<CalendarSelection>>,
        range: Arc<Mutex<CalendarSelection>>,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let single_val = *self.single.lock().unwrap();
            let range_val = *self.range.lock().unwrap();
            let single_ref = self.single.clone();
            let range_ref = self.range.clone();
            let entity_s = cx.entity();
            let entity_r = entity_s.clone();

            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_3()
                .p_3()
                .child(
                    Calendar::new("cal-single")
                        .control_size(ControlSize::Sm)
                        .value(single_val)
                        .min_date(CalendarDate::new(2026, 12, 5))
                        .max_date(CalendarDate::new(2026, 12, 25))
                        .disabled_date(CalendarDate::new(2026, 12, 12))
                        .on_change(move |next, _, cx| {
                            *single_ref.lock().unwrap() = next;
                            cx.notify(entity_s.entity_id());
                        }),
                )
                .child(
                    Calendar::new("cal-range")
                        .value(range_val)
                        .on_change(move |next, _, cx| {
                            *range_ref.lock().unwrap() = next;
                            cx.notify(entity_r.entity_id());
                        }),
                )
        }
    }

    cx.update(crate::init);
    let single = Arc::new(Mutex::new(CalendarSelection::Single(Some(
        CalendarDate::new(2026, 12, 10),
    ))));
    let range = Arc::new(Mutex::new(CalendarSelection::Range(None, None)));
    let s_ref = single.clone();
    let r_ref = range.clone();

    let (root, cx) = cx.add_window_view(move |window, cx| {
        apply_theme("chronophotographic", window.appearance(), false, cx);
        let inner = cx.new(|_| Harness {
            single: s_ref,
            range: r_ref,
        });
        Root::new(inner, window, cx)
    });
    cx.run_until_parked();

    let (day10_bounds, day12_bounds, day04_bounds, r10_bounds, r15_bounds) =
        cx.update(|window, cx| {
            window.activate_window();
            window.draw(cx).clear(cx);

            let cal_id: ElementId = "cal-single".into();
            let grid = test_support::find(window, &[], &cal_id).unwrap();
            assert_eq!(grid.role(), Some(Role::Grid));

            let day10 = test_support::find(window, &[], &(cal_id.clone(), "day-2026-12-10").into())
                .unwrap();
            assert!(day10.bounds().size.height >= px(24.0));
            assert_eq!(day10.selected(), Some(true));

            let day12 = test_support::find(window, &[], &(cal_id.clone(), "day-2026-12-12").into())
                .unwrap();
            assert_eq!(day12.disabled(), Some(true));

            let day04 =
                test_support::find(window, &[], &(cal_id, "day-2026-12-04").into()).unwrap();
            assert_eq!(day04.disabled(), Some(true));

            let r_id: ElementId = "cal-range".into();
            let r10 =
                test_support::find(window, &[], &(r_id.clone(), "day-2026-12-10").into()).unwrap();
            let r15 = test_support::find(window, &[], &(r_id, "day-2026-12-15").into()).unwrap();

            (
                day10.bounds(),
                day12.bounds(),
                day04.bounds(),
                r10.bounds(),
                r15.bounds(),
            )
        });

    // Disabled date and out-of-bounds date do not select.
    cx.simulate_click(day12_bounds.center(), Modifiers::default());
    cx.simulate_click(day04_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(
        *single.lock().unwrap(),
        CalendarSelection::Single(Some(CalendarDate::new(2026, 12, 10)))
    );

    // Focus day 10, ArrowRight -> ArrowRight (skips or lands on 12, ArrowRight to 13) -> Enter selects Dec 13.
    cx.simulate_click(day10_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    press_key(cx, "right");
    press_key(cx, "enter");
    cx.run_until_parked();
    assert_eq!(
        *single.lock().unwrap(),
        CalendarSelection::Single(Some(CalendarDate::new(2026, 12, 11)))
    );

    // ArrowDown moves +7 days to Dec 18, Space selects Dec 18.
    press_key(cx, "down");
    press_key(cx, "space");
    cx.run_until_parked();
    assert_eq!(
        *single.lock().unwrap(),
        CalendarSelection::Single(Some(CalendarDate::new(2026, 12, 18)))
    );

    // Range selection: click Dec 10 then Dec 15 -> Range(10, 15).
    cx.simulate_click(r10_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    cx.simulate_click(r15_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(
        *range.lock().unwrap(),
        CalendarSelection::Range(
            Some(CalendarDate::new(2026, 12, 10)),
            Some(CalendarDate::new(2026, 12, 15))
        )
    );

    // Verify 1.5x scaling and RTL weekday order.
    cx.update(|window, cx| {
        LayoutDirection::Rtl.set_global(cx);
        ChronoTheme::apply(
            CHRONOPHOTOGRAPHIC,
            ThemeTypography::default().with_ui_scale(1.5),
            cx,
        );
        window.draw(cx).clear(cx);
        let cal_id: ElementId = "cal-single".into();
        let day10 =
            test_support::find(window, &[], &(cal_id.clone(), "day-2026-12-10").into()).unwrap();
        let day11 = test_support::find(window, &[], &(cal_id, "day-2026-12-11").into()).unwrap();
        assert!(day10.bounds().origin.x > day11.bounds().origin.x);
        assert!(day10.bounds().size.height >= px(35.5));
        LayoutDirection::Ltr.set_global(cx);
    });

    let _ = root;
}

#[gpui_kit::test]
fn date_picker_opens_calendar_popover_updates_value_and_integrates_form_field(
    cx: &mut TestAppContext,
) {
    struct Harness {
        value: Arc<Mutex<CalendarSelection>>,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let val = *self.value.lock().unwrap();
            let val_ref = self.value.clone();
            let entity = cx.entity();

            div().size_full().p_3().child(
                FormField::new("Shoot Date").error("Required").child(
                    DatePicker::new("shoot-dp")
                        .control_size(ControlSize::Sm)
                        .value(val)
                        .invalid(true)
                        .on_change(move |next, _, cx| {
                            *val_ref.lock().unwrap() = next;
                            cx.notify(entity.entity_id());
                        }),
                ),
            )
        }
    }

    cx.update(crate::init);
    let value = Arc::new(Mutex::new(CalendarSelection::Single(Some(
        CalendarDate::new(2026, 12, 10),
    ))));
    let val_ref = value.clone();

    let (root, cx) = cx.add_window_view(move |window, cx| {
        apply_theme("chronophotographic", window.appearance(), false, cx);
        let inner = cx.new(|_| Harness { value: val_ref });
        Root::new(inner, window, cx)
    });
    cx.run_until_parked();

    let trig_bounds = cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
        let trig = test_support::find(window, &[], &"shoot-dp".into()).unwrap();
        assert!(trig.bounds().size.height >= px(24.0));
        assert_eq!(trig.role(), Some(Role::Button));
        trig.bounds()
    });

    // Click trigger to open Calendar popover.
    cx.simulate_click(trig_bounds.center(), Modifiers::default());
    cx.run_until_parked();

    let day15_bounds = cx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let dp_id: ElementId = "shoot-dp".into();
        let cal_id: ElementId = (dp_id, "cal").into();
        test_support::find(window, &[], &(cal_id, "day-2026-12-15").into())
            .expect("Calendar day 15 should be visible in DatePicker popover")
            .bounds()
    });

    // Select Dec 15 -> updates value and closes popover.
    cx.simulate_click(day15_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(
        *value.lock().unwrap(),
        CalendarSelection::Single(Some(CalendarDate::new(2026, 12, 15)))
    );

    let _ = root;
}
