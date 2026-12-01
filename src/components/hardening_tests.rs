//! Behavioral hardening tests for focus traversal, keyboard activation, modal Escape/traps,
//! disabled suppression, validation states, and extreme text rendering.

use std::cell::Cell;
use std::rc::Rc;

use super::actions::{GridBoxedButton, GridCellButton};
use super::forms::GridCompactInputRow;
use super::indicators::{AlertBanner, GridBadge};
use super::layout::{GridKvRow, GridSectionHeader, SashAxis, SplitSash};
use super::navigation::{GridCheckOptionRow, GridNavRow};
use super::overlays::{GridModalFooter, ModalBackdrop, ModalPlate};
use super::shared::{AlertTone, BadgeTone, GridTone, NavRowTone};
use crate::theme::apply_theme;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::InputState;
use gpui_kit::{
    AppContext as _, Context, FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent,
    KeyUpEvent, Keystroke, ParentElement, Render, Styled, TestAppContext, VisualTestContext,
    Window, WindowAppearance, div, px,
};

fn press_key(cx: &mut VisualTestContext, key: &str) {
    let keystroke =
        cx.update(|_, cx| Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

struct InteractiveHarness {
    handles: [FocusHandle; 4],
    cell_clicks: Rc<Cell<usize>>,
    nav_clicks: Rc<Cell<usize>>,
    check_clicks: Rc<Cell<usize>>,
    disabled_clicks: Rc<Cell<usize>>,
}

impl Render for InteractiveHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let cell_clicks = self.cell_clicks.clone();
        let nav_clicks = self.nav_clicks.clone();
        let check_clicks = self.check_clicks.clone();
        let disabled_clicks = self.disabled_clicks.clone();

        div()
            .size_full()
            .flex()
            .flex_col()
            .tab_group()
            .child(
                GridCellButton::new("cell-btn")
                    .label("CELL")
                    .track_focus(&self.handles[0])
                    .on_click(move |_, _, _| cell_clicks.set(cell_clicks.get() + 1)),
            )
            .child(
                GridNavRow::new("nav-row", IconName::Folder, "NAV")
                    .tone(NavRowTone::SurfaceSelection)
                    .track_focus(&self.handles[1])
                    .on_click(move |_, _, _| nav_clicks.set(nav_clicks.get() + 1)),
            )
            .child(
                GridCheckOptionRow::new("check-row", "CHECK")
                    .track_focus(&self.handles[2])
                    .on_click(move |_, _, _| check_clicks.set(check_clicks.get() + 1)),
            )
            .child(
                GridBoxedButton::new("boxed-disabled")
                    .label("DISABLED")
                    .disabled(true)
                    .track_focus(&self.handles[3])
                    .on_click(move |_, _, _| disabled_clicks.set(disabled_clicks.get() + 1)),
            )
    }
}

#[gpui_kit::test]
fn interactive_components_support_tab_enter_space_and_disabled_suppression(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| gpui_kit::init(cx));
    let handles = cx.update(|cx| std::array::from_fn(|_| cx.focus_handle()));
    let cell_clicks = Rc::new(Cell::new(0));
    let nav_clicks = Rc::new(Cell::new(0));
    let check_clicks = Rc::new(Cell::new(0));
    let disabled_clicks = Rc::new(Cell::new(0));

    let view = cx.new(|_| InteractiveHarness {
        handles: handles.clone(),
        cell_clicks: cell_clicks.clone(),
        nav_clicks: nav_clicks.clone(),
        check_clicks: check_clicks.clone(),
        disabled_clicks: disabled_clicks.clone(),
    });
    let (_, cx) = cx.add_window_view(|window, cx| {
        apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
        gpui_kit::base::Root::new(view.clone(), window, cx)
    });

    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
        handles[0].focus(window, cx);
        window.draw(cx).clear(cx);
    });

    press_key(cx, "enter");
    press_key(cx, "space");
    assert_eq!(cell_clicks.get(), 2);

    press_key(cx, "tab");
    cx.update(|window, cx| assert_eq!(window.focused(cx).as_ref(), Some(&handles[1])));
    press_key(cx, "enter");
    assert_eq!(nav_clicks.get(), 1);

    press_key(cx, "tab");
    cx.update(|window, cx| assert_eq!(window.focused(cx).as_ref(), Some(&handles[2])));
    press_key(cx, "space");
    assert_eq!(check_clicks.get(), 1);

    // Disabled GridBoxedButton is skipped by Tab traversal.
    press_key(cx, "tab");
    cx.update(|window, cx| {
        assert_ne!(window.focused(cx).as_ref(), Some(&handles[3]));
    });
    assert_eq!(disabled_clicks.get(), 0);
}

struct ModalHarness {
    outside: FocusHandle,
    btn_a: FocusHandle,
    btn_b: FocusHandle,
    closed: Rc<Cell<bool>>,
}

