//! Behavioral, accessibility (`ElementSnapshot` + `write_a11y_info`), scaling, and RTL tests
//! for the upgraded `actions` and `indicators` components.

use std::sync::{Arc, Mutex};

use gpui_kit::accesskit::{self, Live};
use gpui_kit::base::{Disableable, FocusableExt, LayoutDirection, Root, Selectable, test_support};
use gpui_kit::{
    AppContext as _, Context, Element, FocusHandle, InteractiveElement as _, IntoElement,
    KeyDownEvent, KeyUpEvent, Keystroke, ParentElement as _, Render, RenderOnce as _, Role,
    Styled as _, TestAppContext, Window, WindowAppearance, canvas, div, px,
};

use super::actions::{GridBoxedButton, GridCellButton};
use super::indicators::{
    AlertBanner, GridBadge, GridProgressTrack, GridSelectionBar, GridStatusDot,
};
use super::shared::{AlertTone, BadgeTone, CellBorder, ControlSized, GridTone};
use crate::palette::CHRONOPHOTOGRAPHIC;
use crate::theme::{ChronoTheme, ThemeTypography, apply_theme};

fn capture_a11y(el: impl IntoElement) -> accesskit::Node {
    let el = el.into_element();
    let mut node = accesskit::Node::new(el.a11y_role().unwrap_or(Role::Unknown));
    el.write_a11y_info(&mut node);
    node
}

struct ActionsIndicatorsHarness {
    cell_handle: FocusHandle,
    boxed_handle: FocusHandle,
    captured_a11y: Arc<Mutex<Vec<accesskit::Node>>>,
}

impl Render for ActionsIndicatorsHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let cap = self.captured_a11y.clone();
        div()
            .size_full()
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .h(px(30.0))
                    .flex()
                    .child(
                        GridCellButton::new("cell-ok")
                            .icon(gpui_kit::assets::IconName::Check)
                            .label("CELL")
                            .border(CellBorder::Start)
                            .track_focus(&self.cell_handle),
                    )
                    .child(GridCellButton::new("cell-dis").label("DIS").disabled(true)),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        GridBoxedButton::new("boxed-sm")
                            .label("SM")
                            .sm()
                            .selected(true)
                            .track_focus(&self.boxed_handle),
                    )
                    .child(GridBoxedButton::new("boxed-lg").label("LG").lg())
                    .child(
                        GridBoxedButton::new("boxed-dis")
                            .label("OFF")
                            .disabled(true),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        GridBadge::new("WARN")
                            .id("badge-warn")
                            .tone(BadgeTone::Warning),
                    )
                    .child(
                        GridStatusDot::new(gpui_kit::yellow())
                            .id("dot-scaled")
                            .size(8.0)
                            .label("WAIT"),
                    )
                    .child(
                        GridStatusDot::new(gpui_kit::green())
                            .id("dot-bare")
                            .size(8.0),
                    )
                    .child(
                        div()
                            .h(px(20.0))
                            .child(GridSelectionBar::new(true).id("sel-bar")),
                    ),
            )
            .child(
                GridProgressTrack::new("prog-det")
                    .min(0.0)
                    .max(200.0)
                    .value(50.0)
                    .tone(GridTone::Primary)
                    .accessibility_label("Transfer"),
            )
            .child(
                GridProgressTrack::new("prog-indet")
                    .indeterminate(true)
                    .accessibility_label("Pending"),
            )
            .child(
                AlertBanner::new("alert-warn", "Threshold reached")
                    .tone(AlertTone::Warning)
                    .on_surface(true),
            )
            .child(
                AlertBanner::new("alert-info", "Sync complete")
                    .tone(AlertTone::Info)
                    .on_surface(true),
            )
            .child(canvas(
                move |_, window, cx| {
                    let mut nodes = cap.lock().unwrap();
                    nodes.clear();
                    nodes.push(capture_a11y(
                        GridCellButton::new("a11y-cell")
                            .disabled(true)
                            .render(window, cx),
                    ));
                    nodes.push(capture_a11y(
                        GridProgressTrack::new("a11y-prog")
                            .min(10.0)
                            .max(110.0)
                            .value(60.0)
                            .render(window, cx),
                    ));
                    nodes.push(capture_a11y(
                        GridProgressTrack::new("a11y-prog-indet")
                            .indeterminate(true)
                            .render(window, cx),
                    ));
                    nodes.push(capture_a11y(
                        AlertBanner::new("a11y-warn", "Warn")
                            .tone(AlertTone::Warning)
                            .render(window, cx),
                    ));
                    nodes.push(capture_a11y(
                        AlertBanner::new("a11y-info", "Info")
                            .tone(AlertTone::Info)
                            .render(window, cx),
                    ));
                },
                |_, _, _, _| {},
            ))
    }
}

