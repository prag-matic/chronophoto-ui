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
