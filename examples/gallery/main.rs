//! Isolated visual workbench for `chronophoto-ui`.
//!
//! Run with:
//! `cargo run -p chronophoto-ui --example gallery --features inspector`

mod controls;
mod drawer_modal;
mod modal;
mod sections;
mod sidebar;
mod specimen;
mod specimen_state;
mod state;

use std::time::{Duration, Instant};

use chronophoto_ui::assets::CompositeAssetSource;
use chronophoto_ui::components::layout::{
    ResizablePane, ResizablePaneGroup, ResizableState, StatusBar, WindowTitleBar,
};
use chronophoto_ui::components::menus::CommandState;
use chronophoto_ui::components::navigation::ScrollArea;
use chronophoto_ui::motion::{DecayPulse, InterpolatedScalar, PanelMotion};
use chronophoto_ui::platform::{apply_window_backdrop, initial_os_appearance, mica_availability};
use chronophoto_ui::prelude::*;
use gpui_kit::base::Root;
use gpui_kit::component::input::InputState;
use gpui_kit::*;

use specimen_state::GallerySpecimenState;
use state::{
    ActiveDrag, DEFAULT_DRAWER_HEIGHT, DEFAULT_SIDEBAR_WIDTH, DiagnosticsTab, GALLERY_ASSETS,
    GalleryConfig, HeaderMenu, MAX_SIDEBAR_WIDTH, MIN_SIDEBAR_WIDTH, SpecimenStateMode,
};

pub(crate) struct GalleryApp {
    pub(crate) config: GalleryConfig,
    pub(crate) active_section_id: Option<&'static str>,
    pub(crate) diagnostics_tab: DiagnosticsTab,
    pub(crate) specimen_state: SpecimenStateMode,
    pub(crate) rtl: bool,
    pub(crate) reduce_motion: bool,
    pub(crate) open_menu: Option<HeaderMenu>,
    pub(crate) last_action: Option<SharedString>,
    pub(crate) backdrop_error: Option<SharedString>,
    pub(crate) drawer_height: f32,
    pub(crate) drawer_snapped: bool,
    pub(crate) active_drag: Option<ActiveDrag>,
    pub(crate) motion: PanelMotion,
    pub(crate) pulse: DecayPulse,
    pub(crate) scalar: InterpolatedScalar,
    pub(crate) animating: bool,
    pub(crate) modal_open: bool,
    pub(crate) palette_open: bool,
    pub(crate) dropdown_selected: [bool; 3],
    pub(crate) input_state: Entity<InputState>,
    pub(crate) compact_input_state: Entity<InputState>,
    pub(crate) sidebar_res_state: Entity<ResizableState>,
    pub(crate) command_state: Entity<CommandState>,
    pub(crate) spec: GallerySpecimenState,
}

impl GalleryApp {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let initial_mica = mica_availability().is_ok();
        let config = GalleryConfig::new(initial_os_appearance(), initial_mica);
        let input_state = cx.new(|cx| InputState::new(window, cx).placeholder("Filter tokens..."));
        let compact_input_state =
            cx.new(|cx| InputState::new(window, cx).placeholder("https://example.invalid/roll"));
        let sidebar_res_state = cx.new(|_| ResizableState::default());
        let command_state = cx.new(|cx| CommandState::new(window, cx));
        let spec = GallerySpecimenState::new(window, cx);

