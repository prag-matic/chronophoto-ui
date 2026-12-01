//! Bottom diagnostics drawer, modal specimen, and sash drag handlers.

use std::time::Instant;

use chronophoto_ui::components::actions::GridCellButton;
use chronophoto_ui::components::indicators::GridBadge;
use chronophoto_ui::components::layout::{GridKvRow, GridSectionHeader, SashAxis, SplitSash};
use chronophoto_ui::components::overlays::{GridModalFooter, ModalBackdrop, ModalPlate};
use chronophoto_ui::platform::mica_availability;
use chronophoto_ui::prelude::*;
use gpui_kit::*;

use crate::GalleryApp;
use crate::state::{
    ActiveDrag, DEFAULT_DRAWER_HEIGHT, DEFAULT_SIDEBAR_WIDTH, MAX_DRAWER_HEIGHT, MAX_SIDEBAR_WIDTH,
    MIN_DRAWER_HEIGHT, MIN_SIDEBAR_WIDTH, snap_with_detent,
};

impl GalleryApp {
    fn apply_pane_size(&mut self, sidebar: bool, raw: f32, cx: &mut Context<Self>) {
        let (def, min, max) = if sidebar {
            (DEFAULT_SIDEBAR_WIDTH, MIN_SIDEBAR_WIDTH, MAX_SIDEBAR_WIDTH)
        } else {
            (DEFAULT_DRAWER_HEIGHT, MIN_DRAWER_HEIGHT, MAX_DRAWER_HEIGHT)
        };
        let (next, snapped) = snap_with_detent(raw, def, min, max);
        let (size_ref, snap_ref) = if sidebar {
            self.motion.set_sidebar_immediate();
            (&mut self.sidebar_width, &mut self.sidebar_snapped)
        } else {
            self.motion.set_inspector_immediate();
            (&mut self.drawer_height, &mut self.drawer_snapped)
        };
        let was_snapped = std::mem::replace(snap_ref, snapped);
        *size_ref = next;
        if snapped && !was_snapped {
            self.motion.trigger_sash_detent(Instant::now());
            self.ensure_animation_loop(cx);
        }
        cx.notify();
    }

    fn reset_pane(&mut self, sidebar: bool, cx: &mut Context<Self>) {
        if sidebar {
            let from = self.sidebar_width;
            self.sidebar_width = DEFAULT_SIDEBAR_WIDTH;
            self.sidebar_snapped = true;
            self.motion.animate_sidebar(from, DEFAULT_SIDEBAR_WIDTH);
        } else {
            let from = self.drawer_height;
            self.drawer_height = DEFAULT_DRAWER_HEIGHT;
            self.drawer_snapped = true;
            self.motion.animate_inspector(from, DEFAULT_DRAWER_HEIGHT);
        }
        self.motion.trigger_sash_detent(Instant::now());
        self.ensure_animation_loop(cx);
        cx.notify();
    }

    pub(crate) fn handle_sash_drag(&mut self, ev: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(drag) = self.active_drag else {
            return;
        };
        match drag {
            ActiveDrag::Sidebar {
                start_x,
                start_width,
            } => self.apply_pane_size(true, start_width + (f32::from(ev.position.x) - start_x), cx),
            ActiveDrag::Drawer {
                start_y,
                start_height,
            } => self.apply_pane_size(
                false,
                start_height + (start_y - f32::from(ev.position.y)),
                cx,
            ),
        }
    }

    pub(crate) fn render_sidebar_sash(
        &self,
        sidebar_width: f32,
        detent_flash: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.render_sash(true, sidebar_width, detent_flash, cx)
    }

    pub(crate) fn render_drawer_sash(
        &self,
        drawer_height: f32,
        detent_flash: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.render_sash(false, drawer_height, detent_flash, cx)
    }

    fn render_sash(
        &self,
        sidebar: bool,
        size: f32,
        detent_flash: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (id, axis, dragging, snapped, tip) = if sidebar {
            (
                "sidebar-sash",
                SashAxis::Vertical,
                matches!(self.active_drag, Some(ActiveDrag::Sidebar { .. })),
                self.sidebar_snapped,
                "Drag or press Left/Right arrows to resize; double-click or Home to reset",
            )
        } else {
            (
                "drawer-sash",
                SashAxis::Horizontal,
                matches!(self.active_drag, Some(ActiveDrag::Drawer { .. })),
                self.drawer_snapped,
                "Drag or press Up/Down arrows to resize; double-click or Home to reset",
            )
        };
        let entity = cx.entity().downgrade();
        let entity_reset = entity.clone();
        SplitSash::new(id, axis)
            .active(dragging)
            .snapped(snapped)
            .detent_flash(detent_flash)
            .tooltip(tip)
            .readout(format!(
                "{} px{}",
                size.round() as i32,
                if snapped { " · DEFAULT" } else { "" }
            ))
            .on_mouse_down(cx.listener(move |app, ev: &MouseDownEvent, _, cx| {
                app.active_drag = Some(if sidebar {
                    ActiveDrag::Sidebar {
                        start_x: f32::from(ev.position.x),
                        start_width: app.sidebar_width,
                    }
                } else {
                    ActiveDrag::Drawer {
                        start_y: f32::from(ev.position.y),
                        start_height: app.drawer_height,
                    }
                });
                cx.notify();
            }))
            .on_double_click(cx.listener(move |app, _, _, cx| app.reset_pane(sidebar, cx)))
            .on_step(move |delta, _, cx| {
                let _ = entity.update(cx, |app, cx| {
                    let raw = if sidebar {
                        app.sidebar_width + delta
                    } else {
                        app.drawer_height - delta
                    };
                    app.apply_pane_size(sidebar, raw, cx);
                });
            })
            .on_reset(move |_, cx| {
                let _ = entity_reset.update(cx, |app, cx| app.reset_pane(sidebar, cx));
            })
    }

