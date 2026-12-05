//! Tabbed bottom diagnostics drawer and sash drag handlers.

use std::time::Instant;

use chronophoto_ui::components::indicators::GridBadge;
use chronophoto_ui::components::layout::{GridSectionHeader, SashAxis, SplitSash};
use chronophoto_ui::components::navigation::{TabItem, Tabs, TabsVariant};
use chronophoto_ui::palette::contrast_ratio;
use chronophoto_ui::platform::mica_availability;
use chronophoto_ui::prelude::*;
use gpui_kit::*;

use crate::GalleryApp;
use crate::state::{
    ActiveDrag, DEFAULT_DRAWER_HEIGHT, DiagnosticsTab, MAX_DRAWER_HEIGHT, MIN_DRAWER_HEIGHT,
    snap_with_detent,
};

impl GalleryApp {
    fn apply_drawer_height(&mut self, raw: f32, cx: &mut Context<Self>) {
        let (next, snapped) = snap_with_detent(
            raw,
            DEFAULT_DRAWER_HEIGHT,
            MIN_DRAWER_HEIGHT,
            MAX_DRAWER_HEIGHT,
        );
        self.motion.set_inspector_immediate();
        let was_snapped = std::mem::replace(&mut self.drawer_snapped, snapped);
        self.drawer_height = next;
        if snapped && !was_snapped {
            self.motion.trigger_sash_detent(Instant::now());
            self.ensure_animation_loop(cx);
        }
        cx.notify();
    }

    fn reset_drawer(&mut self, cx: &mut Context<Self>) {
        let from = self.drawer_height;
        self.drawer_height = DEFAULT_DRAWER_HEIGHT;
        self.drawer_snapped = true;
        self.motion.animate_inspector(from, DEFAULT_DRAWER_HEIGHT);
        self.motion.trigger_sash_detent(Instant::now());
        self.ensure_animation_loop(cx);
        cx.notify();
    }

    pub(crate) fn handle_sash_drag(&mut self, ev: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(ActiveDrag::Drawer {
            start_y,
            start_height,
        }) = self.active_drag
        else {
            return;
        };
        self.apply_drawer_height(start_height + (start_y - f32::from(ev.position.y)), cx);
    }

    pub(crate) fn render_drawer_sash(
        &self,
        drawer_height: f32,
        detent_flash: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let entity_down = cx.entity().clone();
        let entity_reset = cx.entity().clone();

        let is_dragging = matches!(self.active_drag, Some(ActiveDrag::Drawer { .. }));
        SplitSash::new("drawer-sash", SashAxis::Horizontal)
            .recessed(true)
            .active(is_dragging)
            .h(px(8.0))
            .detent_flash(detent_flash)
            .on_mouse_down(move |ev, _, cx| {
                entity_down.update(cx, |app, cx| {
                    app.active_drag = Some(ActiveDrag::Drawer {
                        start_y: f32::from(ev.position.y),
                        start_height: drawer_height,
                    });
                    cx.notify();
                });
            })
            .on_double_click(move |_, _, cx| {
                entity_reset.update(cx, |app, cx| app.reset_drawer(cx));
            })
    }

    pub(crate) fn render_bottom_drawer(
        &self,
        height: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let entity = cx.entity().clone();

        div()
            .size_full()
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
                Tabs::new("diagnostics-tabs")
                    .variant(TabsVariant::Line)
                    .sm()
                    .selected(self.diagnostics_tab)
                    .item(TabItem::new(DiagnosticsTab::Telemetry, "Telemetry"))
                    .item(TabItem::new(
                        DiagnosticsTab::Contrast,
                        "WCAG Contrast Matrix",
                    ))
                    .item(TabItem::new(DiagnosticsTab::A11y, "Focus / A11y Tree"))
                    .on_change(move |tab, _, cx| {
                        let tab = *tab;
                        entity.update(cx, |app, cx| {
                            app.diagnostics_tab = tab;
                            cx.notify();
                        });
                    }),
            )
            .child(match self.diagnostics_tab {
                DiagnosticsTab::Telemetry => self.render_telemetry_tab(cx).into_any_element(),
                DiagnosticsTab::Contrast => self.render_contrast_tab(cx).into_any_element(),
                DiagnosticsTab::A11y => self.render_a11y_tab(cx).into_any_element(),
            })
    }

    fn render_telemetry_tab(&self, cx: &mut Context<Self>) -> impl IntoElement {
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
        let status_line = self
            .backdrop_error
            .as_ref()
            .map(|err| format!("Backdrop error: {err}"))
            .or_else(|| {
                self.last_action
                    .as_ref()
                    .map(|a| format!("Last action: {a}"))
            })
            .unwrap_or_else(|| reason_note.to_string());

        div()
            .flex_1()
            .px_3()
            .py_1()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_size(cx.chrono().typography.scale(TYPE_ROW_PRIMARY))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(palette.chrome_text.hsla())
                    .truncate()
                    .child(format!(
                        "{} · {backdrop_label} · {}% ({:.0}px rem)",
                        palette.name,
                        (self.config.ui_scale * 100.0).round() as i32,
                        self.config.ui_scale * 16.0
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
            )
    }

    fn render_contrast_tab(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.chrono().palette;
        let pairs = [
            ("chrome_text / chrome_bg", p.chrome_text, p.chrome_bg),
            ("surface_text / surface_bg", p.surface_text, p.surface_bg),
            ("accent / surface_bg", p.accent, p.surface_bg),
            ("danger / surface_bg", p.danger, p.surface_bg),
        ];
        div()
            .flex_1()
            .px_3()
            .py_1()
            .flex()
            .flex_wrap()
            .gap_x_4()
            .gap_y_1()
            .children(pairs.into_iter().map(|(label, fg, bg)| {
                let ratio = contrast_ratio(fg, bg);
                let tone = if ratio >= 7.0 {
                    BadgeTone::Success
                } else if ratio >= 4.5 {
                    BadgeTone::Accent
                } else {
                    BadgeTone::Warning
                };
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_size(cx.chrono().typography.scale(TYPE_MICRO))
                            .text_color(p.chrome_muted.hsla())
                            .child(label),
                    )
                    .child(GridBadge::new(format!("{ratio:.2}:1")).tone(tone))
            }))
    }

    fn render_a11y_tab(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = cx.chrono().palette;
        let dir = if self.rtl { "RTL" } else { "LTR" };
        let motion = if self.reduce_motion {
            "Reduce Motion ON"
        } else {
            "Full Motion"
        };
        let sec = self.active_section_id.unwrap_or("all");
        div()
            .flex_1()
            .px_3()
            .py_1()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_size(cx.chrono().typography.scale(TYPE_MICRO))
                    .text_color(palette.chrome_text.hsla())
                    .child(format!(
                        "Active Section: {sec} | State: {} | Direction: {dir} | Motion: {motion}",
                        self.specimen_state.label()
                    )),
            )
            .child(
                div()
                    .text_size(cx.chrono().typography.scale(TYPE_MICRO))
                    .text_color(palette.chrome_muted.hsla())
                    .child("ChronoRootPlugin: LiveRegion (Polite/Assertive) + ToastStack + 24px Interactive Floor"),
            )
    }
}
