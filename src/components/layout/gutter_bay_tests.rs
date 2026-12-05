use crate::components::layout::{
    BrandPlate, PaneBay, PanePlate, PanePlateTone, TitleBarPill, TitleBarPillTab, TitleBarVariant,
    WindowTitleBar,
};
use crate::theme::apply_theme;
use gpui_kit::base::{Root, test_support};
use gpui_kit::{
    AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _, TestAppContext,
    Window, WindowAppearance, div, px,
};

#[gpui_kit::test]
fn guttered_titlebar_pills_and_adaptive_pane_bay(cx: &mut TestAppContext) {
    struct GutteredHarness;
    impl Render for GutteredHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(
                    WindowTitleBar::new("g-tb")
                        .variant(TitleBarVariant::Guttered)
                        .start(
                            TitleBarPill::new("g-brand")
                                .child(BrandPlate::new("CHRONO").bordered(false))
                                .child("0.2"),
                        )
                        .end(
                            TitleBarPill::new("g-tabs")
                                .tab(TitleBarPillTab::new("ONE").active(true))
                                .tab(TitleBarPillTab::new("TWO")),
                        ),
                )
                .child(
                    PaneBay::new("g-bay")
                        .top_inset(false)
                        .child(PanePlate::new("g-side").w(px(180.0)))
                        .child(
                            PanePlate::new("g-main")
                                .tone(PanePlateTone::AdaptiveSurface)
                                .flex_1(),
                        ),
                )
        }
    }

    let (_, vcx) = cx.add_window_view(|window, cx| {
        crate::init(cx);
        apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
        let view = cx.new(|_| GutteredHarness);
        Root::new(view, window, cx)
    });

    vcx.update(|window, cx| {
        window.draw(cx).clear(cx);
        let tb = test_support::find(window, &[], &"g-tb".into())
            .unwrap()
            .bounds();
        let pill = test_support::find(window, &[], &"g-brand".into())
            .unwrap()
            .bounds();
        let bay = test_support::find(window, &[], &"g-bay".into())
            .unwrap()
            .bounds();
        let side = test_support::find(window, &[], &"g-side".into())
            .unwrap()
            .bounds();
        assert_eq!(tb.size.height, px(40.0));
        assert_eq!(pill.size.height, px(24.0));
        assert_eq!(side.top() - bay.top(), px(0.0));
        assert_eq!(side.left() - bay.left(), px(8.0));
    });
}
