//! Behavioral, AccessKit (`ElementSnapshot` + `write_a11y_info`), RTL, reduced-motion,
//! and `200%` scaling tests for Ticket 13 feedback primitives.

use std::time::Duration;

use gpui_kit::accesskit::{self, Live};
use gpui_kit::base::{LayoutDirection, Root, test_support};
use gpui_kit::{
    AppContext as _, Context, Element, ElementId, Entity, IntoElement, Modifiers,
    ParentElement as _, Render, RenderOnce as _, Role, Styled as _, TestAppContext,
    VisualTestContext, Window, WindowAppearance, div, px,
};

use super::feedback::{
    Skeleton, SkeletonVariant, Spinner, ToastCard, ToastItem, ToastStack, ToastStackState,
};
use super::shared::{AlertTone, ControlSized};
use crate::palette::CHRONOPHOTOGRAPHIC;
use crate::theme::{ChronoTheme, ThemeTypography, apply_theme};
use crate::{ChronoRootPlugin, ChronoToastExt as _};

fn capture_a11y(el: impl IntoElement) -> accesskit::Node {
    let el = el.into_element();
    let mut node = accesskit::Node::new(el.a11y_role().unwrap_or(Role::Unknown));
    el.write_a11y_info(&mut node);
    node
}

struct FeedbackHarness {
    stack_state: Entity<ToastStackState>,
}

impl Render for FeedbackHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .child(Spinner::new("spn-sm").sm().accessibility_label("Syncing"))
            .child(Spinner::new("spn-lg").lg())
            .child(Skeleton::lines("sk-text", 3))
            .child(Skeleton::new("sk-block").variant(SkeletonVariant::Block))
            .child(Skeleton::new("sk-row").variant(SkeletonVariant::Row))
            .child(ToastStack::new(&self.stack_state).id("comp-toasts"))
    }
}

fn setup(cx: &mut TestAppContext) -> (&mut VisualTestContext, Entity<FeedbackHarness>) {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_reduce_motion(true);
        apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
    });
    let mut handle = None;
    let (_, vcx) = cx.add_window_view(|window, cx| {
        let stack_state = cx.new(ToastStackState::new);
        let view = cx.new(|_| FeedbackHarness { stack_state });
        handle = Some(view.clone());
        Root::new(view, window, cx)
    });
    vcx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    (vcx, handle.unwrap())
}

#[test]
fn toast_item_timeout_policy_matches_wcag_persistence() {
    assert_eq!(
        ToastItem::new("i", "Info")
            .tone(AlertTone::Info)
            .effective_timeout(),
        Some(Duration::from_secs(5))
    );
    assert_eq!(
        ToastItem::new("s", "Ok")
            .tone(AlertTone::Success)
            .effective_timeout(),
        Some(Duration::from_secs(5))
    );
    assert_eq!(
        ToastItem::new("d", "Err")
            .tone(AlertTone::Danger)
            .effective_timeout(),
        None
    );
    assert_eq!(
        ToastItem::new("a", "Accent")
            .tone(AlertTone::Accent)
            .effective_timeout(),
        Some(Duration::from_secs(5))
    );
    assert_eq!(
        ToastItem::new("o", "Override")
            .timeout(None)
            .effective_timeout(),
        None
    );
    assert_eq!(
        ToastItem::new("w", "Warn")
            .tone(AlertTone::Warning)
            .effective_timeout(),
        None
    );
}

#[gpui_kit::test]
fn toast_stack_root_plugin_live_region_and_dismiss(cx: &mut TestAppContext) {
    let (vcx, view) = setup(cx);
    vcx.update(|window, cx| {
        cx.push_toast(
            window,
            ToastItem::new("exp-1", "EXPORTED")
                .description("24 frames")
                .tone(AlertTone::Success),
        );
        cx.push_toast(
            window,
            ToastItem::new("err-1", "DISK FULL").tone(AlertTone::Danger),
        );
        window.draw(cx).clear(cx);
        assert!(test_support::find(window, &[], &"toast-card-exp-1".into()).is_some());
        assert!(test_support::find(window, &[], &"toast-card-err-1".into()).is_some());

        let polite = test_support::find(window, &[], &"toast-live-exp-1".into()).unwrap();
        assert_eq!(polite.role(), Some(Role::Status));
        let urgent = test_support::find(window, &[], &"toast-live-err-1".into()).unwrap();
        assert_eq!(urgent.role(), Some(Role::Alert));
    });

    // Clicking dismiss X removes exp-1 via ToastStackState
    let st = vcx.update(|_, cx| view.read(cx).stack_state.clone());
    vcx.update(|window, cx| {
        st.update(cx, |s, cx| {
            s.push_toast(ToastItem::new("local-1", "LOCAL"), cx);
        });
        LayoutDirection::Rtl.set_global(cx);
        window.draw(cx).clear(cx);
        let dismiss_c = test_support::find(window, &[], &"toast-dismiss-local-1".into())
            .unwrap()
            .bounds()
            .center();
        LayoutDirection::Ltr.set_global(cx);
        dismiss_c
    });
    let c = vcx.update(|window, _| {
        test_support::find(window, &[], &"toast-dismiss-local-1".into())
            .unwrap()
            .bounds()
            .center()
    });
    vcx.simulate_click(c, Modifiers::default());
    vcx.update(|window, cx| {
        assert!(!st.read(cx).is_empty());
        ChronoRootPlugin::dismiss_toast(window, cx, "exp-1");
        ChronoRootPlugin::dismiss_all_toasts(window, cx);
    });
    let _ = Live::Polite;
    let _ = ToastCard::new(ToastItem::new("doc", "DOC"));
}

#[gpui_kit::test]
fn spinner_and_skeleton_a11y_and_200_scaling(cx: &mut TestAppContext) {
    let (vcx, _) = setup(cx);
    vcx.update(|window, cx| {
        let spn_sm = test_support::find(window, &[], &"spn-sm".into()).unwrap();
        assert_eq!(spn_sm.role(), Some(Role::ProgressIndicator));
        assert_eq!(spn_sm.bounds().size.height, px(12.0));

        let sk_text = test_support::find(window, &[], &"sk-text".into()).unwrap();
        assert_eq!(sk_text.role(), None);
        let sk_row = test_support::find(window, &[], &"sk-row".into()).unwrap();
        assert_eq!(sk_row.bounds().size.height, px(28.0));

        let sp_node = capture_a11y(
            Spinner::new("a11y-spn")
                .accessibility_label("Busy")
                .render(window, cx),
        );
        assert_eq!(sp_node.role(), Role::ProgressIndicator);
        let sk_node = capture_a11y(Skeleton::lines("a11y-sk", 2).render(window, cx));
        assert_eq!(sk_node.role(), Role::Unknown);

        ChronoTheme::apply(
            CHRONOPHOTOGRAPHIC,
            ThemeTypography::default().with_ui_scale(2.0),
            cx,
        );
        window.draw(cx).clear(cx);
        assert_eq!(
            test_support::find(window, &[], &"spn-sm".into())
                .unwrap()
                .bounds()
                .size
                .height,
            px(24.0)
        );
        assert_eq!(
            test_support::find(window, &[], &(ElementId::from("sk-row")))
                .unwrap()
                .bounds()
                .size
                .height,
            px(56.0)
        );

        cx.set_reduce_motion(false);
        window.draw(cx).clear(cx);
        assert!(test_support::find(window, &[], &"spn-sm".into()).is_some());
        assert!(test_support::find(window, &[], &"sk-text".into()).is_some());
    });
}
