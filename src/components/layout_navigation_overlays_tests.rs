//! Behavioral, AccessKit (`ElementSnapshot` + `write_a11y_info`), RTL, focus-restore,
//! and `200%` scaling tests for the upgraded `layout`, `navigation`, and `overlays` components.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use gpui_kit::accesskit::{self, Orientation, Toggled};
use gpui_kit::assets::IconName;
use gpui_kit::base::{FocusableExt, LayoutDirection, Root, test_support};
use gpui_kit::{
    AppContext as _, Context, Element, FocusHandle, IntoElement, KeyDownEvent, KeyUpEvent,
    Keystroke, ParentElement as _, Render, RenderOnce as _, Role, Styled as _, TestAppContext,
    Window, WindowAppearance, canvas, div, px,
};

use super::actions::GridCellButton;
use super::layout::{BrandPlate, GridKvRow, GridSectionHeader, SashAxis, SplitSash};
use super::navigation::{GridCheckOptionRow, GridDropdownSurface, GridNavRow};
use super::overlays::{GridModalFooter, ModalBackdrop, ModalPlate};
use super::shared::{ControlSized, GridTone};
use crate::palette::CHRONOPHOTOGRAPHIC;
use crate::theme::{ChronoTheme, ThemeTypography, apply_theme};

fn capture_a11y(el: impl IntoElement) -> accesskit::Node {
    let el = el.into_element();
    let mut node = accesskit::Node::new(el.a11y_role().unwrap_or(Role::Unknown));
    el.write_a11y_info(&mut node);
    node
}

struct LayoutNavOverlayHarness {
    outside_btn: FocusHandle,
    modal_initial: FocusHandle,
    sash_handle: FocusHandle,
    modal_open: bool,
    step_deltas: Rc<RefCell<Vec<f32>>>,
    captured_a11y: Arc<Mutex<Vec<accesskit::Node>>>,
}

impl Render for LayoutNavOverlayHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let deltas = self.step_deltas.clone();
        let cap = self.captured_a11y.clone();
        let modal_init = self.modal_initial.clone();

        div()
            .size_full()
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .h(px(32.0))
                    .flex()
                    .items_center()
                    .child(BrandPlate::new("CHRONO").id("brand-plate").subtitle("0.2"))
                    .child(
                        GridCellButton::new("outside-trigger")
                            .label("OPEN")
                            .track_focus(&self.outside_btn),
                    ),
            )
            .child(GridSectionHeader::new("SECTION HEADER").id("sec-hdr"))
            .child(
                GridKvRow::new("LONG LABEL THAT WRAPS CLEANLY", div().child("VAL"))
                    .id("kv-row")
                    .label_width(140.0),
            )
            .child(
                div().h(px(40.0)).flex().child(
                    SplitSash::new("sash-v", SashAxis::Vertical)
                        .track_focus(&self.sash_handle)
                        .active(true)
                        .snapped(true)
                        .detent_flash(1.0)
                        .readout("240px")
                        .on_step(move |delta, _, _| deltas.borrow_mut().push(delta)),
                ),
            )
            .child(
                GridNavRow::new("nav-active", IconName::Folder, "SPECIMENS")
                    .selected(true)
                    .trailing_count(Some(12))
                    .lg(),
            )
            .child(
                GridNavRow::new("nav-disabled", IconName::Folder, "LOCKED")
                    .disabled(true)
                    .role(Role::Tab),
            )
            .child(
                GridDropdownSurface::new("dd-surf")
                    .child(
                        GridCheckOptionRow::new("opt-checked", "Checked")
                            .selected(true)
                            .md(),
                    )
                    .child(GridCheckOptionRow::new("opt-disabled", "Disabled").disabled(true)),
            )
            .child(
                ModalBackdrop::new(
                    "test-modal",
                    ModalPlate::new(px(400.0))
                        .id("test-plate")
                        .child(div().child("Dialog body"))
                        .footer(
                            GridModalFooter::new()
                                .id("test-footer")
                                .tone(GridTone::Chrome)
                                .child(
                                    GridCellButton::new("modal-ok")
                                        .label("OK")
                                        .track_focus(&modal_init),
                                ),
                        ),
                )
                .open(self.modal_open)
                .initial_focus(&self.modal_initial)
                .accessibility_label("Test dialog")
                .aria_description("Confirm settings"),
            )
            .child(canvas(
                move |_, window, cx| {
                    let mut nodes = cap.lock().unwrap();
                    nodes.clear();
                    nodes.push(capture_a11y(
                        SplitSash::new("a11y-sash", SashAxis::Vertical).render(window, cx),
                    ));
                    nodes.push(capture_a11y(
                        SplitSash::new("a11y-sash-h", SashAxis::Horizontal).render(window, cx),
                    ));
                    nodes.push(capture_a11y(
                        GridNavRow::new("a11y-nav", IconName::Folder, "Tab")
                            .role(Role::Tab)
                            .disabled(true)
                            .render(window, cx),
                    ));
                    nodes.push(capture_a11y(
                        GridCheckOptionRow::new("a11y-chk", "Opt")
                            .selected(true)
                            .disabled(true)
                            .render(window, cx),
                    ));
                    let prev_focus = window.focused(cx);
                    if let Some((dialog, _, _, _)) =
                        ModalBackdrop::new("a11y-modal", ModalPlate::new(px(300.0)))
                            .render_container(window, cx)
                    {
                        nodes.push(capture_a11y(dialog));
                    }
                    if let Some(prev) = prev_focus {
                        prev.focus(window, cx);
                    }
                },
                |_, _, _, _| {},
            ))
    }
}