    pub(crate) fn render_bottom_drawer(
        &self,
        height: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = cx.chrono().palette;
        let reason_note = match mica_availability() {
            Ok(()) => "Native Windows 11 Mica is available on this host.",
            Err(reason) => reason.status_note(),
        };

        let backdrop_label = match palette.backdrop {
            ThemeBackdrop::Opaque => "Opaque",
            ThemeBackdrop::Mica => "Mica",
            ThemeBackdrop::MicaAlt => "Mica Alt",
        };
        let tone_label = match palette.tone {
            PaletteTone::Dark => "Dark",
            PaletteTone::Light => "Light",
        };
        let status_line = self
            .backdrop_error
            .as_ref()
            .map(|err| format!("Backdrop error: {err}"))
            .or_else(|| {
                self.last_action
                    .as_ref()
                    .map(|act| format!("Last action: {act}"))
            })
            .unwrap_or_else(|| reason_note.to_string());

        div()
            .h(px(height))
            .w_full()
            .flex_shrink_0()
            .bg(palette.chrome_bg.hsla())
            .flex()
            .flex_col()
            .child(
                GridSectionHeader::new("DIAGNOSTICS")
                    .tone(GridTone::Chrome)
                    .trailing_badge(
                        GridBadge::new(format!("{}px", height.round() as i32))
                            .tone(BadgeTone::Neutral),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(
                        div()
                            .text_size(cx.chrono().typography.scale(TYPE_ROW_PRIMARY))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(palette.chrome_text.hsla())
                            .truncate()
                            .child(format!(
                                "{} · {tone_label} · {backdrop_label}",
                                palette.name
                            )),
                    )
                    .child(
                        div()
                            .text_size(cx.chrono().typography.scale(TYPE_MICRO))
                            .text_color(if self.backdrop_error.is_some() {
                                palette.danger.hsla()
                            } else {
                                palette.chrome_muted.hsla()
                            })
                            .truncate()
                            .child(status_line),
                    ),
            )
    }

    pub(crate) fn render_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = cx.chrono().palette;
        let entity = cx.entity().clone();
        ModalBackdrop::new(
            "calibration-modal",
            ModalPlate::new(px(440.0))
                .child(
                    div()
                        .text_size(cx.chrono().typography.scale(TYPE_DISPLAY))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(palette.chrome_text.hsla())
                        .child("Calibration Summary"),
                )
                .child(
                    div()
                        .text_size(cx.chrono().typography.scale(TYPE_BODY))
                        .text_color(palette.chrome_muted.hsla())
                        .child("Press Escape or click outside to dismiss. Tab cycles focus inside this dialog."),
                )
                .child(GridKvRow::new("THEME", palette.name))
                .child(GridKvRow::new(
                    "UI SCALE",
                    format!("{}%", (self.config.ui_scale * 100.0).round() as i32),
                ))
                .footer(
                    GridModalFooter::new()
                        .child(
                            GridCellButton::new("modal-cancel")
                                .label("Cancel")
                                .tone(GridTone::Chrome)
                                .border(CellBorder::Start)
                                .on_click(cx.listener(|app, _, _, cx| {
                                    app.modal_open = false;
                                    app.record_action("Dismissed calibration dialog", cx);
                                })),
                        )
                        .child(
                            GridCellButton::new("modal-confirm")
                                .icon(IconName::Check)
                                .label("Confirm")
                                .tone(GridTone::Primary)
                                .border(CellBorder::Start)
                                .on_click(cx.listener(|app, _, _, cx| {
                                    app.modal_open = false;
                                    app.record_action("Confirmed calibration summary", cx);
                                })),
                        ),
                ),
        )
        .accessibility_label("Calibration Summary")
        .on_close(move |_, cx| {
            entity.update(cx, |app, cx| {
                app.modal_open = false;
                cx.notify();
            });
        })
    }
}
