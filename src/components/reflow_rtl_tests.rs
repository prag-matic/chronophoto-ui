//! Deterministic `100%` vs `200%` (`ui_scale = 2.0`, `rem_size = 32px`) reflow and RTL bounds
//! verification across desktop (`1024x768`) and inspector (`360px`) frames.

use gpui_kit::base::{
    LayoutDirection, LogicalStyledExt as _, Root, TestSupportExt as _, test_support,
};
use gpui_kit::component::input::InputState;
use gpui_kit::{
    AppContext as _, Bounds, Context, ElementId, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Render, Styled as _, TestAppContext, VisualTestContext, Window,
    WindowAppearance, div, px,
};

use super::actions::GridBoxedButton;
use super::forms::{Checkbox, FormField, GridInputBox, NumberInput, Slider, SliderState, Switch};
use super::indicators::{AlertBanner, GridBadge};
use super::layout::{StatusBar, Toolbar, ToolbarGroup, WindowTitleBar};
use super::navigation::{TabItem, Tabs};
use super::shared::{AlertTone, BadgeTone, ControlSized as _};
use crate::palette::CHRONOPHOTOGRAPHIC;
use crate::theme::{ChronoTheme, ThemeTypography, apply_theme};

fn snap_bounds(window: &Window, id: &ElementId) -> Bounds<Pixels> {
    test_support::find(window, &[], id)
        .unwrap_or_else(|| panic!("missing element snapshot for {id:?}"))
        .bounds()
}

fn assert_bounds_inside(child: Bounds<Pixels>, container: Bounds<Pixels>, label: &str) {
    assert!(
        child.size.width > px(0.0) && child.size.height > px(0.0),
        "{label} has zero size: {child:?}"
    );
    assert!(
        child.left() >= container.left() - px(0.5) && child.right() <= container.right() + px(0.5),
        "{label} overflows horizontally: child={child:?}, container={container:?}"
    );
}

fn assert_interactive_floor(bounds: Bounds<Pixels>, label: &str) {
    assert!(
        bounds.size.height >= px(24.0) && bounds.size.width >= px(24.0),
        "{label} below 24px interactive target floor: {bounds:?}"
    );
}

fn assert_no_overlap(a: Bounds<Pixels>, b: Bounds<Pixels>, label: &str) {
    let separated_x = a.right() <= b.left() + px(0.5) || b.right() <= a.left() + px(0.5);
    let separated_y = a.bottom() <= b.top() + px(0.5) || b.bottom() <= a.top() + px(0.5);
    assert!(
        separated_x || separated_y,
        "{label} siblings overlap: a={a:?}, b={b:?}"
    );
}

struct DesktopShellHarness;

impl Render for DesktopShellHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("desktop-frame")
            .w(px(1024.0))
            .h(px(768.0))
            .flex()
            .flex_col()
            .gap_2()
            .test_support()
            .child(WindowTitleBar::new("reflow-titlebar").title("CHRONOPHOTO"))
            .child(
                Toolbar::new("reflow-toolbar").child(
                    ToolbarGroup::new()
                        .child(
                            GridBoxedButton::new("tb-btn-a")
                                .label("EXPORT")
                                .min_w(px(80.0)),
                        )
                        .child(
                            GridBoxedButton::new("tb-btn-b")
                                .label("COMPARE")
                                .min_w(px(80.0)),
                        )
                        .child(GridBadge::new("RAW").tone(BadgeTone::Accent)),
                ),
            )
            .child(
                Tabs::new("reflow-tabs")
                    .selected("grid")
                    .item(TabItem::new("grid", "GRID"))
                    .item(TabItem::new("loupe", "LOUPE"))
                    .content(|sel, _, _| div().child(*sel)),
            )
            .child(StatusBar::new("reflow-status").start("Ready").end("100%"))
    }
}

struct InspectorFormHarness {
    input_state: Entity<InputState>,
    slider_state: Entity<SliderState>,
    num_state: Entity<InputState>,
}

impl Render for InspectorFormHarness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("inspector-frame")
            .w(px(360.0))
            .flex()
            .flex_col()
            .gap_2()
            .test_support()
            .child(
                FormField::new("Label").id("ff-name").child(
                    GridInputBox::new(&self.input_state)
                        .id("inp-name")
                        .md()
                        .w_full(),
                ),
            )
            .child(
                div()
                    .id("toggle-row")
                    .flex_row_dir(cx)
                    .gap_2()
                    .child(Checkbox::new("chk-raw").label("RAW").checked(true))
                    .child(Switch::new("sw-hdr").label("HDR").checked(false)),
            )
            .child(
                div().id("sld-ev").test_support().child(
                    Slider::new(&self.slider_state)
                        .id("sld-ev-ctrl")
                        .label("EV"),
                ),
            )
            .child(
                div().id("num-iso").test_support().child(
                    NumberInput::new(&self.num_state)
                        .id("num-iso-ctrl")
                        .step(100.0),
                ),
            )
            .child(AlertBanner::new("alert-warn", "Clipping detected").tone(AlertTone::Warning))
    }
}

fn open_harness<V: Render + 'static>(
    cx: &mut TestAppContext,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_reduce_motion(true);
        apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
    });
    let (_, vcx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| build(window, cx));
        Root::new(view, window, cx)
    });
    vcx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    vcx
}