#[gpui_kit::test]
fn upgraded_actions_and_indicators_emit_snapshots_a11y_sizing_and_focus_rings(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_reduce_motion(true);
        apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
    });
    let cell_handle = cx.update(|cx| cx.focus_handle());
    let boxed_handle = cx.update(|cx| cx.focus_handle());
    let captured = Arc::new(Mutex::new(Vec::new()));

    let view = cx.new(|_| ActionsIndicatorsHarness {
        cell_handle: cell_handle.clone(),
        boxed_handle: boxed_handle.clone(),
        captured_a11y: captured.clone(),
    });
    let (_, vcx) = cx.add_window_view(|window, cx| Root::new(view.clone(), window, cx));
    vcx.update(|window, cx| window.draw(cx).clear(cx));

    // Verify ElementSnapshot fields across all 7 widgets.
    vcx.update(|window, _| {
        let cell_dis = test_support::find(window, &[], &"cell-dis".into()).unwrap();
        assert_eq!(cell_dis.role(), Some(Role::Button));
        assert_eq!(cell_dis.disabled(), Some(true));

        let boxed_sm = test_support::find(window, &[], &"boxed-sm".into()).unwrap();
        assert_eq!(boxed_sm.selected(), Some(true));
        assert_eq!(boxed_sm.bounds().size.height, px(24.0));

        let boxed_lg = test_support::find(window, &[], &"boxed-lg".into()).unwrap();
        assert_eq!(boxed_lg.bounds().size.height, px(34.0));

        let boxed_dis = test_support::find(window, &[], &"boxed-dis".into()).unwrap();
        assert_eq!(boxed_dis.disabled(), Some(true));

        let badge = test_support::find(window, &[], &"badge-warn".into()).unwrap();
        assert!(badge.visible());

        let dot_bare = test_support::find(window, &[], &"dot-bare".into()).unwrap();
        assert_eq!(dot_bare.bounds().size.width, px(8.0));
        let dot_scaled = test_support::find(window, &[], &"dot-scaled".into()).unwrap();
        assert!(dot_scaled.visible());

        let sel_bar = test_support::find(window, &[], &"sel-bar".into()).unwrap();
        assert_eq!(sel_bar.selected(), Some(true));
        assert_eq!(sel_bar.bounds().size.width, px(3.0));

        let prog = test_support::find(window, &[], &"prog-det".into()).unwrap();
        assert_eq!(prog.role(), Some(Role::ProgressIndicator));
        assert_eq!(prog.value(), Some("25%"));

        let warn_alert = test_support::find(window, &[], &"alert-warn".into()).unwrap();
        assert_eq!(warn_alert.role(), Some(Role::Alert));
        let info_alert = test_support::find(window, &[], &"alert-info".into()).unwrap();
        assert_eq!(info_alert.role(), Some(Role::Status));
    });

    // Verify AccessKit attributes not surfaced by ElementSnapshot.
    let nodes = captured.lock().unwrap().clone();
    assert!(nodes[0].is_disabled());
    assert_eq!(nodes[1].role(), Role::ProgressIndicator);
    assert_eq!(nodes[1].min_numeric_value(), Some(10.0));
    assert_eq!(nodes[1].max_numeric_value(), Some(110.0));
    assert_eq!(nodes[1].numeric_value(), Some(60.0));
    assert_eq!(nodes[2].role(), Role::ProgressIndicator);
    assert_eq!(nodes[2].numeric_value(), None);
    assert_eq!(nodes[2].value(), None);
    assert_eq!(nodes[3].role(), Role::Alert);
    assert_eq!(nodes[3].live(), Some(Live::Assertive));
    assert_eq!(nodes[4].role(), Role::Status);
    assert_eq!(nodes[4].live(), Some(Live::Polite));

    // Verify Rail Focus on GridCellButton and -2px OuterHalo on GridBoxedButton.
    vcx.update(|window, cx| {
        window.activate_window();
        cell_handle.focus(window, cx);
        window.draw(cx).clear(cx);
    });
    let tab = vcx.update(|_, cx| Keystroke::parse_with_os("tab", cx.platform_info().os).unwrap());
    vcx.simulate_event(KeyDownEvent {
        keystroke: tab.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    vcx.simulate_event(KeyUpEvent { keystroke: tab });
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(vcx.debug_bounds("chrono-focus-ring-halo").is_some());
    assert!(vcx.debug_bounds("chrono-focus-ring-rail").is_none());

    let shift_tab =
        vcx.update(|_, cx| Keystroke::parse_with_os("shift-tab", cx.platform_info().os).unwrap());
    vcx.simulate_event(KeyDownEvent {
        keystroke: shift_tab.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    vcx.simulate_event(KeyUpEvent {
        keystroke: shift_tab,
    });
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(vcx.debug_bounds("chrono-focus-ring-rail").is_some());

    // Verify ui_scale = 2.0 scales GridStatusDot and GridBoxedButton, and RTL renders cleanly.
    vcx.update(|window, cx| {
        LayoutDirection::Rtl.set_global(cx);
        ChronoTheme::apply(
            CHRONOPHOTOGRAPHIC,
            ThemeTypography::default().with_ui_scale(2.0),
            cx,
        );
        window.draw(cx).clear(cx);
        let dot_bare = test_support::find(window, &[], &"dot-bare".into()).unwrap();
        assert_eq!(dot_bare.bounds().size.width, px(16.0));
        let boxed_sm = test_support::find(window, &[], &"boxed-sm".into()).unwrap();
        assert_eq!(boxed_sm.bounds().size.height, px(48.0));
    });

    // Verify FocusableExt + Disableable + Selectable trait ergonomics.
    let cell = GridCellButton::new("trait-cell")
        .focus_ring(false)
        .disabled(true);
    assert!(!cell.is_focus_ring_enabled());
    let boxed = GridBoxedButton::new("trait-boxed")
        .focus_ring(false)
        .selected(true)
        .disabled(true);
    assert!(!boxed.is_focus_ring_enabled());
    assert!(boxed.is_selected());
}
