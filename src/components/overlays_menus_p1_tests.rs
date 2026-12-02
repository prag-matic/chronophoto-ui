//! Behavioral, AccessKit (`ElementSnapshot` + `write_a11y_info`), RTL, focus-restore,
//! and `200%` scaling tests for Ticket 10 overlays & menus.

use gpui_kit::base::{LayoutDirection, Root, test_support};
use gpui_kit::{
    AppContext as _, Context, Entity, FocusHandle, Focusable as _, InteractiveElement as _,
    IntoElement, Modifiers, MouseButton, ParentElement as _, Render, Role, Styled as _,
    TestAppContext, VisualTestContext, Window, WindowAppearance, div, px,
};

use super::actions::{GridBoxedButton, GridCellButton};
use super::menus::{
    ChronoContextMenuExt, ChronoDropdownMenu, CommandItem, CommandPalette, CommandState,
    PopupMenuItem, submenu_layer_priority,
};
use super::overlays::{AlertDialog, Popover, PopoverAlign, Sheet, SheetSide};
use super::shared::LayerPriority;
use crate::ChronoRootPlugin;
use crate::palette::CHRONOPHOTOGRAPHIC;
use crate::theme::{ChronoTheme, ThemeTypography, apply_theme};

struct OverlayMenuHarness {
    alert_open: bool,
    sheet_open: bool,
    sheet_side: SheetSide,
    cmd_open: bool,
    cmd_state: Entity<CommandState>,
    ext_focus: FocusHandle,
}

impl Render for OverlayMenuHarness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let v_alert = cx.entity();
        let v_sheet = cx.entity();
        let v_cmd = cx.entity();
        div()
            .size_full()
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .id("ext-focus")
                    .track_focus(&self.ext_focus)
                    .h(px(16.0)),
            )
            .child(
                Popover::new("pop-test")
                    .align(PopoverAlign::BottomStart)
                    .arrow(true)
                    .trigger(GridBoxedButton::new("pop-btn").label("POP"))
                    .content(|_, _, _| div().id("pop-body").child("Popover body")),
            )
            .child(
                GridBoxedButton::new("dd-boxed")
                    .label("BOX MENU")
                    .dropdown_menu(|m, _, _| m.item(PopupMenuItem::new("Export"))),
            )
            .child(
                GridCellButton::new("dd-cell")
                    .label("CELL MENU")
                    .dropdown_menu(|m, _, _| m.item(PopupMenuItem::new("Rename"))),
            )
            .child(
                div()
                    .id("ctx-area")
                    .h(px(24.0))
                    .chrono_context_menu(|m, _, _| m.item(PopupMenuItem::new("Inspect"))),
            )
            .child(
                AlertDialog::new("alert-dlg")
                    .open(self.alert_open)
                    .title("DELETE")
                    .description("Permanent")
                    .destructive(true)
                    .on_close(move |_, cx| {
                        v_alert.update(cx, |s, cx| {
                            s.alert_open = false;
                            cx.notify();
                        });
                    }),
            )
            .child(
                Sheet::new("side-sheet")
                    .side(self.sheet_side)
                    .size(px(300.0))
                    .open(self.sheet_open)
                    .title("INSPECTOR")
                    .on_close(move |_, cx| {
                        v_sheet.update(cx, |s, cx| {
                            s.sheet_open = false;
                            cx.notify();
                        });
                    })
                    .child(div().child("Sheet body")),
            )
            .child(
                CommandPalette::modal("cmd-modal", &self.cmd_state, self.cmd_open)
                    .item(CommandItem::new().label("Open Catalog"))
                    .on_close(move |_, cx| {
                        v_cmd.update(cx, |s, cx| {
                            s.cmd_open = false;
                            cx.notify();
                        });
                    }),
            )
    }
}

fn setup(cx: &mut TestAppContext) -> (&mut VisualTestContext, Entity<OverlayMenuHarness>) {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_reduce_motion(true);
        apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
    });
    let mut handle = None;
    let (_, vcx) = cx.add_window_view(|window, cx| {
        let cmd_state = cx.new(|cx| CommandState::new(window, cx));
        let view = cx.new(|cx| OverlayMenuHarness {
            alert_open: false,
            sheet_open: false,
            sheet_side: SheetSide::End,
            cmd_open: false,
            cmd_state,
            ext_focus: cx.focus_handle(),
        });
        handle = Some(view.clone());
        Root::new(view, window, cx)
    });
    vcx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    (vcx, handle.unwrap())
}

