use gpui_kit::base::{FocusableExt as _, LayoutDirection, Root, TestSupportExt as _, test_support};
use gpui_kit::{
    AppContext as _, Context, FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent,
    KeyUpEvent, Keystroke, Modifiers, ParentElement as _, Render, Styled as _, TestAppContext,
    Window, div, point, px,
};

use super::{
    ControlSize, ControlSized, FocusRing, GridTooltip, GridTooltipExt, Kbd, LayerPriority,
};
use crate::palette::CHRONOPHOTOGRAPHIC;
use crate::theme::{ChronoTheme, ThemeTypography};
use crate::tokens::DesignTokens;

struct FocusProbe {
    rail_handle: FocusHandle,
    halo_handle: FocusHandle,
    ring_enabled: bool,
}

impl Render for FocusProbe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p_4()
            .gap_4()
            .flex()
            .child(
                div()
                    .id("rail-cell")
                    .relative()
                    .w(px(100.0))
                    .h(px(28.0))
                    .track_focus(&self.rail_handle)
                    .child(
                        FocusRing::rail()
                            .focus_handle(&self.rail_handle)
                            .focus_ring(self.ring_enabled),
                    ),
            )
            .child(
                div()
                    .id("halo-ctrl")
                    .relative()
                    .w(px(100.0))
                    .h(px(28.0))
                    .track_focus(&self.halo_handle)
                    .child(
                        FocusRing::outer_halo()
                            .focus_handle(&self.halo_handle)
                            .focus_ring(self.ring_enabled),
                    ),
            )
    }
}

#[gpui_kit::test]
fn focus_ring_renders_only_for_keyboard_and_tracks_tokens_and_rtl(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::init(cx);
        let tokens = DesignTokens::CHRONO_DEFAULT.with_chrome(
            DesignTokens::CHRONO_DEFAULT
                .chrome
                .with_focus_ring_width(px(3.0)),
        );
        ChronoTheme::apply_with_tokens(CHRONOPHOTOGRAPHIC, ThemeTypography::default(), tokens, cx);
    });

    let rail_handle = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let halo_handle = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let view = cx.new(|_| FocusProbe {
        rail_handle: rail_handle.clone(),
        halo_handle: halo_handle.clone(),
        ring_enabled: true,
    });
    let (_, vcx) = cx.add_window_view(|window, cx| Root::new(view.clone(), window, cx));

    // Programmatic/pointer focus does not render rings (`last_input_was_keyboard() == false`).
    vcx.update(|window, cx| {
        window.activate_window();
        rail_handle.focus(window, cx);
        window.draw(cx).clear(cx);
        assert!(!window.last_input_was_keyboard());
    });
    assert!(vcx.debug_bounds("chrono-focus-ring-rail").is_none());
    assert!(vcx.debug_bounds("chrono-focus-ring-halo").is_none());

    // Keyboard input enables Rail Focus / OuterHalo.
    let tab = vcx.update(|_, cx| Keystroke::parse_with_os("tab", cx.platform_info().os).unwrap());
    vcx.simulate_event(KeyDownEvent {
        keystroke: tab.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    vcx.simulate_event(KeyUpEvent { keystroke: tab });
    vcx.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert!(window.last_input_was_keyboard());
        assert!(halo_handle.is_focused(window));
    });
    let cell_bounds = vcx
        .debug_bounds("chrono-focus-ring-halo")
        .expect("halo bounds");
    // `-3px` outset around a `100x28` box produces `106x34`.
    assert_eq!(cell_bounds.size.width, px(106.0));
    assert_eq!(cell_bounds.size.height, px(34.0));

    // Focus rail_handle via Shift+Tab and verify Rail Focus bounds in LTR & RTL.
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
    vcx.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert!(rail_handle.is_focused(window));
    });
    let rail = vcx
        .debug_bounds("chrono-focus-ring-rail")
        .expect("rail bounds");
    assert_eq!(rail.size.width, px(100.0));
    assert_eq!(rail.size.height, px(28.0));
    vcx.update(|window, cx| {
        LayoutDirection::Rtl.set_global(cx);
        window.draw(cx).clear(cx);
    });
    assert!(vcx.debug_bounds("chrono-focus-ring-rail").is_some());
}

#[gpui_kit::test]
fn grid_tooltip_and_kbd_render_at_tooltip_layer_and_expose_a11y(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::init(cx);
        ChronoTheme::apply(CHRONOPHOTOGRAPHIC, ThemeTypography::default(), cx);
    });

    struct TipProbe;
    impl Render for TipProbe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(
                div()
                    .id("tip-trigger")
                    .absolute()
                    .left(px(16.0))
                    .top(px(16.0))
                    .w(px(80.0))
                    .h(px(28.0))
                    .test_support()
                    .grid_tooltip_with(None, None, |window, cx| {
                        GridTooltip::new("Hover tip")
                            .id("hover-tip")
                            .kbd(Kbd::new(Keystroke::parse("ctrl-s").unwrap()))
                            .build(window, cx)
                    }),
            )
        }
    }

    let (_, vcx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|_| TipProbe);
        Root::new(view, window, cx)
    });
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(vcx.debug_bounds("chrono-grid-tooltip").is_none());

    vcx.simulate_mouse_move(point(px(30.0), px(25.0)), None, Modifiers::default());
    vcx.executor()
        .advance_clock(std::time::Duration::from_millis(600));
    vcx.run_until_parked();
    vcx.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert!(test_support::find(window, &[], &"tip-trigger".into()).is_some());
        assert_eq!(LayerPriority::TOOLTIP, 200);
    });
    assert!(
        vcx.debug_bounds("chrono-grid-tooltip").is_some(),
        "TooltipOverlay should render GridTooltip after show delay"
    );
    assert!(
        vcx.debug_bounds("kbd:ctrl-s").is_some(),
        "GridTooltip should render attached Kbd badge"
    );
}

#[test]
fn control_sized_trait_ergonomics() {
    struct Probe(ControlSize);
    impl ControlSized for Probe {
        fn control_size(mut self, size: ControlSize) -> Self {
            self.0 = size;
            self
        }
    }
    assert_eq!(Probe(ControlSize::Md).sm().0, ControlSize::Sm);
    assert_eq!(Probe(ControlSize::Sm).md().0, ControlSize::Md);
    assert_eq!(Probe(ControlSize::Sm).lg().0, ControlSize::Lg);
}
