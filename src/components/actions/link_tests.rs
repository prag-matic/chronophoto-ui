//! Behavioral, accessibility (`ElementSnapshot`), scaling, and RTL tests for `Link`
//! and `actions` P1 controls.

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};

use gpui_kit::base::{Disableable as _, LayoutDirection, Root, test_support};
use gpui_kit::{
    AppContext as _, Context, ElementId, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke,
    Modifiers, ParentElement as _, Render, Role, Styled as _, TestAppContext, VisualTestContext,
    Window, div, px,
};

use super::{Link, SegmentItem, SegmentedControl, ToggleButton};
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
fn link_activates_on_click_and_enter_only_and_exposes_link_role(cx: &mut TestAppContext) {
    struct Harness {
        opened: Arc<Mutex<Vec<String>>>,
        activations: Arc<AtomicUsize>,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let opened = self.opened.clone();
            let activations = self.activations.clone();
            let activations_dis = self.activations.clone();

            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_2()
                .p_3()
                .child(
                    Link::new("docs-link")
                        .label("Release notes")
                        .href("https://example.com/notes")
                        .external(true)
                        .visited(false)
                        .open_with(move |href, _, _, _| {
                            opened.lock().unwrap().push(href.to_string());
                        })
                        .on_activate(move |_, _, _| {
                            activations.fetch_add(1, Ordering::SeqCst);
                        }),
                )
                .child(
                    Link::new("disabled-link")
                        .label("Unavailable")
                        .href("https://example.com/off")
                        .disabled(true)
                        .on_activate(move |_, _, _| {
                            activations_dis.fetch_add(1, Ordering::SeqCst);
                        }),
                )
        }
    }

    cx.update(crate::init);
    let opened = Arc::new(Mutex::new(Vec::new()));
    let activations = Arc::new(AtomicUsize::new(0));
    let opened_ref = opened.clone();
    let act_ref = activations.clone();

    let (root, cx) = cx.add_window_view(move |window, cx| {
        apply_theme("chronophotographic", window.appearance(), false, cx);
        let inner = cx.new(|_| Harness {
            opened: opened_ref,
            activations: act_ref,
        });
        Root::new(inner, window, cx)
    });
    cx.run_until_parked();

    let (link_bounds, dis_bounds) = cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
        let snap = test_support::find(window, &[], &"docs-link".into())
            .expect("Link should register an ElementSnapshot");
        assert_eq!(snap.role(), Some(Role::Link));
        assert!(snap.bounds().size.height >= px(24.0));

        let dis = test_support::find(window, &[], &"disabled-link".into()).unwrap();
        assert_eq!(dis.disabled(), Some(true));
        (snap.bounds(), dis.bounds())
    });

    cx.simulate_click(link_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(activations.load(Ordering::SeqCst), 1);
    assert_eq!(&*opened.lock().unwrap(), &["https://example.com/notes"]);

    press_key(cx, "enter");
    cx.run_until_parked();
    assert_eq!(activations.load(Ordering::SeqCst), 2);

    press_key(cx, "space");
    cx.run_until_parked();
    assert_eq!(activations.load(Ordering::SeqCst), 2);

    cx.simulate_click(dis_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(activations.load(Ordering::SeqCst), 2);

    let _ = root;
}

#[gpui_kit::test]
fn actions_p1_scale_and_rtl_mirror_layout(cx: &mut TestAppContext) {
    struct Harness;

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_2()
                .p_2()
                .child(
                    ToggleButton::new("scaled-toggle")
                        .label("Scaled")
                        .control_size(ControlSize::Md),
                )
                .child(
                    SegmentedControl::new("rtl-seg")
                        .control_size(ControlSize::Md)
                        .items([
                            SegmentItem::new("first", "First"),
                            SegmentItem::new("second", "Second"),
                        ])
                        .selected_index(Some(0)),
                )
                .child(
                    Link::new("rtl-link")
                        .label("RTL Link")
                        .external(true)
                        .visited(true),
                )
        }
    }

    cx.update(|cx| {
        crate::init(cx);
        LayoutDirection::Rtl.set_global(cx);
        ChronoTheme::apply(
            CHRONOPHOTOGRAPHIC,
            ThemeTypography::default().with_ui_scale(1.5),
            cx,
        );
    });

    let (root, cx) = cx.add_window_view(|window, cx| {
        let inner = cx.new(|_| Harness);
        Root::new(inner, window, cx)
    });
    cx.run_until_parked();

    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let toggle = test_support::find(window, &[], &"scaled-toggle".into()).unwrap();
        assert!(
            toggle.bounds().size.height >= px(41.5),
            "ControlSize::Md at 1.5x scale should be ~42px, got {:?}",
            toggle.bounds().size.height
        );

        let rtl_id: ElementId = "rtl-seg".into();
        let seg0 = test_support::find(window, &[], &(rtl_id.clone(), "seg-0").into()).unwrap();
        let seg1 = test_support::find(window, &[], &(rtl_id, "seg-1").into()).unwrap();
        assert!(
            seg0.bounds().origin.x > seg1.bounds().origin.x,
            "In RTL, seg-0 ({:?}) should appear to the right of seg-1 ({:?})",
            seg0.bounds().origin.x,
            seg1.bounds().origin.x
        );

        let link = test_support::find(window, &[], &"rtl-link".into()).unwrap();
        assert_eq!(link.role(), Some(Role::Link));
    });

    let _ = root;
}
