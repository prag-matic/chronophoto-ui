//! Sidebar specimen index, state mode selector, and display calibration controls.

use chronophoto_ui::components::actions::GridCellButton;
use chronophoto_ui::components::indicators::GridBadge;
use chronophoto_ui::components::layout::GridSectionHeader;
use chronophoto_ui::components::navigation::GridNavRow;
use chronophoto_ui::palette::{
    BUILTIN_THEME_PRESETS, HIGH_CONTRAST_DARK, HIGH_CONTRAST_LIGHT, ThemePalette,
};
use chronophoto_ui::prelude::*;
use gpui_kit::base::LayoutDirection;
use gpui_kit::*;

use crate::GalleryApp;
use crate::sections;
use crate::state::SpecimenStateMode;

fn cal_btn(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    active: bool,
    border: CellBorder,
    palette: &ThemePalette,
) -> GridCellButton {
    let btn = GridCellButton::new(id)
        .label(label)
        .compact(true)
        .tone(GridTone::Chrome)
        .border(border);
    if active {
        btn.rest_bg(palette.surface_selected.hsla())
            .rest_fg(palette.accent.hsla())
    } else {
        btn
    }
}

fn cal_row(palette: &ThemePalette) -> Div {
    div()
        .h(px(30.0))
        .w_full()
        .border_b_1()
        .border_color(palette.chrome_border.hsla())
        .flex()
        .items_stretch()
}

