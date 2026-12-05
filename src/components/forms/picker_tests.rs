use gpui_kit::base::{Root, test_support};
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, Modifiers, ParentElement as _, Render,
    Styled as _, TestAppContext, Window, WindowAppearance, div,
};

use super::{Combobox, ComboboxState, Select, SelectOption, SelectState};
use crate::theme::apply_theme;

#[gpui_kit::test]
fn select_and_combobox_click_to_open(cx: &mut TestAppContext) {
    struct PickerHarness(
        Entity<SelectState<&'static str>>,
        Entity<ComboboxState<&'static str>>,
    );
    impl Render for PickerHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let opts = vec![
                SelectOption::new("a", "Alpha"),
                SelectOption::new("b", "Beta"),
            ];
            div()
                .flex()
                .child(Select::new(&self.0).id("clk-sel").options(opts.clone()))
                .child(Combobox::new(&self.1).id("clk-cmb").options(opts))
        }
    }

    let mut sel_ref = None;
    let mut cmb_ref = None;
    let (_, vcx) = cx.add_window_view(|window, cx| {
        crate::init(cx);
        apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
        let s = cx.new(SelectState::new);
        let c = cx.new(|cx| ComboboxState::new(window, cx));
        sel_ref = Some(s.clone());
        cmb_ref = Some(c.clone());
        let view = cx.new(|_| PickerHarness(s, c));
        Root::new(view, window, cx)
    });
    vcx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });

    let (sel_pos, cmb_pos) = vcx.update(|window, _| {
        (
            test_support::find(window, &[], &"clk-sel".into())
                .unwrap()
                .bounds()
                .center(),
            test_support::find(window, &[], &"clk-cmb".into())
                .unwrap()
                .bounds()
                .center(),
        )
    });

    vcx.simulate_click(sel_pos, Modifiers::default());
    vcx.update(|_, cx| assert!(sel_ref.unwrap().read(cx).is_open()));
    vcx.simulate_click(cmb_pos, Modifiers::default());
    vcx.update(|_, cx| assert!(cmb_ref.unwrap().read(cx).is_open()));
}

#[gpui_kit::test]
fn select_opens_below_by_default_and_flips_above_near_bottom(cx: &mut TestAppContext) {
    struct PlacementHarness {
        top_sel: Entity<SelectState<&'static str>>,
        bot_sel: Entity<SelectState<&'static str>>,
    }
    impl Render for PlacementHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let opts = vec![
                SelectOption::new("a", "Alpha"),
                SelectOption::new("b", "Beta"),
                SelectOption::new("c", "Gamma"),
                SelectOption::new("d", "Delta"),
            ];
            div()
                .size_full()
                .flex()
                .flex_col()
                .justify_between()
                .child(
                    Select::new(&self.top_sel)
                        .id("top-sel")
                        .options(opts.clone()),
                )
                .child(Select::new(&self.bot_sel).id("bot-sel").options(opts))
        }
    }

    let mut top_ref = None;
    let mut bot_ref = None;
    let (_, vcx) = cx.add_window_view(|window, cx| {
        crate::init(cx);
        apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
        let top = cx.new(SelectState::new);
        let bot = cx.new(SelectState::new);
        top_ref = Some(top.clone());
        bot_ref = Some(bot.clone());
        let view = cx.new(|_| PlacementHarness {
            top_sel: top,
            bot_sel: bot,
        });
        Root::new(view, window, cx)
    });
    vcx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });

    let eid = |base: &'static str, part: &'static str| -> gpui_kit::ElementId {
        (gpui_kit::ElementId::from(base), part).into()
    };

    // Top select should open below its trigger.
    let top_center = vcx.update(|window, _| {
        test_support::find(window, &[], &"top-sel".into())
            .unwrap()
            .bounds()
            .center()
    });
    vcx.simulate_click(top_center, Modifiers::default());
    vcx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let trig = test_support::find(window, &[], &"top-sel".into())
            .unwrap()
            .bounds();
        let surf = test_support::find(window, &[], &eid("top-sel", "surface"))
            .unwrap()
            .bounds();
        assert!(
            surf.top() >= trig.bottom(),
            "top select should open below trigger: surf={surf:?}, trig={trig:?}"
        );
    });

    // Bottom select should flip dynamically above its trigger.
    let bot_center = vcx.update(|window, _| {
        test_support::find(window, &[], &"bot-sel".into())
            .unwrap()
            .bounds()
            .center()
    });
    vcx.simulate_click(bot_center, Modifiers::default());
    vcx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let trig = test_support::find(window, &[], &"bot-sel".into())
            .unwrap()
            .bounds();
        let surf = test_support::find(window, &[], &eid("bot-sel", "surface"))
            .unwrap()
            .bounds();
        assert!(
            surf.bottom() <= trig.top(),
            "bottom select should flip above trigger: surf={surf:?}, trig={trig:?}"
        );
    });
}
