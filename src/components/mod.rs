//! Modular `RenderOnce` UI primitives, layouts, forms, navigation, overlays, menus, and data.
//!
//! Each category is gated by an individual Cargo feature bundled under `components-core`,
//! reading [`crate::theme::ChronoTheme`] via `cx.chrono()` inside [`gpui_kit::RenderOnce::render`].

pub mod shared;

#[cfg(feature = "components-actions")]
pub mod actions;
#[cfg(feature = "components-data")]
pub mod data;
#[cfg(feature = "components-feedback")]
pub mod feedback;
#[cfg(feature = "components-forms")]
pub mod forms;
#[cfg(feature = "components-indicators")]
pub mod indicators;
#[cfg(feature = "components-layout")]
pub mod layout;
#[cfg(feature = "components-menus")]
pub mod menus;
#[cfg(feature = "components-navigation")]
pub mod navigation;
#[cfg(feature = "components-overlays")]
pub mod overlays;

#[cfg(all(test, feature = "test-support", feature = "components-core"))]
mod actions_indicators_tests;
#[cfg(all(test, feature = "test-support", feature = "components-core"))]
mod data_p1_tests;
#[cfg(all(test, feature = "test-support", feature = "components-core"))]
mod feedback_p1_tests;
#[cfg(all(test, feature = "test-support", feature = "components-core"))]
mod forms_p1_tests;
#[cfg(all(test, feature = "test-support", feature = "components-core"))]
mod forms_tests;
#[cfg(all(test, feature = "test-support", feature = "components-core"))]
mod hardening_tests;
#[cfg(all(test, feature = "test-support", feature = "components-core"))]
mod layout_navigation_overlays_tests;
#[cfg(all(test, feature = "test-support", feature = "components-core"))]
mod media_elements_tests;
#[cfg(all(test, feature = "test-support", feature = "components-core"))]
mod nav_layout_p1_tests;
#[cfg(all(test, feature = "test-support", feature = "components-core"))]
mod overlays_menus_p1_tests;
#[cfg(all(test, feature = "test-support", feature = "components-core"))]
mod reflow_rtl_tests;

#[cfg(all(test, feature = "test-support", feature = "components-core"))]
mod gpui_tests {
    use super::{
        actions::{GridBoxedButton, GridCellButton},
        forms::{GridCompactInputRow, GridInputBox},
        indicators::{AlertBanner, GridBadge, GridProgressTrack, GridSelectionBar, GridStatusDot},
        layout::{BrandPlate, GridKvRow, GridSectionHeader, SashAxis, SplitSash},
        navigation::{GridCheckOptionRow, GridDropdownSurface, GridNavRow},
        overlays::{GridModalFooter, ModalBackdrop, ModalPlate},
        shared::{AlertTone, BadgeTone, CellBorder, ControlSized as _, GridTone, NavRowTone},
    };
    use crate::theme::apply_theme;
    use gpui_kit::assets::{IconName, IconNamed};
    use gpui_kit::component::input::InputState;
    use gpui_kit::{
        AppContext, IntoElement, ParentElement, SharedString, TestAppContext, WindowAppearance,
        div, px,
    };

    #[derive(Clone, Copy)]
    enum CustomIcon {
        Logo,
    }

    impl IconNamed for CustomIcon {
        fn path(self) -> SharedString {
            match self {
                Self::Logo => "brand/logo.svg".into(),
            }
        }
    }

    #[gpui_kit::test]
    fn components_render_with_chrono_theme_and_custom_icons(cx: &mut TestAppContext) {
        let (window, cx) = cx.add_window_view(|window, cx| {
            gpui_kit::init(cx);
            apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);

            let input_state = cx.new(|cx| InputState::new(window, cx));

            struct GalleryView {
                input_state: gpui_kit::Entity<InputState>,
            }

            impl gpui_kit::Render for GalleryView {
                fn render(
                    &mut self,
                    _window: &mut gpui_kit::Window,
                    _cx: &mut gpui_kit::Context<Self>,
                ) -> impl IntoElement {
                    div()
                        .child(
                            BrandPlate::new("CHRONO")
                                .logo_icon(CustomIcon::Logo)
                                .subtitle("v0.1.0"),
                        )
                        .child(
                            GridSectionHeader::new("SECTION")
                                .tone(GridTone::Surface)
                                .trailing_badge(GridBadge::new("3").tone(BadgeTone::Accent)),
                        )
                        .child(GridSelectionBar::new(true))
                        .child(
                            GridCellButton::new("btn-custom")
                                .icon(CustomIcon::Logo)
                                .label("Custom")
                                .tone(GridTone::Primary)
                                .border(CellBorder::Both),
                        )
                        .child(
                            GridBoxedButton::new("btn-boxed")
                                .icon(IconName::Plus)
                                .label("Add")
                                .md(),
                        )
                        .child(
                            GridNavRow::new("nav-all", IconName::Folder, "ALL")
                                .selected(true)
                                .trailing_count(Some(12))
                                .tone(NavRowTone::SurfaceSelection),
                        )
                        .child(GridKvRow::new("KEY", GridStatusDot::new(gpui_kit::red())))
                        .child(GridInputBox::new(&self.input_state))
                        .child(GridCompactInputRow::new("URL", &self.input_state))
                        .child(
                            GridDropdownSurface::new("dd")
                                .child(GridCheckOptionRow::new("opt-1", "Option 1").selected(true)),
                        )
                        .child(GridProgressTrack::new("progress-sample").height(px(8.0)))
                        .child(
                            AlertBanner::new("alert-sample", "Something failed")
                                .tone(AlertTone::Danger)
                                .action(
                                    GridCellButton::new("dismiss")
                                        .icon(IconName::X)
                                        .tone(GridTone::Danger),
                                ),
                        )
                        .child(
                            SplitSash::new("sash", SashAxis::Vertical)
                                .active(true)
                                .snapped(true)
                                .readout("240 px · DEFAULT"),
                        )
                        .child(ModalBackdrop::new(
                            "smoke-modal",
                            ModalPlate::new(px(400.0))
                                .child(div().child("Body"))
                                .footer(
                                    GridModalFooter::new()
                                        .child(GridCellButton::new("ok").label("OK")),
                                ),
                        ))
                }
            }

            GalleryView { input_state }
        });

