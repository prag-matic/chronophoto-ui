//! Single-row gallery titlebar with floating Theme and Accent dropdown pickers.

use chronophoto_ui::components::actions::GridCellButton;
use chronophoto_ui::components::indicators::{GridBadge, GridStatusDot};
use chronophoto_ui::components::layout::{
    BrandPlate, TitleBarPill, TitleBarVariant, WindowTitleBar,
};
use chronophoto_ui::components::navigation::{GridCheckOptionRow, GridDropdownSurface};
use chronophoto_ui::palette::{ACCENT_PRESETS, BUILTIN_THEME_PRESETS, ThemeBadge};
use chronophoto_ui::prelude::*;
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

        WindowTitleBar::new("gallery-titlebar")
            .variant(TitleBarVariant::Guttered)
            .start(
                TitleBarPill::new("gallery-brand-pill")
                    .child(
                        BrandPlate::new("CHRONOPHOTO GALLERY")
                            .logo_icon(GalleryIcon::BrandMark)
                            .bordered(false),
                    )
                    .child("0.2"),
            )
            .end(
                TitleBarPill::new("gallery-controls-pill")
                    .flush(true)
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
                            .h_full()
                            .label("COMPACT")
                            .tooltip("Toggle compact spacing and metrics")
                            .tone(GridTone::Chrome)
                            .rest_bg(gpui_kit::transparent_black())
                            .border(CellBorder::Start)
                            .on_click(cx.listener(|app, _, window, cx| {
                                app.open_menu = None;
                                app.config.tokens = if app.config.tokens == DesignTokens::COMPACT {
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
                    }),
            )
            .end(
                TitleBarPill::new("gallery-palette-pill").flush(true).child(
                    GridCellButton::new("open-palette")
                        .h_full()
                        .icon(IconName::Search)
                        .label("Ctrl+K")
                        .tooltip("Open CommandPalette (Ctrl+K / Cmd+K)")
                        .tone(GridTone::Chrome)
                        .rest_bg(gpui_kit::transparent_black())
                        .rest_fg(palette.chrome_muted.hsla())
                        .border(CellBorder::None)
                        .on_click(cx.listener(|app, _, _, cx| {
                            app.open_menu = None;
                            app.palette_open = true;
                            cx.notify();
                        })),
                ),
            )
            .end(
                TitleBarPill::new("gallery-modal-pill").flush(true).child(
                    GridCellButton::new("open-modal")
                        .h_full()
                        .icon(IconName::Square)
                        .label("MODAL")
                        .tooltip("Open ModalPlate specimen (Esc or scrim to close)")
                        .tone(GridTone::Primary)
                        .border(CellBorder::None)
                        .on_click(cx.listener(|app, _, _, cx| {
                            app.open_menu = None;
                            app.modal_open = true;
                            cx.notify();
                        })),
                ),
            )
    }

    #[allow(clippy::too_many_arguments)]
    fn picker_button(
        &self,
        id: &'static str,
        icon: IconName,
        label: &str,
        tooltip: &'static str,
        open: bool,
        menu: HeaderMenu,
        border_start: bool,
        cx: &mut Context<Self>,
    ) -> GridCellButton {
        let palette = cx.chrono().palette;
        let btn = GridCellButton::new(id)
            .h_full()
            .icon(icon)
            .label(label.to_string())
            .tooltip(tooltip)
            .tone(GridTone::Chrome)
            .rest_bg(if open {
                palette.surface_selected.hsla()
            } else {
                gpui_kit::transparent_black()
            })
            .border(if border_start {
                CellBorder::Start
            } else {
                CellBorder::None
            })
            .on_click(cx.listener(move |app, _, _, cx| {
                app.open_menu = (app.open_menu != Some(menu)).then_some(menu);
                cx.notify();
            }));
        if open {
            btn.rest_fg(palette.accent.hsla())
        } else {
            btn
        }
    }

    fn picker_dropdown(
        btn: GridCellButton,
        open: bool,
        width: Pixels,
        surface: GridDropdownSurface,
    ) -> impl IntoElement {
        div().relative().h_full().child(btn).when(open, |el| {
            el.child(
                deferred(
                    div()
                        .absolute()
                        .top(relative(1.0))
                        .right_0()
                        .w(width)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(surface),
                )
                .with_priority(20),
            )
        })
    }

    fn render_theme_picker(&self, label: &str, cx: &mut Context<Self>) -> impl IntoElement {
        let open = self.open_menu == Some(HeaderMenu::Theme);
        let btn = self.picker_button(
            "menu-theme",
            IconName::Palette,
            label,
            "Select theme preset",
            open,
            HeaderMenu::Theme,
            false,
            cx,
        );
        let surface = GridDropdownSurface::new("theme-dropdown").children(
            BUILTIN_THEME_PRESETS
                .iter()
                .enumerate()
                .map(|(idx, preset)| {
                    let active = self.config.theme_id == preset.id;
                    let (preset_id, preset_name) = (preset.id, preset.name);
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
                            app.record_action(format!("Switched theme to {preset_name}"), cx);
                        }))
                }),
        );
        Self::picker_dropdown(btn, open, px(250.0), surface)
    }

    fn render_accent_picker(&self, label: &str, cx: &mut Context<Self>) -> impl IntoElement {
        let open = self.open_menu == Some(HeaderMenu::Accent);
        let btn = self.picker_button(
            "menu-accent",
            IconName::Sparkles,
            label,
            "Override active accent color",
            open,
            HeaderMenu::Accent,
            true,
            cx,
        );
        let surface = GridDropdownSurface::new("accent-dropdown")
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
            .children(ACCENT_PRESETS.iter().enumerate().map(|(idx, accent)| {
                let active = self.config.accent_id == Some(accent.id);
                let (accent_id, accent_name) = (accent.id, accent.name);
                GridCheckOptionRow::new(("accent-opt", idx), accent.name)
                    .selected(active)
                    .trailing(GridStatusDot::new(RgbaHex::rgb(accent.accent).hsla()).size(8.0))
                    .on_click(cx.listener(move |app, _, window, cx| {
                        app.config.accent_id = Some(accent_id);
                        app.open_menu = None;
                        app.apply_theme_to_window(window, cx);
                        app.record_action(format!("Applied accent override {accent_name}"), cx);
                    }))
            }));
        Self::picker_dropdown(btn, open, px(220.0), surface)
    }
}
