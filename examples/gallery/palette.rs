use chronophoto_ui::ChronoToastExt;
use chronophoto_ui::components::feedback::ToastItem;
use chronophoto_ui::components::layout::WindowTitleBar;
use chronophoto_ui::components::menus::{CommandItem, CommandPalette};
use chronophoto_ui::prelude::*;
use gpui_kit::*;

use crate::GalleryApp;
use crate::state::GalleryConfig;

pub(crate) fn gallery_window_options(initial_palette: &ThemePalette, cx: &App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(1220.0), px(820.0)),
            cx,
        ))),
        window_background: initial_palette.backdrop.to_window_background(),
        window_min_size: Some(size(px(900.0), px(600.0))),
        ..WindowTitleBar::window_options()
    }
}

impl GalleryApp {
    pub(crate) fn render_command_palette(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();
        let all_sections = crate::sections::all();
        let section_count = all_sections.len();
        let mut palette = CommandPalette::modal(
            "gallery-cmd-palette",
            &self.command_state,
            self.palette_open,
        )
        .placeholder("Jump to specimen or toggle calibration...");
        for sec in all_sections {
            let meta = sec.meta();
            palette = palette.item(CommandItem::new().label(format!("Jump to {}", meta.title)));
        }
        palette = palette
            .item(CommandItem::new().label("Show All Specimens"))
            .item(CommandItem::new().label("Toggle RTL Layout"))
            .item(CommandItem::new().label("Push Sample Toast"));

        let entity_close = entity.clone();
        palette
            .on_close(move |_, cx| {
                entity_close.update(cx, |app, cx| {
                    app.palette_open = false;
                    cx.notify();
                });
            })
            .on_confirm(move |idx, window, cx| {
                entity.update(cx, |app, cx| {
                    app.palette_open = false;
                    if idx.row < section_count {
                        app.active_section_id = Some(crate::sections::all()[idx.row].meta().id);
                    } else if idx.row == section_count {
                        app.active_section_id = None;
                    } else if idx.row == section_count + 1 {
                        app.rtl = !app.rtl;
                        let dir = if app.rtl {
                            LayoutDirection::Rtl
                        } else {
                            LayoutDirection::Ltr
                        };
                        dir.set_global(cx);
                        window.refresh();
                    } else {
                        cx.push_toast(
                            window,
                            ToastItem::new("palette-toast", "CommandPalette Toast")
                                .description("Triggered via Ctrl+K CommandPalette"),
                        );
                        app.record_action("Triggered toast from CommandPalette", cx);
                    }
                    cx.notify();
                });
            })
    }
}

pub(crate) fn run_gallery() {
    gpui_kit::application()
        .with_assets(chronophoto_ui::assets::CompositeAssetSource::new(
            crate::state::GALLERY_ASSETS,
        ))
        .run(|cx| {
            chronophoto_ui::init(cx);
            let initial_palette = GalleryConfig::new(
                chronophoto_ui::platform::initial_os_appearance(),
                chronophoto_ui::platform::mica_availability().is_ok(),
            )
            .resolve_palette();
            let window_options = gallery_window_options(&initial_palette, cx);
            gpui_kit::open_window(window_options, cx, |window, cx| {
                let view = cx.new(|cx| GalleryApp::new(window, cx));
                cx.new(|cx| gpui_kit::base::Root::new(view, window, cx))
            })
            .expect("failed to open chronophoto-ui gallery window");
        });
}

#[allow(dead_code)]
fn _keep(_: GalleryConfig) {}
