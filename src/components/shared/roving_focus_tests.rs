use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui_kit::base::{LayoutDirection, Root};
use gpui_kit::{
    AppContext as _, Context, FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent,
    KeyUpEvent, Keystroke, ParentElement as _, Render, StatefulInteractiveElement as _,
    Styled as _, TestAppContext, VisualTestContext, Window, div, px,
};

use super::{RovingAxis, RovingFocusGroup, RovingFocusItem};
use crate::palette::CHRONOPHOTOGRAPHIC;
use crate::theme::{ChronoTheme, ThemeTypography};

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

struct GroupHarness {
    axis: RovingAxis,
    wrap: bool,
    typeahead: bool,
    active_index: Option<usize>,
    before: FocusHandle,
    after: FocusHandle,
    handles: Vec<FocusHandle>,
    disabled: Vec<bool>,
    labels: Vec<&'static str>,
    focus_changes: Rc<RefCell<Vec<usize>>>,
    clicks: Rc<Cell<usize>>,
    escapes: Rc<Cell<usize>>,
}

impl Render for GroupHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let focus_changes = self.focus_changes.clone();
        let clicks = self.clicks.clone();
        let escapes = self.escapes.clone();
        let items = (0..self.handles.len()).map(|idx| {
            let clicks = clicks.clone();
            RovingFocusItem::new(("item", idx))
                .w(px(30.0))
                .h(px(24.0))
                .disabled(self.disabled[idx])
                .typeahead_label(self.labels[idx])
                .track_focus(&self.handles[idx])
                .on_click(move |_, _, _| clicks.set(clicks.get() + 1))
        });

        div()
            .size_full()
            .on_key_down(move |ev: &KeyDownEvent, _, _| {
                if ev.keystroke.key == "escape" {
                    escapes.set(escapes.get() + 1);
                }
            })
            .child(div().id("before").size(px(10.0)).track_focus(&self.before))
            .child(
                RovingFocusGroup::new("roving-group")
                    .axis(self.axis)
                    .wrap(self.wrap)
                    .typeahead(self.typeahead)
                    .active_index(self.active_index)
                    .on_focus_change(move |idx, _, _| focus_changes.borrow_mut().push(idx))
                    .children(items),
            )
            .child(div().id("after").size(px(10.0)).track_focus(&self.after))
    }
}

fn focused_idx(handles: &[FocusHandle], window: &Window) -> Option<usize> {
    handles.iter().position(|h| h.is_focused(window))
}

#[gpui_kit::test]
fn roving_vertical_navigation_skips_disabled_wraps_and_remembers_tab_stop(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::init(cx);
        ChronoTheme::apply(CHRONOPHOTOGRAPHIC, ThemeTypography::default(), cx);
    });
    let before = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let after = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let handles: Vec<_> = (0..4).map(|_| cx.update(|cx| cx.focus_handle())).collect();
    let changes: Rc<RefCell<Vec<usize>>> = Rc::default();
    let clicks = Rc::new(Cell::new(0));
    let escapes = Rc::new(Cell::new(0));

    let view = cx.new(|_| GroupHarness {
        axis: RovingAxis::Vertical,
        wrap: true,
        typeahead: false,
        active_index: Some(1),
        before: before.clone(),
        after: after.clone(),
        handles: handles.clone(),
        disabled: vec![false, false, true, false],
        labels: vec!["Alpha", "Beta", "Gamma", "Delta"],
        focus_changes: changes.clone(),
        clicks: clicks.clone(),
        escapes,
    });
    let (_, vcx) = cx.add_window_view(|window, cx| {
        before.focus(window, cx);
        Root::new(view.clone(), window, cx)
    });
    vcx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
        window.draw(cx).clear(cx);
        window.focus_next(cx);
        window.draw(cx).clear(cx);
        assert_eq!(focused_idx(&handles, window), Some(1));
    });

    // Down skips disabled index 2 -> lands on 3; Down wraps -> 0; Up wraps -> 3; End/Home.
    press_key(vcx, "down");
    vcx.update(|w, _| assert_eq!(focused_idx(&handles, w), Some(3)));
    press_key(vcx, "down");
    vcx.update(|w, _| assert_eq!(focused_idx(&handles, w), Some(0)));
    press_key(vcx, "up");
    vcx.update(|w, _| assert_eq!(focused_idx(&handles, w), Some(3)));
    press_key(vcx, "home");
    vcx.update(|w, _| assert_eq!(focused_idx(&handles, w), Some(0)));
    press_key(vcx, "end");
    vcx.update(|w, _| assert_eq!(focused_idx(&handles, w), Some(3)));

    // Enter activates item untouched.
    press_key(vcx, "enter");
    assert_eq!(clicks.get(), 1);
    assert_eq!(*changes.borrow(), vec![3, 0, 3, 0, 3]);

    // Single tab stop out to `after`, then Shift+Tab re-enters remembered index 3 (not active_index 1).
    vcx.update(|window, cx| {
        window.focus_next(cx);
        window.draw(cx).clear(cx);
        assert!(after.is_focused(window));
        window.focus_prev(cx);
        window.draw(cx).clear(cx);
        assert_eq!(focused_idx(&handles, window), Some(3));
    });
}

