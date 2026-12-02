//! Behavioral, accessibility (`ElementSnapshot`), overflow, scaling, and RTL tests
//! for `Breadcrumb`.

use std::sync::{Arc, Mutex};

use gpui_kit::base::{LayoutDirection, Root, test_support};
use gpui_kit::{
    AppContext as _, Context, ElementId, IntoElement, Modifiers, ParentElement as _, Render, Role,
    Styled as _, TestAppContext, Window, div, px,
};

use super::{Breadcrumb, BreadcrumbItem};
use crate::components::shared::{ControlSize, ControlSized as _};
use crate::palette::CHRONOPHOTOGRAPHIC;
use crate::theme::{ChronoTheme, ThemeTypography, apply_theme};

#[gpui_kit::test]
fn breadcrumb_exposes_navigation_role_24px_targets_overflow_and_rtl(cx: &mut TestAppContext) {
    struct Harness {
        clicked: Arc<Mutex<Vec<usize>>>,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let clicked = self.clicked.clone();
            let clicked_ov = self.clicked.clone();

            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_3()
                .p_3()
                .child(
                    Breadcrumb::new("path-bc")
                        .control_size(ControlSize::Sm)
                        .items([
                            BreadcrumbItem::new("Root"),
                            BreadcrumbItem::new("Rolls"),
                            BreadcrumbItem::new("2026-12"),
                        ])
                        .on_select(move |idx, _, _| {
                            clicked.lock().unwrap().push(idx);
                        }),
                )
                .child(
                    Breadcrumb::new("overflow-bc")
                        .max_items(3)
                        .items([
                            BreadcrumbItem::new("Root"),
                            BreadcrumbItem::new("Archive"),
                            BreadcrumbItem::new("2026"),
                            BreadcrumbItem::new("Roll-04"),
                        ])
                        .on_select(move |idx, _, _| {
                            clicked_ov.lock().unwrap().push(idx);
                        }),
                )
        }
    }

    cx.update(crate::init);
    let clicked = Arc::new(Mutex::new(Vec::new()));
    let clicked_ref = clicked.clone();

    let (root, cx) = cx.add_window_view(move |window, cx| {
        apply_theme("chronophotographic", window.appearance(), false, cx);
        let inner = cx.new(|_| Harness {
            clicked: clicked_ref,
        });
        Root::new(inner, window, cx)
    });
    cx.run_until_parked();

    let (item0_bounds, overflow_bounds) = cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);

        let bc_id: ElementId = "path-bc".into();
        let nav = test_support::find(window, &[], &bc_id)
            .expect("Breadcrumb should register Navigation snapshot");
        assert_eq!(nav.role(), Some(Role::Navigation));

        let item0 = test_support::find(window, &[], &(bc_id.clone(), "item-0").into()).unwrap();
        assert!(item0.bounds().size.height >= px(24.0));

        let ov_id: ElementId = "overflow-bc".into();
        let ov_btn = test_support::find(window, &[], &(ov_id, "overflow").into())
            .expect("Overflow ellipsis trigger should be rendered");

        (item0.bounds(), ov_btn.bounds())
    });

    // Click ancestor 0.
    cx.simulate_click(item0_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(*clicked.lock().unwrap(), vec![0]);

    // Click overflow ellipsis trigger, then click collapsed item-1 ("Archive") in popover.
    cx.simulate_click(overflow_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    let collapsed1 = cx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let ov_id: ElementId = "overflow-bc".into();
        test_support::find(window, &[], &(ov_id, "overflow-item-1").into())
            .expect("Collapsed item 1 should appear in overflow menu")
            .bounds()
    });
    cx.simulate_click(collapsed1.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(*clicked.lock().unwrap(), vec![0, 1]);

    // Verify RTL mirroring and 1.5x scaling.
    cx.update(|window, cx| {
        LayoutDirection::Rtl.set_global(cx);
        ChronoTheme::apply(
            CHRONOPHOTOGRAPHIC,
            ThemeTypography::default().with_ui_scale(1.5),
            cx,
        );
        window.draw(cx).clear(cx);

        let bc_id: ElementId = "path-bc".into();
        let item0 = test_support::find(window, &[], &(bc_id.clone(), "item-0").into()).unwrap();
        let item2 = test_support::find(window, &[], &(bc_id, "item-2").into()).unwrap();
        assert!(
            item0.bounds().origin.x > item2.bounds().origin.x,
            "In RTL, item-0 ({:?}) should be right of item-2 ({:?})",
            item0.bounds().origin.x,
            item2.bounds().origin.x
        );
        assert!(item0.bounds().size.height >= px(35.5));
        LayoutDirection::Ltr.set_global(cx);
    });

    let _ = root;
}
