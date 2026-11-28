//! Single-row gallery titlebar with floating Theme and Accent dropdown pickers.

use chronophoto_ui::components::actions::GridCellButton;
use chronophoto_ui::components::indicators::{GridBadge, GridStatusDot};
use chronophoto_ui::components::layout::BrandPlate;
use chronophoto_ui::components::navigation::{GridCheckOptionRow, GridDropdownSurface};
use chronophoto_ui::palette::{ACCENT_PRESETS, BUILTIN_THEME_PRESETS, ThemeBadge};
use chronophoto_ui::prelude::*;
use gpui_kit::component::TitleBar;
use gpui_kit::{relative, *};

use crate::GalleryApp;
use crate::state::{GalleryIcon, HeaderMenu};

impl GalleryApp {
    pub(crate) fn render_controls_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = cx.chrono().palette;
        let is_compact = self.config.tokens == DesignTokens::COMPACT;
        let theme_label = BUILTIN_THEME_PRESETS
            .iter()
            .find(|p| p.id == self.config.theme_id)
            .map_or("Chronophotographic", |p| p.name);
        let accent_label = self
            .config
            .accent_id
            .and_then(|id| ACCENT_PRESETS.iter().find(|a| a.id == id))
            .map_or("Preset Default", |a| a.name);

        TitleBar::new()
            .bg(palette.titlebar_bg.hsla())
            .border_color(palette.chrome_border.hsla())
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(BrandPlate::new("CHRONOPHOTO GALLERY").logo_icon(GalleryIcon::BrandMark))
                    .child(
                        div()
                            .h_full()
                            .flex()
                            .items_stretch()
                            .when(cfg!(feature = "inspector"), |el| {
                                el.child(
                                    GridBadge::new("INSPECTOR")
                                        .tone(BadgeTone::Accent)
                                        .into_flush_cell(palette.chrome_border.hsla(), cx),
                                )
                            })
                            .child(self.render_theme_picker(theme_label, cx))
                            .child(self.render_accent_picker(accent_label, cx))
                            .child({
                                let btn = GridCellButton::new("toggle-density")
                                    .label("COMPACT")
                                    .tooltip("Toggle compact spacing and metrics")
                                    .tone(GridTone::Chrome)
                                    .border(CellBorder::Start)
                                    .on_click(cx.listener(|app, _, window, cx| {
                                        app.open_menu = None;
                                        app.config.tokens =
                                            if app.config.tokens == DesignTokens::COMPACT {
                                                DesignTokens::CHRONO_DEFAULT
                                            } else {
                                                DesignTokens::COMPACT
                                            };
                                        app.apply_theme_to_window(window, cx);
                                        app.record_action("Toggled density tokens", cx);
                                    }));
                                if is_compact {
                                    btn.rest_bg(palette.surface_selected.hsla())
                                        .rest_fg(palette.accent.hsla())
                                } else {
                                    btn
                                }
                            })
                            .child(
                                GridCellButton::new("open-modal")
                                    .icon(IconName::Square)
                                    .label("MODAL")
                                    .tooltip("Open ModalPlate specimen (Esc or scrim to close)")
                                    .tone(GridTone::Primary)
                                    .border(CellBorder::Start)
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.open_menu = None;
                                        app.modal_open = true;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
    }

    fn render_theme_picker(&self, label: &str, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = cx.chrono().palette;
        let open = self.open_menu == Some(HeaderMenu::Theme);
        let btn = GridCellButton::new("menu-theme")
            .icon(IconName::Palette)
            .label(label.to_string())
            .tooltip("Select theme preset")
            .tone(GridTone::Chrome)
            .border(CellBorder::Start)
            .on_click(cx.listener(|app, _, _, cx| {
                app.open_menu = if app.open_menu == Some(HeaderMenu::Theme) {
                    None
                } else {
                    Some(HeaderMenu::Theme)
                };
                cx.notify();
            }));
        let btn = if open {
            btn.rest_bg(palette.surface_selected.hsla())
                .rest_fg(palette.accent.hsla())
        } else {
            btn
        };
        div().relative().h_full().child(btn).when(open, |el| {
            el.child(
                deferred(
                    div()
                        .absolute()
                        .top(relative(1.0))
                        .right_0()
                        .w(px(250.0))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(
                            GridDropdownSurface::new("theme-dropdown").children(
                                BUILTIN_THEME_PRESETS
                                    .iter()
                                    .enumerate()
                                    .map(|(idx, preset)| {
                                        let active = self.config.theme_id == preset.id;
                                        let preset_id = preset.id;
                                        let preset_name = preset.name;
                                        let badge = match preset.badge {
                                            ThemeBadge::Dark => ("DARK", BadgeTone::Muted),
                                            ThemeBadge::Light => ("LIGHT", BadgeTone::Neutral),
                                            ThemeBadge::Auto => ("AUTO", BadgeTone::Accent),
                                        };
                                        GridCheckOptionRow::new(("theme-opt", idx), preset.name)
                                            .selected(active)
                                            .tooltip(preset.description)
                                            .trailing(GridBadge::new(badge.0).tone(badge.1))
                                            .on_click(cx.listener(move |app, _, window, cx| {
                                                app.config.theme_id = preset_id;
                                                app.open_menu = None;
                                                app.apply_theme_to_window(window, cx);
                                                app.record_action(
                                                    format!("Switched theme to {preset_name}"),
                                                    cx,
                                                );
                                            }))
                                    }),
                            ),
                        ),
                )
                .with_priority(20),
            )
        })
    }

    fn render_accent_picker(&self, label: &str, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = cx.chrono().palette;
        let open = self.open_menu == Some(HeaderMenu::Accent);
        let btn = GridCellButton::new("menu-accent")
            .icon(IconName::Sparkles)
            .label(label.to_string())
            .tooltip("Override active accent color")
            .tone(GridTone::Chrome)
            .border(CellBorder::Start)
            .on_click(cx.listener(|app, _, _, cx| {
                app.open_menu = if app.open_menu == Some(HeaderMenu::Accent) {
                    None
                } else {
                    Some(HeaderMenu::Accent)
                };
                cx.notify();
            }));
        let btn = if open {
            btn.rest_bg(palette.surface_selected.hsla())
                .rest_fg(palette.accent.hsla())
        } else {
            btn
        };
        div().relative().h_full().child(btn).when(open, |el| {
            el.child(
                deferred(
                    div()
                        .absolute()
                        .top(relative(1.0))
                        .right_0()
                        .w(px(220.0))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(
                            GridDropdownSurface::new("accent-dropdown")
                                .child(
                                    GridCheckOptionRow::new("accent-opt-default", "Preset Default")
                                        .selected(self.config.accent_id.is_none())
                                        .on_click(cx.listener(|app, _, window, cx| {
                                            app.config.accent_id = None;
                                            app.open_menu = None;
                                            app.apply_theme_to_window(window, cx);
                                            app.record_action("Reset accent to Preset Default", cx);
                                        })),
                                )
                                .children(ACCENT_PRESETS.iter().enumerate().map(
                                    |(idx, accent)| {
                                        let active = self.config.accent_id == Some(accent.id);
                                        let accent_id = accent.id;
                                        let accent_name = accent.name;
                                        GridCheckOptionRow::new(("accent-opt", idx), accent.name)
                                            .selected(active)
                                            .trailing(
                                                GridStatusDot::new(
                                                    RgbaHex::rgb(accent.accent).hsla(),
                                                )
                                                .size(8.0),
                                            )
                                            .on_click(cx.listener(move |app, _, window, cx| {
                                                app.config.accent_id = Some(accent_id);
                                                app.open_menu = None;
                                                app.apply_theme_to_window(window, cx);
                                                app.record_action(
                                                    format!(
                                                        "Applied accent override {accent_name}"
                                                    ),
                                                    cx,
                                                );
                                            }))
                                    },
                                )),
                        ),
                )
                .with_priority(20),
            )
        })
    }
}
