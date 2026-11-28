//! Sidebar specimen index and display calibration controls.

use chronophoto_ui::components::actions::GridCellButton;
use chronophoto_ui::components::indicators::GridBadge;
use chronophoto_ui::components::layout::GridSectionHeader;
use chronophoto_ui::components::navigation::GridNavRow;
use chronophoto_ui::palette::BUILTIN_THEME_PRESETS;
use chronophoto_ui::prelude::*;
use gpui_kit::*;

use crate::GalleryApp;
use crate::sections;

impl GalleryApp {
    pub(crate) fn render_sidebar(&self, width: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = cx.chrono().palette;
        let all_sections = sections::all();
        let total_count: usize = all_sections.iter().filter_map(|s| s.meta().count).sum();
        let is_mica_theme = BUILTIN_THEME_PRESETS
            .iter()
            .find(|p| p.id == self.config.theme_id)
            .is_some_and(|p| p.is_mica);
        let is_os_dark = matches!(
            self.config.os_appearance,
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );

        div()
            .w(px(width))
            .h_full()
            .flex_shrink_0()
            .bg(palette.chrome_bg.hsla())
            .flex()
            .flex_col()
            .child(
                GridSectionHeader::new("SPECIMENS")
                    .tone(GridTone::Chrome)
                    .trailing_badge(
                        GridBadge::new(format!("{}px", width.round() as i32))
                            .tone(BadgeTone::Muted),
                    ),
            )
            .child(
                GridNavRow::new("nav-all", IconName::LayoutGrid, "ALL SPECIMENS")
                    .selected(self.active_section_id.is_none())
                    .trailing_count(Some(total_count))
                    .tone(NavRowTone::Chrome)
                    .on_click(cx.listener(|app, _, _, cx| {
                        app.active_section_id = None;
                        cx.notify();
                    })),
            )
            .children(all_sections.iter().enumerate().map(|(idx, sec)| {
                let meta = sec.meta();
                let selected = self.active_section_id == Some(meta.id);
                GridNavRow::new(("nav", idx), meta.icon, meta.title)
                    .selected(selected)
                    .trailing_count(meta.count)
                    .tone(NavRowTone::Chrome)
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.active_section_id = Some(meta.id);
                        cx.notify();
                    }))
            }))
            .child(div().flex_1())
            .child(GridSectionHeader::new("CALIBRATION").tone(GridTone::Chrome))
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .h(px(30.0))
                            .w_full()
                            .border_b_1()
                            .border_color(palette.chrome_border.hsla())
                            .flex()
                            .items_stretch()
                            .children([0.90_f32, 1.00, 1.10, 1.25].into_iter().enumerate().map(
                                |(idx, scale)| {
                                    let active = (self.config.ui_scale - scale).abs() < 0.005;
                                    let pct = (scale * 100.0).round() as i32;
                                    let btn = GridCellButton::new(("scale-preset", pct as usize))
                                        .label(format!("{pct}%"))
                                        .compact(true)
                                        .tone(GridTone::Chrome)
                                        .border(if idx < 3 {
                                            CellBorder::Right
                                        } else {
                                            CellBorder::None
                                        })
                                        .on_click(cx.listener(move |app, _, window, cx| {
                                            app.config.set_ui_scale(scale);
                                            app.apply_theme_to_window(window, cx);
                                            app.record_action(
                                                format!("Set UI scale to {pct}%"),
                                                cx,
                                            );
                                        }));
                                    let btn = if active {
                                        btn.rest_bg(palette.surface_selected.hsla())
                                            .rest_fg(palette.accent.hsla())
                                    } else {
                                        btn
                                    };
                                    div().flex_1().min_w_0().h_full().child(btn)
                                },
                            )),
                    )
                    .when(is_mica_theme, |el| {
                        let system_mica = self.config.theme_id == "mica-system";
                        let mica_btn = GridCellButton::new("toggle-mica")
                            .icon(IconName::Layers)
                            .label(if self.config.simulated_mica_available {
                                "MICA: ON"
                            } else {
                                "MICA: FALLBACK"
                            })
                            .tooltip("Toggle native Mica vs opaque fallback palette")
                            .tone(GridTone::Chrome)
                            .compact(true)
                            .on_click(cx.listener(|app, _, window, cx| {
                                app.config.simulated_mica_available =
                                    !app.config.simulated_mica_available;
                                app.apply_theme_to_window(window, cx);
                                app.record_action("Toggled Mica availability simulation", cx);
                            }));
                        let mica_btn = if self.config.simulated_mica_available {
                            mica_btn
                                .rest_bg(palette.surface_selected.hsla())
                                .rest_fg(palette.accent.hsla())
                        } else {
                            mica_btn
                        };
                        el.child(
                            div()
                                .h(px(30.0))
                                .w_full()
                                .border_b_1()
                                .border_color(palette.chrome_border.hsla())
                                .flex()
                                .items_stretch()
                                .when(system_mica, |row| {
                                    row.child(
                                        div().flex_1().min_w_0().h_full().child(
                                            GridCellButton::new("toggle-appearance")
                                                .icon(if is_os_dark {
                                                    IconName::Moon
                                                } else {
                                                    IconName::Sun
                                                })
                                                .label(if is_os_dark {
                                                    "OS: DARK"
                                                } else {
                                                    "OS: LIGHT"
                                                })
                                                .tooltip(
                                                    "Toggle simulated OS dark/light appearance",
                                                )
                                                .tone(GridTone::Chrome)
                                                .border(CellBorder::Right)
                                                .compact(true)
                                                .on_click(cx.listener(|app, _, window, cx| {
                                                    app.config.os_appearance =
                                                        match app.config.os_appearance {
                                                            WindowAppearance::Dark
                                                            | WindowAppearance::VibrantDark => {
                                                                WindowAppearance::Light
                                                            }
                                                            _ => WindowAppearance::Dark,
                                                        };
                                                    app.apply_theme_to_window(window, cx);
                                                    app.record_action(
                                                        "Toggled simulated OS appearance",
                                                        cx,
                                                    );
                                                })),
                                        ),
                                    )
                                })
                                .child(div().flex_1().min_w_0().h_full().child(mica_btn)),
                        )
                    }),
            )
    }
}
