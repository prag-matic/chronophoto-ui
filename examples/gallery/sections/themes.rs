//! Theme preset and accent override selector specimen section.

use chronophoto_ui::components::actions::GridCellButton;
use chronophoto_ui::components::indicators::GridBadge;
use chronophoto_ui::components::layout::GridSectionHeader;
use chronophoto_ui::components::navigation::GridNavRow;
use chronophoto_ui::palette::{ACCENT_PRESETS, BUILTIN_THEME_PRESETS, ThemeBadge};
use chronophoto_ui::prelude::*;
use gpui_kit::Context;

use crate::GalleryApp;
use crate::specimen::{SpecimenMeta, SpecimenSection};

pub(crate) struct ThemesSpecimen;

impl SpecimenSection for ThemesSpecimen {
    fn meta(&self) -> SpecimenMeta {
        SpecimenMeta {
            id: "themes",
            title: "THEMES & ACCENTS",
            icon: IconName::Palette,
            count: Some(BUILTIN_THEME_PRESETS.len()),
        }
    }

    fn render(&self, app: &GalleryApp, cx: &mut Context<GalleryApp>) -> AnyElement {
        let chrono = cx.chrono();
        let palette = chrono.palette;
        let micro_size = chrono.typography.scale(chrono.tokens.typography.micro.size);
        let border_col = palette.surface_border.hsla();
        let default_accent = app.config.accent_id.is_none();

        let default_btn = GridCellButton::new("theme-accent-default")
            .icon(if default_accent {
                IconName::Check
            } else {
                IconName::RotateCcw
            })
            .label("Default")
            .tooltip("Use each theme preset's built-in accent color")
            .compact(true)
            .tone(GridTone::Chrome)
            .on_click(cx.listener(|app, _, window, cx| {
                app.config.accent_id = None;
                app.apply_theme_to_window(window, cx);
                app.record_action("Reset accent to Preset Default", cx);
            }));
        let default_btn = if default_accent {
            default_btn
                .rest_bg(palette.surface_selected.hsla())
                .rest_fg(palette.accent.hsla())
        } else {
            default_btn
        };

        div()
            .border_1()
            .border_color(border_col)
            .flex()
            .flex_col()
            .child(
                GridSectionHeader::new("THEME PRESETS & MICA BACKDROPS")
                    .tone(GridTone::Surface)
                    .trailing_badge(
                        GridBadge::new(format!("{} PRESETS", BUILTIN_THEME_PRESETS.len()))
                            .tone(BadgeTone::Neutral),
                    ),
            )
            .children(
                BUILTIN_THEME_PRESETS
                    .iter()
                    .enumerate()
                    .map(|(idx, preset)| {
                        let selected = app.config.theme_id == preset.id;
                        let preset_id = preset.id;
                        let preset_name = preset.name;
                        let icon = if preset.is_mica {
                            IconName::Layers
                        } else {
                            match preset.badge {
                                ThemeBadge::Light => IconName::Sun,
                                ThemeBadge::Dark | ThemeBadge::Auto => IconName::Moon,
                            }
                        };
                        let (badge_label, badge_tone) = match preset.badge {
                            ThemeBadge::Dark => ("DARK", BadgeTone::Muted),
                            ThemeBadge::Light => ("LIGHT", BadgeTone::Neutral),
                            ThemeBadge::Auto => ("AUTO", BadgeTone::Accent),
                        };

                        let trailing = div()
                            .h_full()
                            .flex()
                            .items_stretch()
                            .children(preset.swatches.into_iter().map(|hex| {
                                div()
                                    .w(px(16.0))
                                    .h_full()
                                    .border_l_1()
                                    .border_color(border_col)
                                    .bg(RgbaHex::rgb(hex).hsla())
                            }))
                            .child(
                                div()
                                    .w(px(64.0))
                                    .h_full()
                                    .bg(palette.chrome_elevated.hsla())
                                    .border_l_1()
                                    .border_color(border_col)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(micro_size)
                                    .font_weight(badge_tone.font_weight())
                                    .text_color(badge_tone.text_color(&palette))
                                    .child(badge_label),
                            );

                        GridNavRow::new(("gallery-theme-row", idx), icon, preset.name)
                            .selected(selected)
                            .tone(NavRowTone::SurfaceSelection)
                            .tooltip(preset.description)
                            .trailing(trailing)
                            .on_click(cx.listener(move |app, _, window, cx| {
                                app.config.theme_id = preset_id;
                                app.apply_theme_to_window(window, cx);
                                app.record_action(format!("Switched theme to {preset_name}"), cx);
                            }))
                    }),
            )
            .child(
                GridSectionHeader::new("ACCENT OVERRIDES")
                    .tone(GridTone::Surface)
                    .trailing_badge(
                        GridBadge::new(format!("{} + DEFAULT", ACCENT_PRESETS.len()))
                            .tone(BadgeTone::Accent),
                    ),
            )
            .child(
                div()
                    .h(px(32.0))
                    .w_full()
                    .flex()
                    .items_stretch()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .border_r_1()
                            .border_color(border_col)
                            .child(default_btn),
                    )
                    .children(ACCENT_PRESETS.iter().enumerate().map(|(idx, accent)| {
                        let active = app.config.accent_id == Some(accent.id);
                        let accent_id = accent.id;
                        let accent_name = accent.name;
                        let btn = GridCellButton::new(("gallery-accent-cell", idx))
                            .maybe_icon(active.then_some(IconName::Check))
                            .label(accent.name)
                            .tooltip(format!("Apply {accent_name} accent override"))
                            .compact(true)
                            .tone(GridTone::Chrome)
                            .on_click(cx.listener(move |app, _, window, cx| {
                                app.config.accent_id = Some(accent_id);
                                app.apply_theme_to_window(window, cx);
                                app.record_action(
                                    format!("Applied accent override {accent_name}"),
                                    cx,
                                );
                            }));
                        let btn = if active {
                            btn.rest_bg(palette.surface_selected.hsla())
                                .rest_fg(palette.accent.hsla())
                        } else {
                            btn
                        };

                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .when(idx + 1 < ACCENT_PRESETS.len(), |el| {
                                el.border_r_1().border_color(border_col)
                            })
                            .flex()
                            .items_stretch()
                            .child(
                                div()
                                    .w(px(6.0))
                                    .h_full()
                                    .flex_shrink_0()
                                    .bg(RgbaHex::rgb(accent.accent).hsla()),
                            )
                            .child(div().flex_1().min_w_0().h_full().child(btn))
                    })),
            )
            .into_any_element()
    }
}
