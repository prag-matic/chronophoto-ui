use gpui_kit::accesskit::{self, Live};
use gpui_kit::{
    Element, InteractiveElement as _, Role, StatefulInteractiveElement as _, Styled as _, div, px,
};

use super::*;

#[test]
fn a11y_node_write_a11y_info_sets_disabled_live_modal_and_preserves_role() {
    let el = div()
        .id("probe-btn")
        .role(Role::Button)
        .aria_label("Save")
        .a11y_disabled(true)
        .a11y_live(Live::Polite)
        .a11y_modal(true)
        .w(px(40.0));

    assert_eq!(Element::id(&el), Some("probe-btn".into()));
    assert_eq!(el.a11y_role(), Some(Role::Button));

    let mut node = accesskit::Node::new(el.a11y_role().unwrap());
    el.write_a11y_info(&mut node);
    assert!(node.is_disabled());
    assert_eq!(node.live(), Some(Live::Polite));
    assert!(node.is_modal());
    assert_eq!(node.label(), Some("Save"));

    let enabled = div()
        .id("probe-enabled")
        .role(Role::CheckBox)
        .a11y_disabled(false)
        .a11y_modal(false);
    let mut enabled_node = accesskit::Node::new(enabled.a11y_role().unwrap());
    enabled.write_a11y_info(&mut enabled_node);
    assert!(!enabled_node.is_disabled());
    assert_eq!(enabled_node.live(), None);
    assert!(!enabled_node.is_modal());
}

#[cfg(feature = "test-support")]
mod gpui_tests {
    use gpui_kit::accesskit::{self, Live};
    use gpui_kit::base::{Root, TestSupportExt as _, test_support};
    use gpui_kit::{
        AppContext as _, Context, Element, InteractiveElement as _, IntoElement,
        ParentElement as _, Render, RenderOnce, Role, StatefulInteractiveElement as _, Styled as _,
        TestAppContext, Window, canvas, div, px,
    };

    use super::super::*;

    fn rendered_node(el: impl IntoElement) -> accesskit::Node {
        let element = el.into_element();
        let mut node = accesskit::Node::new(element.a11y_role().unwrap_or(Role::Unknown));
        element.write_a11y_info(&mut node);
        node
    }

    struct LiveProbe {
        captured: std::sync::Arc<std::sync::Mutex<Vec<accesskit::Node>>>,
    }