#[gpui_kit::test]
fn desktop_shell_100_vs_200_reflow_and_rtl(cx: &mut TestAppContext) {
    let vcx = open_harness(cx, |_, _| DesktopShellHarness);
    let mut h_100 = px(0.0);

    vcx.update(|window, _| {
        assert_eq!(window.rem_size(), px(16.0));
        let frame = snap_bounds(window, &"desktop-frame".into());
        let tb = snap_bounds(window, &"reflow-titlebar".into());
        let toolbar = snap_bounds(window, &"reflow-toolbar".into());
        let btn_a = snap_bounds(window, &"tb-btn-a".into());
        let btn_b = snap_bounds(window, &"tb-btn-b".into());
        let tab_0 = snap_bounds(window, &(ElementId::from("reflow-tabs"), "tab-0").into());
        let status = snap_bounds(window, &"reflow-status".into());

        for (b, name) in [
            (tb, "titlebar"),
            (toolbar, "toolbar"),
            (btn_a, "btn_a"),
            (btn_b, "btn_b"),
            (tab_0, "tab_0"),
            (status, "status"),
        ] {
            assert_bounds_inside(b, frame, name);
        }
        assert_interactive_floor(btn_a, "btn_a@100");
        assert_interactive_floor(btn_b, "btn_b@100");
        assert_interactive_floor(tab_0, "tab_0@100");
        assert_no_overlap(btn_a, btn_b, "toolbar buttons@100");
        assert_no_overlap(tb, toolbar, "titlebar vs toolbar@100");
        assert_no_overlap(toolbar, tab_0, "toolbar vs tabs@100");
        assert!(btn_a.left() < btn_b.left(), "LTR order expected");
        h_100 = btn_a.size.height;
    });

    vcx.update(|window, cx| {
        ChronoTheme::apply(
            CHRONOPHOTOGRAPHIC,
            ThemeTypography::default().with_ui_scale(2.0),
            cx,
        );
        window.draw(cx).clear(cx);
        assert_eq!(window.rem_size(), px(32.0));

        let frame = snap_bounds(window, &"desktop-frame".into());
        let btn_a = snap_bounds(window, &"tb-btn-a".into());
        let btn_b = snap_bounds(window, &"tb-btn-b".into());
        let tab_0 = snap_bounds(window, &(ElementId::from("reflow-tabs"), "tab-0").into());
        let status = snap_bounds(window, &"reflow-status".into());

        assert!(btn_a.size.height > h_100, "200% scale must grow button");
        assert_interactive_floor(btn_a, "btn_a@200");
        assert_interactive_floor(tab_0, "tab_0@200");
        assert_bounds_inside(btn_a, frame, "btn_a@200");
        assert_bounds_inside(btn_b, frame, "btn_b@200");
        assert_bounds_inside(status, frame, "status@200");
        assert_no_overlap(btn_a, btn_b, "toolbar buttons@200");

        LayoutDirection::Rtl.set_global(cx);
        window.draw(cx).clear(cx);
        let btn_a_rtl = snap_bounds(window, &"tb-btn-a".into());
        let btn_b_rtl = snap_bounds(window, &"tb-btn-b".into());
        assert!(btn_a_rtl.left() > btn_b_rtl.left(), "RTL must mirror order");
        assert_no_overlap(btn_a_rtl, btn_b_rtl, "toolbar buttons@rtl");
        assert_bounds_inside(btn_a_rtl, frame, "btn_a@rtl");
        LayoutDirection::Ltr.set_global(cx);
    });
}

#[gpui_kit::test]
fn inspector_form_360_100_vs_200_reflow_and_rtl(cx: &mut TestAppContext) {
    let vcx = open_harness(cx, |window, cx| InspectorFormHarness {
        input_state: cx.new(|cx| InputState::new(window, cx)),
        slider_state: cx.new(|_| SliderState::new().min(-2.0).max(2.0).default_value(0.5)),
        num_state: cx.new(|cx| InputState::new(window, cx).default_value("400")),
    });

    vcx.update(|window, cx| {
        for (scale, expected_rem) in [(1.0, px(16.0)), (2.0, px(32.0))] {
            ChronoTheme::apply(
                CHRONOPHOTOGRAPHIC,
                ThemeTypography::default().with_ui_scale(scale),
                cx,
            );
            window.draw(cx).clear(cx);
            assert_eq!(window.rem_size(), expected_rem);

            let frame = snap_bounds(window, &"inspector-frame".into());
            let ff = snap_bounds(window, &"ff-name".into());
            let inp = snap_bounds(window, &"inp-name".into());
            let chk = snap_bounds(window, &"chk-raw".into());
            let sw = snap_bounds(window, &"sw-hdr".into());
            let sld = snap_bounds(window, &"sld-ev".into());
            let num = snap_bounds(window, &"num-iso".into());
            let alert = snap_bounds(window, &"alert-warn".into());

            for (b, name) in [
                (ff, "ff"),
                (inp, "inp"),
                (chk, "chk"),
                (sw, "sw"),
                (sld, "sld"),
                (num, "num"),
                (alert, "alert"),
            ] {
                assert_bounds_inside(b, frame, name);
            }
            assert_interactive_floor(inp, "inp");
            assert_interactive_floor(chk, "chk");
            assert_interactive_floor(sw, "sw");
            assert_interactive_floor(num, "num");
            assert_no_overlap(chk, sw, "checkbox vs switch");
            assert_no_overlap(ff, sld, "field vs slider");
            assert_no_overlap(sld, num, "slider vs number");
            assert_no_overlap(num, alert, "number vs alert");
        }

        LayoutDirection::Rtl.set_global(cx);
        window.draw(cx).clear(cx);
        let frame = snap_bounds(window, &"inspector-frame".into());
        let chk_rtl = snap_bounds(window, &"chk-raw".into());
        let sw_rtl = snap_bounds(window, &"sw-hdr".into());
        assert!(chk_rtl.left() > sw_rtl.left(), "RTL must mirror row");
        assert_no_overlap(chk_rtl, sw_rtl, "checkbox vs switch@rtl");
        assert_bounds_inside(chk_rtl, frame, "chk@rtl");
        LayoutDirection::Ltr.set_global(cx);
    });
}