#[gpui_kit::test]
fn upgraded_layout_navigation_and_overlays_verify_a11y_rtl_and_focus_restore(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_reduce_motion(true);
        apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
    });
    let outside_btn = cx.update(|cx| cx.focus_handle());
    let modal_initial = cx.update(|cx| cx.focus_handle());
    let sash_handle = cx.update(|cx| cx.focus_handle());
    let step_deltas = Rc::new(RefCell::new(Vec::new()));
    let captured = Arc::new(Mutex::new(Vec::new()));

    let view = cx.new(|_| LayoutNavOverlayHarness {
        outside_btn: outside_btn.clone(),
        modal_initial: modal_initial.clone(),
        sash_handle: sash_handle.clone(),
        modal_open: false,
        step_deltas: step_deltas.clone(),
        captured_a11y: captured.clone(),
    });
    let (_, vcx) = cx.add_window_view(|window, cx| Root::new(view.clone(), window, cx));
    vcx.update(|window, cx| {
        window.activate_window();
        outside_btn.focus(window, cx);
        window.draw(cx).clear(cx);
    });

    // Verify snapshots while modal is closed.
    vcx.update(|window, _| {
        assert!(test_support::find(window, &[], &"brand-plate".into()).is_some());
        assert!(test_support::find(window, &[], &"sec-hdr".into()).is_some());
        assert!(test_support::find(window, &[], &"kv-row".into()).is_some());
        assert!(test_support::find(window, &[], &"dd-surf".into()).is_some());
        assert!(test_support::find(window, &[], &"test-modal".into()).is_none());

        let nav_dis = test_support::find(window, &[], &"nav-disabled".into()).unwrap();
        assert_eq!(nav_dis.role(), Some(Role::Tab));
        assert_eq!(nav_dis.disabled(), Some(true));

        let nav_sel = test_support::find(window, &[], &"nav-active".into()).unwrap();
        assert_eq!(nav_sel.selected(), Some(true));
        assert_eq!(nav_sel.bounds().size.height, px(34.0));

        let opt_chk = test_support::find(window, &[], &"opt-checked".into()).unwrap();
        assert_eq!(opt_chk.bounds().size.height, px(28.0));
        let opt_dis = test_support::find(window, &[], &"opt-disabled".into()).unwrap();
        assert_eq!(opt_dis.disabled(), Some(true));
    });

    // Verify AccessKit attributes (orientation, disabled, toggled).
    let nodes = captured.lock().unwrap().clone();
    assert_eq!(nodes[0].role(), Role::Splitter);
    assert_eq!(nodes[0].orientation(), Some(Orientation::Vertical));
    assert_eq!(nodes[1].orientation(), Some(Orientation::Horizontal));
    assert_eq!(nodes[2].role(), Role::Tab);
    assert!(nodes[2].is_disabled());
    assert!(nodes[3].is_disabled());
    assert_eq!(nodes[3].toggled(), Some(Toggled::True));
    assert_eq!(nodes[4].role(), Role::Dialog);
    assert!(nodes[4].is_modal());

    // Verify SplitSash RTL arrow inversion (Left -> +16.0, Right -> -16.0).
    vcx.update(|window, cx| {
        LayoutDirection::Rtl.set_global(cx);
        sash_handle.focus(window, cx);
        window.draw(cx).clear(cx);
    });
    let left = vcx.update(|_, cx| Keystroke::parse_with_os("left", cx.platform_info().os).unwrap());
    let right =
        vcx.update(|_, cx| Keystroke::parse_with_os("right", cx.platform_info().os).unwrap());
    vcx.simulate_event(KeyDownEvent {
        keystroke: left.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    vcx.simulate_event(KeyUpEvent { keystroke: left });
    vcx.simulate_event(KeyDownEvent {
        keystroke: right.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    vcx.simulate_event(KeyUpEvent { keystroke: right });
    assert_eq!(&*step_deltas.borrow(), &[16.0, -16.0]);

    // Verify ModalBackdrop open -> initial_focus, and immediate previous_focus restore on close.
    vcx.update(|window, cx| {
        LayoutDirection::Ltr.set_global(cx);
        outside_btn.focus(window, cx);
        window.draw(cx).clear(cx);
        assert!(outside_btn.is_focused(window));
    });
    vcx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.modal_open = true;
            cx.notify();
        });
        window.draw(cx).clear(cx);
        assert!(modal_initial.is_focused(window));
        let modal = test_support::find(window, &[], &"test-modal".into()).unwrap();
        assert_eq!(modal.role(), Some(Role::Dialog));
        assert_eq!(modal.description(), Some("Confirm settings"));
        assert!(test_support::find(window, &[], &"test-plate".into()).is_some());
        assert!(test_support::find(window, &[], &"test-footer".into()).is_some());
    });
    vcx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.modal_open = false;
            cx.notify();
        });
        window.draw(cx).clear(cx);
        assert!(outside_btn.is_focused(window));
        assert!(test_support::find(window, &[], &"test-modal".into()).is_none());
    });

    // Verify 200% scaling on GridNavRow and GridCheckOptionRow.
    vcx.update(|window, cx| {
        ChronoTheme::apply(
            CHRONOPHOTOGRAPHIC,
            ThemeTypography::default().with_ui_scale(2.0),
            cx,
        );
        window.draw(cx).clear(cx);
        let nav_sel = test_support::find(window, &[], &"nav-active".into()).unwrap();
        assert_eq!(nav_sel.bounds().size.height, px(68.0));
        let opt_chk = test_support::find(window, &[], &"opt-checked".into()).unwrap();
        assert_eq!(opt_chk.bounds().size.height, px(56.0));
    });

    // Verify FocusableExt trait ergonomics on SplitSash.
    let sash = SplitSash::new("trait-sash", SashAxis::Horizontal).focus_ring(false);
    assert!(!sash.is_focus_ring_enabled());
}
