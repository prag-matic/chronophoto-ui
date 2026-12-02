//! Behavioral, AccessKit, and RTL tests for `Card` and `GroupBox`.

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use gpui_kit::base::{Disableable as _, LayoutDirection, Root, test_support};
use gpui_kit::{
    AppContext as _, Context, ElementId, IntoElement, Modifiers, ParentElement as _, Render, Role,
    Styled as _, TestAppContext, Window, div, px,
};

use super::{Card, GroupBox};
use crate::theme::apply_theme;

#[gpui_kit::test]
fn card_supports_static_region_and_interactive_selectable_modes_and_rtl(cx: &mut TestAppContext) {
    struct Harness {
        selected: bool,
        clicks: Arc<AtomicUsize>,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let clicks = self.clicks.clone();
            let clicks_dis = self.clicks.clone();
            let entity = cx.entity();

            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_3()
                .p_3()
                .child(
                    Card::new("static-card")
                        .title("Camera Telemetry")
                        .subtitle("ISO 400")
                        .child(div().child("Body content"))
                        .footer(div().child("Footer notes")),
                )
                .child(
                    Card::new("interactive-card")
                        .title("Roll 04")
                        .selected(self.selected)
                        .on_click(move |_, cx| {
                            clicks.fetch_add(1, Ordering::SeqCst);
                            entity.update(cx, |this, cx| {
                                this.selected = !this.selected;
                                cx.notify();
                            });
                        }),
                )
                .child(
                    Card::new("disabled-card")
                        .title("Locked")
                        .disabled(true)
                        .on_click(move |_, _| {
                            clicks_dis.fetch_add(1, Ordering::SeqCst);
                        }),
                )
        }
    }

    cx.update(crate::init);
    let clicks = Arc::new(AtomicUsize::new(0));
    let clicks_ref = clicks.clone();

    let (root, cx) = cx.add_window_view(move |window, cx| {
        apply_theme("chronophotographic", window.appearance(), false, cx);
        let inner = cx.new(|_| Harness {
            selected: false,
            clicks: clicks_ref,
        });
        Root::new(inner, window, cx)
    });
    cx.run_until_parked();

    let (inter_bounds, dis_bounds) = cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);

        let stat = test_support::find(window, &[], &"static-card".into()).unwrap();
        assert_eq!(stat.role(), Some(Role::Region));

        let inter = test_support::find(window, &[], &"interactive-card".into()).unwrap();
        assert_eq!(inter.role(), Some(Role::Button));
        assert_eq!(inter.selected(), Some(false));

        let dis = test_support::find(window, &[], &"disabled-card".into()).unwrap();
        assert_eq!(dis.disabled(), Some(true));
        (inter.bounds(), dis.bounds())
    });

    cx.simulate_click(inter_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(clicks.load(Ordering::SeqCst), 1);

    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let inter = test_support::find(window, &[], &"interactive-card".into()).unwrap();
        assert_eq!(inter.selected(), Some(true));
        let card_id: ElementId = "interactive-card".into();
        let bar = test_support::find(window, &[], &(card_id, "sel-bar").into());
        assert!(
            bar.is_some(),
            "Selected card should render GridSelectionBar"
        );
    });

    // Disabled card ignores clicks.
    cx.simulate_click(dis_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(clicks.load(Ordering::SeqCst), 1);

    // Verify RTL layout moves selection bar to the right edge of the card.
    cx.update(|window, cx| {
        LayoutDirection::Rtl.set_global(cx);
        window.draw(cx).clear(cx);
        let card_id: ElementId = "interactive-card".into();
        let card = test_support::find(window, &[], &card_id).unwrap();
        let bar = test_support::find(window, &[], &(card_id, "sel-bar").into()).unwrap();
        assert!(
            bar.bounds().origin.x > card.bounds().center().x,
            "In RTL, selection bar ({:?}) should be on the right side of card ({:?})",
            bar.bounds().origin.x,
            card.bounds().center().x
        );
        assert!(card.bounds().size.height >= px(24.0));
        LayoutDirection::Ltr.set_global(cx);
    });

    let _ = root;
}

#[gpui_kit::test]
fn group_box_exposes_region_role_header_body_footer_and_rtl(cx: &mut TestAppContext) {
    struct Harness;

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().p_3().child(
                GroupBox::new("export-group")
                    .title("Export Settings")
                    .w(px(320.0))
                    .child(div().child("Format: TIFF 16-bit"))
                    .footer(div().child("2 files queued")),
            )
        }
    }

    cx.update(crate::init);
    let (root, cx) = cx.add_window_view(|window, cx| {
        apply_theme("chronophotographic", window.appearance(), false, cx);
        let inner = cx.new(|_| Harness);
        Root::new(inner, window, cx)
    });
    cx.run_until_parked();

    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let gb = test_support::find(window, &[], &"export-group".into()).unwrap();
        assert_eq!(gb.role(), Some(Role::Region));
        assert_eq!(gb.bounds().size.width, px(320.0));

        LayoutDirection::Rtl.set_global(cx);
        window.draw(cx).clear(cx);
        let gb_rtl = test_support::find(window, &[], &"export-group".into()).unwrap();
        assert_eq!(gb_rtl.role(), Some(Role::Region));
        LayoutDirection::Ltr.set_global(cx);
    });

    let _ = root;
}