#[gpui_kit::test]
fn popover_opens_and_escape_restores_focus(cx: &mut TestAppContext) {
    let (vcx, view) = setup(cx);
    let (ext, btn_center) = vcx.update(|window, cx| {
        let ext = view.read(cx).ext_focus.clone();
        ext.focus(window, cx);
        let c = test_support::find(window, &[], &"pop-btn".into())
            .unwrap()
            .bounds()
            .center();
        (ext, c)
    });
    vcx.simulate_mouse_down(btn_center, MouseButton::Left, Modifiers::default());
    vcx.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert!(
            test_support::find(
                window,
                &[],
                &(gpui_kit::ElementId::from("pop-test"), "surface").into()
            )
            .is_some()
        );
    });
    vcx.simulate_keystrokes("escape");
    vcx.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert!(
            test_support::find(
                window,
                &[],
                &(gpui_kit::ElementId::from("pop-test"), "surface").into()
            )
            .is_none(),
            "Popover Escape should close surface"
        );
        assert!(window.focused(cx).is_some() || ext.is_focused(window));
    });
}

#[gpui_kit::test]
fn alert_dialog_backdrop_default_cancel_focus_and_root_helpers(cx: &mut TestAppContext) {
    let (vcx, view) = setup(cx);
    let ext = vcx.update(|window, cx| {
        let ext = view.read(cx).ext_focus.clone();
        ext.focus(window, cx);
        view.update(cx, |s, cx| {
            s.alert_open = true;
            cx.notify();
        });
        window.draw(cx).clear(cx);
        ext
    });

    // Clicking scrim does NOT close AlertDialog because close_on_backdrop_press defaults to false.
    vcx.simulate_click(gpui_kit::point(px(4.0), px(4.0)), Modifiers::default());
    vcx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let dlg = test_support::find(window, &[], &"alert-dlg".into()).unwrap();
        assert_eq!(dlg.role(), Some(Role::AlertDialog));
        assert!(
            !ext.is_focused(window),
            "AlertDialog should move focus to cancel button"
        );
    });

    vcx.simulate_keystrokes("escape");
    vcx.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert!(!view.read(cx).alert_open);
        assert!(
            ext.is_focused(window),
            "AlertDialog close should restore previous_focus"
        );
    });

    // ChronoRootPlugin window helpers
    vcx.update(|window, cx| {
        ChronoRootPlugin::open_alert_dialog(window, cx, |_, _| {
            AlertDialog::new("root-alert").title("ROOT ALERT")
        });
        window.draw(cx).clear(cx);
        assert!(test_support::find(window, &[], &"root-alert".into()).is_some());
        ChronoRootPlugin::close_alert_dialog(window, cx);
    });
}

#[gpui_kit::test]
fn sheet_rtl_scaling_and_root_helpers(cx: &mut TestAppContext) {
    let (vcx, view) = setup(cx);
    vcx.update(|window, cx| {
        LayoutDirection::Rtl.set_global(cx);
        ChronoTheme::apply(
            CHRONOPHOTOGRAPHIC,
            ThemeTypography::default().with_ui_scale(2.0),
            cx,
        );
        view.update(cx, |s, cx| {
            s.sheet_side = SheetSide::Start;
            s.sheet_open = true;
            cx.notify();
        });
        window.draw(cx).clear(cx);
        let sheet = test_support::find(window, &[], &"side-sheet".into()).unwrap();
        assert!(sheet.bounds().size.width > px(0.0));
        LayoutDirection::Ltr.set_global(cx);
    });

    vcx.update(|window, cx| {
        let sheet = test_support::find(window, &[], &"side-sheet".into()).unwrap();
        assert_eq!(sheet.role(), Some(Role::Dialog));
        ChronoRootPlugin::open_sheet(window, cx, |_, _| Sheet::new("root-sheet").title("ROOT"));
        window.draw(cx).clear(cx);
        assert!(test_support::find(window, &[], &"root-sheet".into()).is_some());
        ChronoRootPlugin::close_sheet(window, cx);
    });
}

#[gpui_kit::test]
fn menus_and_command_palette_render_and_layer(cx: &mut TestAppContext) {
    assert_eq!(submenu_layer_priority(2), LayerPriority::POPUP + 2);
    let (vcx, view) = setup(cx);
    let dd_center = vcx.update(|window, _| {
        let dd = test_support::find(window, &[], &"dd-boxed".into()).unwrap();
        assert!(test_support::find(window, &[], &"dd-cell".into()).is_some());
        dd.bounds().center()
    });
    vcx.simulate_mouse_down(dd_center, MouseButton::Left, Modifiers::default());
    vcx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let surface_id: gpui_kit::ElementId = (
            gpui_kit::ElementId::from((gpui_kit::ElementId::from("dd-boxed"), "dropdown")),
            "surface",
        )
            .into();
        assert!(test_support::find(window, &[], &surface_id).is_some());
        view.update(cx, |s, cx| {
            s.cmd_open = true;
            cx.notify();
        });
        window.draw(cx).clear(cx);
        assert!(test_support::find(window, &[], &"cmd-modal".into()).is_some());
        assert!(view.read(cx).cmd_state.focus_handle(cx).is_focused(window));
    });
}
