//! Behavioral, AccessKit (`ElementSnapshot` + `write_a11y_info`), RTL,
//! and `200%` scaling tests for Ticket 11 navigation & layout primitives.

use gpui_kit::accesskit;
use gpui_kit::assets::IconName;
use gpui_kit::base::{LayoutDirection, Root, test_support};
use gpui_kit::{
    AppContext as _, Axis, Context, Element, ElementId, Entity, InteractiveElement as _,
    IntoElement, Modifiers, ParentElement as _, Render, RenderOnce as _, Role, Styled as _,
    TestAppContext, VisualTestContext, Window, WindowAppearance, div, px,
};

use super::layout::{
    BrandPlate, Divider, DividerStyle, EmptyState, PaneBay, PanePlate, PanePlateTone,
    ResizablePane, ResizablePaneGroup, ResizableState, StatusBar, TitleBarPill, TitleBarPillTab,
    TitleBarVariant, Toolbar, ToolbarGroup, WindowTitleBar,
};
use super::navigation::{
    Accordion, AccordionItem, AccordionMode, Collapsible, ScrollArea, ScrollbarMode, TabItem, Tabs,
    TabsVariant,
};
use super::shared::ControlSized;
use crate::palette::{CHRONOPHOTOGRAPHIC, ThemeBackdrop};
use crate::theme::{ChronoTheme, ThemeTypography, apply_theme};

fn capture_a11y(el: impl IntoElement) -> accesskit::Node {
    let el = el.into_element();
    let mut node = accesskit::Node::new(el.a11y_role().unwrap_or(Role::Unknown));
    el.write_a11y_info(&mut node);
    node
}

struct NavLayoutHarness {
    active_tab: &'static str,
    closed_tab: Option<&'static str>,
    acc_expanded: Vec<&'static str>,
    collapsible_open: bool,
    res_state: Entity<ResizableState>,
}

impl Render for NavLayoutHarness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let v_tab = cx.entity();
        let v_close = cx.entity();
        let v_acc = cx.entity();

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .child(WindowTitleBar::new("win-title").title("CHRONOPHOTO"))
            .child(
                Toolbar::new("main-tb")
                    .child(ToolbarGroup::new().child(div().id("tb-a").child("Crop")))
                    .child(div().id("tb-b").child("Rotate")),
            )
            .child(
                Tabs::new("nav-tabs")
                    .variant(TabsVariant::Line)
                    .sm()
                    .selected(self.active_tab)
                    .closable(true)
                    .item(TabItem::new("grid", "GRID").icon(IconName::Folder))
                    .item(TabItem::new("loupe", "LOUPE"))
                    .on_change(move |next, _, cx| {
                        let next = *next;
                        v_tab.update(cx, |s, cx| {
                            s.active_tab = next;
                            cx.notify();
                        });
                    })
                    .on_close(move |closed, _, cx| {
                        let closed = *closed;
                        v_close.update(cx, |s, cx| {
                            s.closed_tab = Some(closed);
                            cx.notify();
                        });
                    })
                    .content(|sel, _, _| div().id("tab-body").child(*sel)),
            )
            .child(
                Tabs::new("seg-tabs")
                    .variant(TabsVariant::Segmented)
                    .wrap(true)
                    .selected("a")
                    .item(TabItem::new("a", "A"))
                    .item(TabItem::new("b", "B")),
            )
            .child(
                Accordion::new("acc-main")
                    .mode(AccordionMode::Single)
                    .expanded(self.acc_expanded.clone())
                    .item(AccordionItem::new("k1", "EXPOSURE", div().child("1/125")))
                    .item(AccordionItem::new("k2", "LENS", div().child("35mm")))
                    .on_expand_change(move |keys, _, cx| {
                        let keys = keys.to_vec();
                        v_acc.update(cx, |s, cx| {
                            s.acc_expanded = keys;
                            cx.notify();
                        });
                    }),
            )
            .child(
                Collapsible::new("col-main")
                    .open(self.collapsible_open)
                    .keep_mounted(true)
                    .child(div().id("col-body").child("Histogram")),
            )
            .child(
                Divider::new()
                    .label("OR")
                    .divider_style(DividerStyle::Dashed),
            )
            .child(
                div().h(px(120.0)).child(
                    ResizablePaneGroup::new(&self.res_state)
                        .id("res-grp")
                        .pane(
                            ResizablePane::new()
                                .default_size(px(180.0))
                                .min_size(px(80.0))
                                .fixed(true)
                                .child("Left"),
                        )
                        .pane(ResizablePane::new().child("Right")),
                ),
            )
            .child(
                div().h(px(80.0)).child(
                    ScrollArea::new("scr-area")
                        .mode(ScrollbarMode::Always)
                        .child(div().h(px(300.0)).child("Scrollable")),
                ),
            )
            .child(
                EmptyState::new("empty-box", "NO FRAMES")
                    .icon(IconName::Folder)
                    .description("Import a roll"),
            )
            .child(
                StatusBar::new("status-bar")
                    .start("READY")
                    .center("ISO 400")
                    .end("142 FRAMES"),
            )
    }
}