    impl Render for LiveProbe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let captured = self.captured.clone();
            div()
                .size_full()
                .child(
                    div()
                        .id("disabled-div")
                        .role(Role::Button)
                        .aria_label("Disabled Div")
                        .w(px(80.0))
                        .h(px(28.0))
                        .a11y_disabled(true)
                        .test_support(),
                )
                .child(
                    div()
                        .id("modal-div")
                        .role(Role::Dialog)
                        .aria_label("Modal Div")
                        .w(px(120.0))
                        .h(px(80.0))
                        .a11y_modal(true)
                        .test_support(),
                )
                .child(
                    LiveRegion::polite("polite-region")
                        .label("Export ready")
                        .w(px(120.0))
                        .h(px(24.0)),
                )
                .child(
                    LiveRegion::assertive("assertive-region")
                        .label("Connection lost")
                        .w(px(120.0))
                        .h(px(24.0)),
                )
                .child(canvas(
                    move |_, window, cx| {
                        let mut nodes = captured.lock().unwrap();
                        nodes.clear();
                        nodes.push(rendered_node(
                            LiveRegion::polite("p").label("Ok").render(window, cx),
                        ));
                        nodes.push(rendered_node(
                            LiveRegion::assertive("a").label("Err").render(window, cx),
                        ));
                        nodes.push(rendered_node(
                            div().id("m").role(Role::Dialog).a11y_modal(true),
                        ));
                    },
                    |_, _, _, _| {},
                ))
        }
    }

    #[gpui_kit::test]
    fn live_region_and_a11y_ext_emit_accesskit_and_snapshot_state(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let captured = std::sync::Arc::default();
        let view = cx.new(|_| LiveProbe {
            captured: std::sync::Arc::clone(&captured),
        });
        let (_, cx) = cx.add_window_view(|window, cx| Root::new(view.clone(), window, cx));

        cx.update(|window, cx| {
            window.draw(cx).clear(cx);

            let disabled = test_support::find(window, &[], &"disabled-div".into())
                .expect("disabled-div snapshot");
            assert_eq!(disabled.role(), Some(Role::Button));
            assert_eq!(disabled.disabled(), Some(true));
            assert_eq!(disabled.label(), Some("Disabled Div"));

            let modal =
                test_support::find(window, &[], &"modal-div".into()).expect("modal-div snapshot");
            assert_eq!(modal.role(), Some(Role::Dialog));
            assert_eq!(modal.label(), Some("Modal Div"));

            let polite = test_support::find(window, &[], &"polite-region".into())
                .expect("polite-region snapshot");
            assert_eq!(polite.role(), Some(Role::Status));
            assert_eq!(polite.label(), Some("Export ready"));

            let assertive = test_support::find(window, &[], &"assertive-region".into())
                .expect("assertive-region snapshot");
            assert_eq!(assertive.role(), Some(Role::Alert));
            assert_eq!(assertive.label(), Some("Connection lost"));
        });

        let nodes = captured.lock().unwrap();
        assert_eq!(nodes[0].role(), Role::Status);
        assert_eq!(nodes[0].live(), Some(Live::Polite));
        assert_eq!(nodes[1].role(), Role::Alert);
        assert_eq!(nodes[1].live(), Some(Live::Assertive));
        assert!(nodes[2].is_modal());
    }

    struct BlankView;
    impl Render for BlankView {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full()
        }
    }

    struct CustomRoot;
    impl Render for CustomRoot {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(AnnouncerHost::new())
        }
    }

    fn snapshot_label(window: &Window, id: &str) -> Option<String> {
        test_support::find(window, &[], &id.to_owned().into())
            .and_then(|s| s.label().map(str::to_owned))
    }

    #[gpui_kit::test]
    fn announcer_repeats_identical_messages_with_monotonic_seq(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|window, cx| {
            let content = cx.new(|_| BlankView);
            Root::new(content, window, cx)
        });

        cx.update(|window, cx| {
            Announcer::polite("Saved", cx);
            window.draw(cx).clear(cx);
            let first = Announcer::polite_announcement(cx).unwrap().clone();
            assert_eq!(first.message, "Saved");
            assert_eq!(first.seq, 1);
            assert_eq!(
                snapshot_label(window, "chrono-announcer-polite").as_deref(),
                Some("Saved")
            );

            Announcer::polite("Saved", cx);
            Announcer::assertive("Warning", cx);
            window.draw(cx).clear(cx);
            let second = Announcer::polite_announcement(cx).unwrap().clone();
            let assertive = Announcer::assertive_announcement(cx).unwrap().clone();
            assert_eq!(second.message, "Saved");
            assert_eq!(second.seq, 2);
            assert_eq!(assertive.message, "Warning");
            assert_eq!(assertive.seq, 3);
            assert_eq!(
                snapshot_label(window, "chrono-announcer-polite").as_deref(),
                Some("Saved")
            );
            assert_eq!(
                snapshot_label(window, "chrono-announcer-assertive").as_deref(),
                Some("Warning")
            );
        });
    }

    #[gpui_kit::test]
    fn announcer_host_works_in_custom_non_root_window(cx: &mut TestAppContext) {
        cx.update(Announcer::ensure_initialized);
        let (_, cx) = cx.add_window_view(|_, _| CustomRoot);

        cx.update(|window, cx| {
            Announcer::polite("Custom host announcement", cx);
            window.draw(cx).clear(cx);
            assert_eq!(
                snapshot_label(window, "chrono-announcer-polite").as_deref(),
                Some("Custom host announcement")
            );
        });
    }
}