        let _ = (window, cx);
    }

    #[gpui_kit::test]
    fn focus_ring_causes_zero_layout_shift_on_cells_and_neighbors(cx: &mut TestAppContext) {
        use gpui_kit::base::ElementExt as _;
        use gpui_kit::{Bounds, Context, FocusHandle, Render, Styled, Window};
        use std::sync::{Arc, Mutex};

        type Pair = Arc<
            Mutex<(
                Option<Bounds<gpui_kit::Pixels>>,
                Option<Bounds<gpui_kit::Pixels>>,
            )>,
        >;
        cx.update(|cx| gpui_kit::init(cx));
        let focus_first = cx.update(|cx| cx.focus_handle());
        let captured: Pair = Arc::default();

        struct RowProbe {
            focus_first: FocusHandle,
            captured: Pair,
        }

        impl Render for RowProbe {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let c1 = self.captured.clone();
                let c2 = self.captured.clone();
                div()
                    .h(px(32.0))
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .h_full()
                            .on_prepaint(move |b, _, _| c1.lock().unwrap().0 = Some(b))
                            .child(
                                GridCellButton::new("c1")
                                    .label("End")
                                    .border(CellBorder::End)
                                    .track_focus(&self.focus_first),
                            ),
                    )
                    .child(
                        div()
                            .h_full()
                            .on_prepaint(move |b, _, _| c2.lock().unwrap().1 = Some(b))
                            .child(
                                GridCellButton::new("c2")
                                    .label("Both")
                                    .border(CellBorder::Both),
                            ),
                    )
            }
        }

        let view = cx.new(|_| RowProbe {
            focus_first: focus_first.clone(),
            captured: captured.clone(),
        });
        let (_, cx) = cx.add_window_view(|window, cx| {
            apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
            gpui_kit::base::Root::new(view.clone(), window, cx)
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let unfocused = *captured.lock().unwrap();
        assert!(unfocused.0.is_some() && unfocused.1.is_some());

        cx.update(|window, cx| {
            window.activate_window();
            focus_first.focus(window, cx);
            window.draw(cx).clear(cx);
            assert!(!window.last_input_was_keyboard());
        });
        cx.simulate_keystrokes("tab");
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
            assert!(window.last_input_was_keyboard());
        });
        let focused = *captured.lock().unwrap();
        assert_eq!(focused, unfocused);
    }

    #[gpui_kit::test]
    fn alert_banner_height_matches_with_and_without_actions(cx: &mut TestAppContext) {
        use gpui_kit::base::ElementExt as _;
        use gpui_kit::{Bounds, Context, Pixels, Render, Styled, Window};
        use std::sync::{Arc, Mutex};
        type BoundsPair = Arc<Mutex<(Option<Bounds<Pixels>>, Option<Bounds<Pixels>>)>>;
        cx.update(|cx| gpui_kit::init(cx));
        let captured: BoundsPair = Arc::default();
        struct BannerProbe(BoundsPair);
        impl Render for BannerProbe {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let c1 = self.0.clone();
                let c2 = self.0.clone();
                div()
                    .w(px(500.0))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .on_prepaint(move |b, _, _| c1.lock().unwrap().0 = Some(b))
                            .child(
                                AlertBanner::new("banner-with-action", "With action")
                                    .tone(AlertTone::Danger)
                                    .action_cell(GridCellButton::new("retry").label("RETRY")),
                            ),
                    )
                    .child(
                        div()
                            .on_prepaint(move |b, _, _| c2.lock().unwrap().1 = Some(b))
                            .child(
                                AlertBanner::new("banner-no-action", "No action")
                                    .tone(AlertTone::Accent),
                            ),
                    )
            }
        }

        let view = cx.new(|_| BannerProbe(captured.clone()));
        let (_, cx) = cx.add_window_view(|window, cx| {
            apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
            gpui_kit::base::Root::new(view.clone(), window, cx)
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let (with_action, without_action) = *captured.lock().unwrap();
        let h = with_action.expect("with action").size.height;
        assert_eq!(h, px(32.0));
        assert_eq!(h, without_action.expect("without action").size.height);
    }
}
