//! Behavioral, accessibility (`ElementSnapshot`), scaling, and keyboard tests
//! for `ToggleButton` and `SegmentedControl`.

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};

use gpui_kit::base::{Disableable as _, Root, test_support};
use gpui_kit::{
    AppContext as _, Context, ElementId, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke,
    Modifiers, ParentElement as _, Render, Role, Styled as _, TestAppContext, VisualTestContext,
    Window, div, px,
};

use super::{SegmentItem, SegmentedControl, SegmentedSelectionMode, ToggleButton};
use crate::components::shared::{ControlSize, ControlSized as _};
use crate::theme::apply_theme;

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
fn toggle_button_exposes_button_role_meets_24px_floor_and_toggles_on_click(
    cx: &mut TestAppContext,
) {
    struct Harness {
        pressed: Arc<Mutex<bool>>,
        calls: Arc<AtomicUsize>,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let pressed = *self.pressed.lock().unwrap();
            let pressed_ref = self.pressed.clone();
            let calls = self.calls.clone();
            let entity = cx.entity();

            div()
                .size_full()
                .p_2()
                .child(
                    ToggleButton::new("grid-toggle")
                        .label("Grid")
                        .control_size(ControlSize::Sm)
                        .pressed(pressed)
                        .on_change(move |next, _, _, cx| {
                            *pressed_ref.lock().unwrap() = next;
                            calls.fetch_add(1, Ordering::SeqCst);
                            cx.notify(entity.entity_id());
                        }),
                )
                .child(
                    ToggleButton::new("disabled-toggle")
                        .label("Locked")
                        .disabled(true),
                )
        }
    }

    cx.update(crate::init);
    let pressed = Arc::new(Mutex::new(false));
    let calls = Arc::new(AtomicUsize::new(0));
    let pressed_ref = pressed.clone();
    let calls_ref = calls.clone();

    let (root, cx) = cx.add_window_view(move |window, cx| {
        apply_theme("chronophotographic", window.appearance(), false, cx);
        let inner = cx.new(|_| Harness {
            pressed: pressed_ref,
            calls: calls_ref,
        });
        Root::new(inner, window, cx)
    });
    cx.run_until_parked();

    let (bounds, dis_bounds) = cx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let snap = test_support::find(window, &[], &"grid-toggle".into())
            .expect("ToggleButton should register an ElementSnapshot");
        assert!(snap.bounds().size.height >= px(24.0));
        assert_eq!(snap.role(), Some(Role::Button));

        let dis = test_support::find(window, &[], &"disabled-toggle".into()).unwrap();
        assert_eq!(dis.disabled(), Some(true));
        (snap.bounds(), dis.bounds())
    });

    cx.simulate_click(bounds.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(*pressed.lock().unwrap());

    cx.simulate_click(bounds.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert!(!*pressed.lock().unwrap());

    cx.simulate_click(dis_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(calls.load(Ordering::SeqCst), 2);

    let _ = root;
}

#[gpui_kit::test]
fn segmented_control_supports_single_and_multiple_modes_and_roving_keyboard_nav(
    cx: &mut TestAppContext,
) {
    struct Harness {
        single_selected: Arc<Mutex<Vec<usize>>>,
        multi_selected: Arc<Mutex<Vec<usize>>>,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let single = self.single_selected.lock().unwrap().clone();
            let multi = self.multi_selected.lock().unwrap().clone();
            let single_ref = self.single_selected.clone();
            let multi_ref = self.multi_selected.clone();
            let entity = cx.entity();
            let entity_m = entity.clone();

            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_3()
                .p_3()
                .child(
                    SegmentedControl::new("view-mode")
                        .selection_mode(SegmentedSelectionMode::Single)
                        .control_size(ControlSize::Sm)
                        .items([
                            SegmentItem::new("grid", "Grid"),
                            SegmentItem::new("list", "List"),
                            SegmentItem::new("strip", "Strip"),
                        ])
                        .selected_indices(single)
                        .on_change(move |indices, _, cx| {
                            *single_ref.lock().unwrap() = indices.to_vec();
                            cx.notify(entity.entity_id());
                        }),
                )
                .child(
                    SegmentedControl::new("filters")
                        .selection_mode(SegmentedSelectionMode::Multiple)
                        .items([
                            SegmentItem::new("raw", "RAW"),
                            SegmentItem::new("jpg", "JPG"),
                        ])
                        .selected_indices(multi)
                        .on_change(move |indices, _, cx| {
                            *multi_ref.lock().unwrap() = indices.to_vec();
                            cx.notify(entity_m.entity_id());
                        }),
                )
        }
    }

    cx.update(crate::init);
    let single_selected = Arc::new(Mutex::new(vec![0]));
    let multi_selected = Arc::new(Mutex::new(vec![0]));
    let s_ref = single_selected.clone();
    let m_ref = multi_selected.clone();

    let (root, cx) = cx.add_window_view(move |window, cx| {
        apply_theme("chronophotographic", window.appearance(), false, cx);
        let inner = cx.new(|_| Harness {
            single_selected: s_ref,
            multi_selected: m_ref,
        });
        Root::new(inner, window, cx)
    });
    cx.run_until_parked();

    let (seg0_bounds, seg2_bounds, multi1_bounds) = cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
        let view_id: ElementId = "view-mode".into();
        let filters_id: ElementId = "filters".into();
        let seg0 = test_support::find(window, &[], &(view_id.clone(), "seg-0").into())
            .expect("Segment 0 should register an ElementSnapshot");
        assert!(seg0.bounds().size.height >= px(24.0));
        assert_eq!(seg0.role(), Some(Role::Button));
        let seg2 = test_support::find(window, &[], &(view_id, "seg-2").into()).unwrap();
        let multi1 = test_support::find(window, &[], &(filters_id, "seg-1").into()).unwrap();
        (seg0.bounds(), seg2.bounds(), multi1.bounds())
    });

    cx.simulate_click(seg0_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    press_key(cx, "right");
    press_key(cx, "right");
    press_key(cx, "space");
    cx.run_until_parked();
    assert_eq!(*single_selected.lock().unwrap(), vec![2]);

    press_key(cx, "left");
    press_key(cx, "space");
    cx.run_until_parked();
    assert_eq!(*single_selected.lock().unwrap(), vec![1]);

    press_key(cx, "end");
    press_key(cx, "enter");
    cx.run_until_parked();
    assert_eq!(*single_selected.lock().unwrap(), vec![2]);

    press_key(cx, "home");
    press_key(cx, "enter");
    cx.run_until_parked();
    assert_eq!(*single_selected.lock().unwrap(), vec![0]);

    cx.simulate_click(multi1_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(*multi_selected.lock().unwrap(), vec![0, 1]);

    cx.simulate_click(seg2_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(*single_selected.lock().unwrap(), vec![2]);

    let _ = root;
}