fn setup(cx: &mut TestAppContext) -> (&mut VisualTestContext, Entity<NavLayoutHarness>) {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_reduce_motion(true);
        apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
    });
    let mut handle = None;
    let (_, vcx) = cx.add_window_view(|window, cx| {
        let res_state = cx.new(|_| ResizableState::default());
        let view = cx.new(|_| NavLayoutHarness {
            active_tab: "grid",
            closed_tab: None,
            acc_expanded: vec!["k1"],
            collapsible_open: true,
            res_state,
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
fn tabs_accordion_and_collapsible_interactions(cx: &mut TestAppContext) {
    let (vcx, view) = setup(cx);
    let (tab2_center, close0_center, hdr2_center) = vcx.update(|window, _| {
        let panel = test_support::find(window, &[], &(ElementId::from("nav-tabs"), "panel").into())
            .unwrap();
        assert_eq!(panel.role(), Some(Role::TabPanel));
        let tab2 = test_support::find(window, &[], &(ElementId::from("nav-tabs"), "tab-1").into())
            .unwrap();
        let close0 = test_support::find(
            window,
            &[],
            &(ElementId::from("nav-tabs"), "close-0").into(),
        )
        .unwrap();
        let hdr2 = test_support::find(window, &[], &(ElementId::from("acc-main"), "hdr-1").into())
            .unwrap();
        (
            tab2.bounds().center(),
            close0.bounds().center(),
            hdr2.bounds().center(),
        )
    });

    vcx.simulate_click(tab2_center, Modifiers::default());
    vcx.update(|_, cx| assert_eq!(view.read(cx).active_tab, "loupe"));

    vcx.simulate_click(close0_center, Modifiers::default());
    vcx.update(|_, cx| assert_eq!(view.read(cx).closed_tab, Some("grid")));

    vcx.simulate_click(hdr2_center, Modifiers::default());
    vcx.update(|_, cx| assert_eq!(view.read(cx).acc_expanded, vec!["k2"]));
}

#[gpui_kit::test]
fn layout_a11y_mica_titlebar_rtl_and_200_scaling(cx: &mut TestAppContext) {
    let _opts = WindowTitleBar::window_options();
    let (vcx, _) = setup(cx);

    vcx.update(|window, cx| {
        let tb = test_support::find(window, &[], &"main-tb".into()).unwrap();
        assert_eq!(tb.role(), Some(Role::Toolbar));

        let sb = test_support::find(window, &[], &"status-bar".into()).unwrap();
        assert_eq!(sb.role(), Some(Role::ContentInfo));

        let em = test_support::find(window, &[], &"empty-box".into()).unwrap();
        assert_eq!(em.role(), Some(Role::Region));

        let sb_node = capture_a11y(StatusBar::new("a11y-sb").start("OK").render(window, cx));
        assert_eq!(sb_node.role(), Role::ContentInfo);

        let div_node = capture_a11y(Divider::new().axis(Axis::Vertical).render(window, cx));
        assert_eq!(div_node.role(), Role::Unknown);

        // Mica transparent titlebar + RTL + 200% scale
        let mut mica = CHRONOPHOTOGRAPHIC;
        mica.backdrop = ThemeBackdrop::Mica;
        LayoutDirection::Rtl.set_global(cx);
        ChronoTheme::apply(mica, ThemeTypography::default().with_ui_scale(2.0), cx);
        window.draw(cx).clear(cx);
        let tab_h = test_support::find(window, &[], &(ElementId::from("nav-tabs"), "tab-0").into())
            .unwrap()
            .bounds()
            .size
            .height;
        assert_eq!(tab_h, px(48.0));
        LayoutDirection::Ltr.set_global(cx);
    });
}