impl Render for ModalHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let closed = self.closed.clone();
        div()
            .size_full()
            .relative()
            .child(
                GridCellButton::new("outside-btn")
                    .label("OUTSIDE")
                    .track_focus(&self.outside),
            )
            .child(
                ModalBackdrop::new(
                    "hardening-modal",
                    ModalPlate::new(px(320.0))
                        .child(div().child("Confirm"))
                        .footer(
                            GridModalFooter::new()
                                .child(
                                    GridCellButton::new("modal-a")
                                        .label("A")
                                        .track_focus(&self.btn_a),
                                )
                                .child(
                                    GridCellButton::new("modal-b")
                                        .label("B")
                                        .track_focus(&self.btn_b),
                                ),
                        ),
                )
                .on_close(move |_, _| closed.set(true)),
            )
    }
}

#[gpui_kit::test]
fn modal_backdrop_escape_closes_and_focus_trap_cycles_inside(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_kit::init(cx));
    let outside = cx.update(|cx| cx.focus_handle());
    let btn_a = cx.update(|cx| cx.focus_handle());
    let btn_b = cx.update(|cx| cx.focus_handle());
    let closed = Rc::new(Cell::new(false));

    let view = cx.new(|_| ModalHarness {
        outside: outside.clone(),
        btn_a: btn_a.clone(),
        btn_b: btn_b.clone(),
        closed: closed.clone(),
    });
    let (_, cx) = cx.add_window_view(|window, cx| {
        apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
        gpui_kit::base::Root::new(view.clone(), window, cx)
    });

    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
        btn_a.focus(window, cx);
        window.draw(cx).clear(cx);
    });

    press_key(cx, "tab");
    cx.update(|window, cx| assert_eq!(window.focused(cx).as_ref(), Some(&btn_b)));

    // Tab wraps within the modal rather than escaping to `outside`.
    press_key(cx, "tab");
    cx.update(|window, cx| {
        assert_ne!(window.focused(cx).as_ref(), Some(&outside));
    });

    press_key(cx, "escape");
    assert!(closed.get());
}

struct SashHarness {
    handle: FocusHandle,
    steps: Rc<Cell<f32>>,
    resets: Rc<Cell<usize>>,
}

impl Render for SashHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let steps = self.steps.clone();
        let resets = self.resets.clone();
        div().size_full().child(
            SplitSash::new("test-sash", SashAxis::Vertical)
                .track_focus(&self.handle)
                .on_step(move |delta, _, _| steps.set(steps.get() + delta))
                .on_reset(move |_, _| resets.set(resets.get() + 1)),
        )
    }
}

#[gpui_kit::test]
fn split_sash_keyboard_arrows_and_home_reset(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_kit::init(cx));
    let handle = cx.update(|cx| cx.focus_handle());
    let steps = Rc::new(Cell::new(0.0));
    let resets = Rc::new(Cell::new(0));

    let view = cx.new(|_| SashHarness {
        handle: handle.clone(),
        steps: steps.clone(),
        resets: resets.clone(),
    });
    let (_, cx) = cx.add_window_view(|window, cx| {
        apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
        gpui_kit::base::Root::new(view.clone(), window, cx)
    });

    cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
        handle.focus(window, cx);
        window.draw(cx).clear(cx);
    });

    press_key(cx, "right");
    press_key(cx, "shift-right");
    press_key(cx, "left");
    assert!((steps.get() - 48.0).abs() < 1e-3);

    press_key(cx, "home");
    assert_eq!(resets.get(), 1);
}

#[gpui_kit::test]
fn extreme_text_i18n_and_invalid_input_row_render_cleanly(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|window, cx| {
        gpui_kit::init(cx);
        apply_theme("archival", WindowAppearance::Light, false, cx);
        let input = cx.new(|cx| InputState::new(window, cx));
        let long_label = "Chronophotographische-Belichtungsintervall-Konfiguration-Sehr-Langes-Etikett-📷🎞️-写真間隔-عرض";

        struct StressView(gpui_kit::Entity<InputState>, &'static str);

        impl Render for StressView {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .w(px(200.0))
                    .h(px(180.0))
                    .flex()
                    .flex_col()
                    .child(GridSectionHeader::new(self.1).tone(GridTone::Surface))
                    .child(GridNavRow::new("stress-nav", IconName::Folder, self.1).trailing_count(Some(9999)))
                    .child(GridKvRow::new(self.1, GridBadge::new(self.1).tone(BadgeTone::Accent)))
                    .child(
                        GridCompactInputRow::new(self.1, &self.0)
                            .disabled(true)
                            .error_message("Endpoint unreachable — check TLS certificate or retry later"),
                    )
                    .child(AlertBanner::new("stress-alert", self.1).tone(AlertTone::Danger))
                    .child(ModalPlate::new(px(440.0)).child(div().child(self.1)))
            }
        }

        StressView(input, long_label)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
}