#[gpui_kit::test]
fn roving_horizontal_rtl_grid_nowrap_and_typeahead(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::init(cx);
        ChronoTheme::apply(CHRONOPHOTOGRAPHIC, ThemeTypography::default(), cx);
        LayoutDirection::Rtl.set_global(cx);
    });
    let before = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let after = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let handles: Vec<_> = (0..6).map(|_| cx.update(|cx| cx.focus_handle())).collect();
    let changes: Rc<RefCell<Vec<usize>>> = Rc::default();
    let clicks = Rc::new(Cell::new(0));
    let escapes = Rc::new(Cell::new(0));

    let view = cx.new(|_| GroupHarness {
        axis: RovingAxis::Grid { columns: 3 },
        wrap: false,
        typeahead: true,
        active_index: None,
        before: before.clone(),
        after: after.clone(),
        handles: handles.clone(),
        disabled: vec![false, false, false, true, false, false],
        labels: vec!["Apricot", "Banana", "Cherry", "Date", "Elderberry", "Fig"],
        focus_changes: changes.clone(),
        clicks: clicks.clone(),
        escapes: escapes.clone(),
    });
    let (_, vcx) = cx.add_window_view(|window, cx| {
        before.focus(window, cx);
        Root::new(view.clone(), window, cx)
    });
    vcx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
        window.draw(cx).clear(cx);
        window.focus_next(cx);
        window.draw(cx).clear(cx);
        assert_eq!(focused_idx(&handles, window), Some(0));
    });

    // In RTL, "left" advances forward (0 -> 1), "right" moves backward (1 -> 0).
    press_key(vcx, "left");
    vcx.update(|w, _| assert_eq!(focused_idx(&handles, w), Some(1)));
    // Down in 3-column grid moves 1 -> 4; wrap=false clamps at 4 on another Down.
    press_key(vcx, "down");
    vcx.update(|w, _| assert_eq!(focused_idx(&handles, w), Some(4)));
    press_key(vcx, "down");
    vcx.update(|w, _| assert_eq!(focused_idx(&handles, w), Some(4)));
    // Right in RTL moves 4 -> 2 (skipping disabled 3!).
    press_key(vcx, "right");
    vcx.update(|w, _| assert_eq!(focused_idx(&handles, w), Some(2)));
    // Typeahead 'f' jumps to "Fig" (index 5).
    press_key(vcx, "f");
    vcx.update(|w, _| assert_eq!(focused_idx(&handles, w), Some(5)));

    // Unhandled keys like Escape must still propagate when typeahead is enabled.
    press_key(vcx, "escape");
    assert_eq!(escapes.get(), 1);
}