        let mut app = Self {
            config,
            active_section_id: None,
            diagnostics_tab: DiagnosticsTab::Telemetry,
            specimen_state: SpecimenStateMode::Normal,
            rtl: false,
            reduce_motion: false,
            open_menu: None,
            last_action: None,
            backdrop_error: None,
            drawer_height: DEFAULT_DRAWER_HEIGHT,
            drawer_snapped: true,
            active_drag: None,
            motion: PanelMotion::new(),
            pulse: DecayPulse::new(600.0),
            scalar: InterpolatedScalar::new(0.0, 10.0, 0.01),
            animating: false,
            modal_open: false,
            palette_open: false,
            dropdown_selected: [true, false, true],
            input_state,
            compact_input_state,
            sidebar_res_state,
            command_state,
            spec,
        };
        app.apply_theme_to_window(window, cx);
        app
    }

    pub(crate) fn apply_theme_to_window(&mut self, window: &mut Window, cx: &mut App) {
        let palette = self.config.resolve_palette();
        let typography = ThemeTypography {
            ui_scale: self.config.ui_scale,
            ..ThemeTypography::default()
        };
        ChronoTheme::apply_with_tokens(palette, typography, self.config.tokens, cx);
        self.backdrop_error = apply_window_backdrop(window, palette.backdrop, palette.tone)
            .err()
            .map(|e| SharedString::from(e.to_string()));
        window.refresh();
    }

    pub(crate) fn record_action(
        &mut self,
        message: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.last_action = Some(message.into());
        cx.notify();
    }

    pub(crate) fn ensure_animation_loop(&mut self, cx: &mut Context<Self>) {
        if self.animating {
            return;
        }
        self.animating = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                let keep_going = this
                    .update(cx, |app, cx| {
                        let now = Instant::now();
                        let active = app.motion.step(now)
                            || app.pulse.step(now)
                            || app.scalar.step(1.0 / 60.0);
                        cx.notify();
                        app.animating = active;
                        active
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn trigger_pulse(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        self.pulse.trigger(now);
        self.motion.trigger_sash_detent(now);
        self.scalar
            .set_target(if self.scalar.target() > 0.5 { 0.0 } else { 1.0 });
        self.ensure_animation_loop(cx);
        cx.notify();
    }

    pub(crate) fn toggle_sidebar_preset(&mut self, cx: &mut Context<Self>) {
        self.trigger_pulse(cx);
        self.record_action("Toggled sidebar preset", cx);
    }

    fn render_specimen_canvas(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = cx.chrono().palette;
        let active_id = self.active_section_id;

        ScrollArea::new("specimen-scroll")
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(palette.surface_bg.hsla())
            .child(
                div().p_4().flex().flex_col().gap_4().children(
                    sections::all()
                        .iter()
                        .filter(|sec| active_id.is_none_or(|id| sec.meta().id == id))
                        .map(|sec| sec.render(self, cx)),
                ),
            )
    }
}

impl Render for GalleryApp {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        let detent_flash = self.motion.sash_detent_flash(now);
        let drawer_height = self.motion.current_inspector_height(self.drawer_height);
        let scale_pct = (self.config.ui_scale * 100.0).round() as i32;

        div()
            .id("gallery-root")
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|app, _, _, cx| {
                    if app.open_menu.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .on_key_down(cx.listener(|app, ev: &KeyDownEvent, _, cx| {
                if (ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform)
                    && ev.keystroke.key == "k"
                {
                    app.palette_open = !app.palette_open;
                    cx.notify();
                    cx.stop_propagation();
                } else if ev.keystroke.key == "escape" && app.open_menu.take().is_some() {
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            .on_mouse_move(cx.listener(|app, ev: &MouseMoveEvent, _, cx| {
                app.handle_sash_drag(ev, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|app, _, _, cx| {
                    if app.active_drag.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .child(self.render_controls_bar(cx))
            .child(
                div().flex_1().min_h_0().w_full().child(
                    ResizablePaneGroup::new(&self.sidebar_res_state)
                        .id("gallery-panes")
                        .pane(
                            ResizablePane::new()
                                .default_size(px(DEFAULT_SIDEBAR_WIDTH))
                                .min_size(px(MIN_SIDEBAR_WIDTH))
                                .max_size(px(MAX_SIDEBAR_WIDTH))
                                .child(self.render_sidebar(cx)),
                        )
                        .pane(ResizablePane::new().child(self.render_specimen_canvas(cx))),
                ),
            )
            .child(self.render_drawer_sash(drawer_height, detent_flash, cx))
            .child(self.render_bottom_drawer(drawer_height, cx))
            .child(
                StatusBar::new("gallery-status")
                    .start(self.last_action.clone().unwrap_or_else(|| "READY".into()))
                    .center(format!(
                        "{scale_pct}% · {} · {}",
                        if self.rtl { "RTL" } else { "LTR" },
                        self.specimen_state.label()
                    ))
                    .end("Ctrl+K Palette"),
            )
            .when(self.modal_open, |el| el.child(self.render_modal(cx)))
            .when(self.palette_open, |el| {
                el.child(self.render_command_palette(cx))
            })
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(CompositeAssetSource::new(GALLERY_ASSETS))
        .run(|cx| {
            chronophoto_ui::init(cx);
            let initial_config =
                GalleryConfig::new(initial_os_appearance(), mica_availability().is_ok());
            let initial_palette = initial_config.resolve_palette();
            ChronoTheme::apply_with_tokens(
                initial_palette,
                ThemeTypography::default(),
                initial_config.tokens,
                cx,
            );

            let window_options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1220.0), px(820.0)),
                    cx,
                ))),
                window_background: initial_palette.backdrop.to_window_background(),
                window_min_size: Some(size(px(900.0), px(600.0))),
                ..WindowTitleBar::window_options()
            };

            gpui_kit::open_window(window_options, cx, |window, cx| {
                let view = cx.new(|cx| GalleryApp::new(window, cx));
                cx.new(|cx| Root::new(view, window, cx))
            })
            .expect("failed to open chronophoto-ui gallery window");
        });
}
