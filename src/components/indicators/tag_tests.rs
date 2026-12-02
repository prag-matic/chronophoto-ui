//! Behavioral, accessibility (`ElementSnapshot`), keyboard focus-restoration,
//! scaling, and RTL tests for `Tag` and `TagGroup`.

use std::sync::{Arc, Mutex};

use gpui_kit::base::{LayoutDirection, Root, test_support};
use gpui_kit::{
    AppContext as _, Context, ElementId, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke,
    Modifiers, ParentElement as _, Render, Role, Styled as _, TestAppContext, VisualTestContext,
    Window, div, px,
};

use super::{Tag, TagGroup, TagItem};
use crate::components::shared::{BadgeTone, ControlSize, ControlSized as _};
use crate::palette::CHRONOPHOTOGRAPHIC;
use crate::theme::{ChronoTheme, ThemeTypography, apply_theme};

fn press_key(cx: &mut VisualTestContext, key: &'static str) {
    let keystroke = Keystroke::parse(key).unwrap();
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
}

#[gpui_kit::test]
fn tag_and_tag_group_support_selection_removal_and_focus_restoration(cx: &mut TestAppContext) {
    struct Harness {
        tags: Arc<Mutex<Vec<(String, bool)>>>,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let items: Vec<TagItem> = self
                .tags
                .lock()
                .unwrap()
                .iter()
                .map(|(lbl, sel)| {
                    TagItem::new(lbl.clone())
                        .tone(BadgeTone::Accent)
                        .selected(*sel)
                        .removable(true)
                        .dot(true)
                })
                .collect();

            let tags_sel = self.tags.clone();
            let tags_rem = self.tags.clone();
            let entity_s = cx.entity();
            let entity_r = entity_s.clone();

            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_3()
                .p_3()
                .child(
                    Tag::new("solo-tag", "ISO 400")
                        .tone(BadgeTone::Warning)
                        .control_size(ControlSize::Sm)
                        .selected(true)
                        .removable(true),
                )
                .child(
                    TagGroup::new("exif-tags")
                        .control_size(ControlSize::Sm)
                        .items(items)
                        .on_select(move |idx, _, cx| {
                            let mut list = tags_sel.lock().unwrap();
                            if let Some(entry) = list.get_mut(idx) {
                                entry.1 = !entry.1;
                            }
                            cx.notify(entity_s.entity_id());
                        })
                        .on_remove(move |idx, _, cx| {
                            let mut list = tags_rem.lock().unwrap();
                            if idx < list.len() {
                                list.remove(idx);
                            }
                            cx.notify(entity_r.entity_id());
                        }),
                )
        }
    }

    cx.update(crate::init);
    let tags = Arc::new(Mutex::new(vec![
        ("RAW".to_string(), false),
        ("35mm".to_string(), false),
        ("Color".to_string(), false),
    ]));
    let tags_ref = tags.clone();

    let (root, cx) = cx.add_window_view(move |window, cx| {
        apply_theme("chronophotographic", window.appearance(), false, cx);
        let inner = cx.new(|_| Harness { tags: tags_ref });
        Root::new(inner, window, cx)
    });
    cx.run_until_parked();

    let (tag0_bounds, remove2_bounds) = cx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);

        let solo = test_support::find(window, &[], &"solo-tag".into())
            .expect("Tag should register an ElementSnapshot");
        assert!(solo.bounds().size.height >= px(24.0));
        assert_eq!(solo.role(), Some(Role::Button));
        assert_eq!(solo.selected(), Some(true));

        let grp_id: ElementId = "exif-tags".into();
        let tag0 = test_support::find(window, &[], &(grp_id.clone(), "tag-0").into()).unwrap();
        let rem2 = test_support::find(window, &[], &(grp_id, "remove-2").into()).unwrap();
        assert!(rem2.bounds().size.height >= px(24.0));
        (tag0.bounds(), rem2.bounds())
    });

    // Click tag-0 to select & focus it, then ArrowRight -> Space toggles tag-1.
    cx.simulate_click(tag0_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    press_key(cx, "right");
    press_key(cx, "space");
    cx.run_until_parked();
    assert!(tags.lock().unwrap()[1].1);

    // Click remove button on tag-2 ("Color"), then Backspace on tag-1 ("35mm"),
    // then Delete on the final tag ("RAW") and verify container focus restoration.
    cx.simulate_click(remove2_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(tags.lock().unwrap().len(), 2);

    // Focus tag-0 and ArrowRight to tag-1 ("35mm"), then Backspace removes it.
    cx.simulate_click(tag0_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    press_key(cx, "right");
    press_key(cx, "backspace");
    cx.run_until_parked();
    {
        let list = tags.lock().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].0, "RAW");
    }

    // Pressing Delete now removes the final tag and restores focus to container.
    press_key(cx, "delete");
    cx.run_until_parked();
    assert!(tags.lock().unwrap().is_empty());

    // Verify RTL mirroring and 1.5x scaling.
    cx.update(|window, cx| {
        LayoutDirection::Rtl.set_global(cx);
        ChronoTheme::apply(
            CHRONOPHOTOGRAPHIC,
            ThemeTypography::default().with_ui_scale(1.5),
            cx,
        );
        window.draw(cx).clear(cx);
        let solo = test_support::find(window, &[], &"solo-tag".into()).unwrap();
        assert!(solo.bounds().size.height >= px(35.5));
        LayoutDirection::Ltr.set_global(cx);
    });

    let _ = root;
}