impl GalleryApp {
    pub(crate) fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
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
            .id("sidebar-scroll")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .child(
                GridSectionHeader::new("SPECIMENS")
                    .tone(GridTone::Chrome)
                    .trailing_badge(
                        GridBadge::new(format!("{} CATS", all_sections.len()))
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
                GridNavRow::new(("nav", idx), meta.icon, meta.title)
                    .selected(self.active_section_id == Some(meta.id))
                    .trailing_count(meta.count)
                    .tone(NavRowTone::Chrome)
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.active_section_id = Some(meta.id);
                        cx.notify();
                    }))
            }))
            .child(div().flex_1())
            .child(GridSectionHeader::new("SPECIMEN STATE").tone(GridTone::Chrome))
            .child(self.render_state_row(cx))
            .child(GridSectionHeader::new("CALIBRATION").tone(GridTone::Chrome))
            .child(self.render_scale_row(cx))
            .child(self.render_a11y_toggles_row(cx))
            .child(self.render_hc_row(cx))
            .when(is_mica_theme, |el| {
                el.child(self.render_mica_row(is_os_dark, cx))
            })
    }

    fn render_state_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = cx.chrono().palette;
        cal_row(&palette).children(SpecimenStateMode::ALL.into_iter().enumerate().map(
            |(idx, mode)| {
                let border = if idx < 4 {
                    CellBorder::End
                } else {
                    CellBorder::None
                };
                let btn = cal_btn(
                    ("state-mode", idx),
                    mode.label(),
                    self.specimen_state == mode,
                    border,
                    &palette,
                )
                .on_click(cx.listener(move |app, _, _, cx| {
                    app.specimen_state = mode;
                    app.all_list_state.remeasure();
                    app.record_action(format!("Specimen state: {}", mode.label()), cx);
                }));
                div().flex_1().min_w_0().h_full().child(btn)
            },
        ))
    }

    fn render_scale_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = cx.chrono().palette;
        cal_row(&palette).children(
            [0.75_f32, 1.00, 1.25, 1.50, 2.00]
                .into_iter()
                .enumerate()
                .map(|(idx, scale)| {
                    let active = (self.config.ui_scale - scale).abs() < 0.005;
                    let pct = (scale * 100.0).round() as i32;
                    let border = if idx < 4 {
                        CellBorder::End
                    } else {
                        CellBorder::None
                    };
                    let btn = cal_btn(
                        ("scale-preset", pct as usize),
                        format!("{pct}%"),
                        active,
                        border,
                        &palette,
                    )
                    .on_click(cx.listener(move |app, _, window, cx| {
                        app.config.set_ui_scale(scale);
                        app.apply_theme_to_window(window, cx);
                        app.record_action(format!("Set UI scale to {pct}%"), cx);
                    }));
                    div().flex_1().min_w_0().h_full().child(btn)
                }),
        )
    }

    fn render_a11y_toggles_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = cx.chrono().palette;
        let rtl_btn = cal_btn(
            "toggle-rtl",
            if self.rtl { "RTL: ON" } else { "RTL: OFF" },
            self.rtl,
            CellBorder::End,
            &palette,
        )
        .on_click(cx.listener(|app, _, window, cx| {
            app.rtl = !app.rtl;
            let dir = if app.rtl {
                LayoutDirection::Rtl
            } else {
                LayoutDirection::Ltr
            };
            dir.set_global(cx);
            window.refresh();
            app.record_action(
                if app.rtl {
                    "Enabled RTL"
                } else {
                    "Enabled LTR"
                },
                cx,
            );
        }));
        let motion_btn = cal_btn(
            "toggle-reduce-motion",
            if self.reduce_motion {
                "MOTION: OFF"
            } else {
                "MOTION: ON"
            },
            self.reduce_motion,
            CellBorder::None,
            &palette,
        )
        .on_click(cx.listener(|app, _, _, cx| {
            app.reduce_motion = !app.reduce_motion;
            cx.set_reduce_motion(app.reduce_motion);
            app.record_action(
                if app.reduce_motion {
                    "Reduce Motion ON"
                } else {
                    "Reduce Motion OFF"
                },
                cx,
            );
        }));
        cal_row(&palette)
            .child(div().flex_1().min_w_0().h_full().child(rtl_btn))
            .child(div().flex_1().min_w_0().h_full().child(motion_btn))
    }

    fn render_hc_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = cx.chrono().palette;
        cal_row(&palette).children(
            [
                (HIGH_CONTRAST_DARK.id, "HC DARK"),
                (HIGH_CONTRAST_LIGHT.id, "HC LIGHT"),
            ]
            .into_iter()
            .enumerate()
            .map(|(idx, (id, lbl))| {
                let border = if idx == 0 {
                    CellBorder::End
                } else {
                    CellBorder::None
                };
                let btn = cal_btn(
                    ("hc-preset", idx),
                    lbl,
                    self.config.theme_id == id,
                    border,
                    &palette,
                )
                .on_click(cx.listener(move |app, _, window, cx| {
                    app.config.theme_id = id;
                    app.apply_theme_to_window(window, cx);
                    app.record_action(format!("Applied {lbl}"), cx);
                }));
                div().flex_1().min_w_0().h_full().child(btn)
            }),
        )
    }

    fn render_mica_row(&self, is_os_dark: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = cx.chrono().palette;
        let system_mica = self.config.theme_id == "mica-system";
        let next_appearance = if is_os_dark {
            WindowAppearance::Light
        } else {
            WindowAppearance::Dark
        };
        let mica_btn = cal_btn(
            "toggle-mica",
            if self.config.simulated_mica_available {
                "MICA: ON"
            } else {
                "MICA: FALLBACK"
            },
            self.config.simulated_mica_available,
            CellBorder::None,
            &palette,
        )
        .on_click(cx.listener(|app, _, window, cx| {
            app.config.simulated_mica_available = !app.config.simulated_mica_available;
            app.apply_theme_to_window(window, cx);
            app.record_action("Toggled Mica availability simulation", cx);
        }));
        cal_row(&palette)
            .when(system_mica, |row| {
                row.child(
                    div().flex_1().min_w_0().h_full().child(
                        cal_btn(
                            "toggle-appearance",
                            if is_os_dark { "OS: DARK" } else { "OS: LIGHT" },
                            false,
                            CellBorder::End,
                            &palette,
                        )
                        .on_click(cx.listener(
                            move |app, _, window, cx| {
                                app.config.os_appearance = next_appearance;
                                app.apply_theme_to_window(window, cx);
                                app.record_action("Toggled OS appearance", cx);
                            },
                        )),
                    ),
                )
            })
            .child(div().flex_1().min_w_0().h_full().child(mica_btn))
    }
}
