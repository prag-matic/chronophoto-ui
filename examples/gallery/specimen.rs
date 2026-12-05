//! Trait contract and canvas renderer for self-contained gallery specimen sections.

use chronophoto_ui::components::navigation::{ScrollArea, Scrollbar};
use chronophoto_ui::prelude::*;
use gpui_kit::{AnyElement, Context, assets::IconName, div, list};

use crate::{GalleryApp, sections};

/// Metadata describing a registered specimen section in the gallery sidebar.
#[derive(Clone, Copy)]
pub(crate) struct SpecimenMeta {
    pub(crate) id: &'static str,
    pub(crate) title: &'static str,
    pub(crate) icon: IconName,
    pub(crate) count: Option<usize>,
}

/// Self-contained specimen panel registered in `sections::all()`.
pub(crate) trait SpecimenSection: Sync {
    fn meta(&self) -> SpecimenMeta;
    fn render(&self, app: &GalleryApp, cx: &mut Context<GalleryApp>) -> AnyElement;
}

impl GalleryApp {
    pub(crate) fn render_specimen_canvas(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = cx.chrono().palette;
        if let Some(id) = self.active_section_id {
            return ScrollArea::new("specimen-scroll")
                .flex_1()
                .w_full()
                .min_w_0()
                .h_full()
                .bg(palette.surface_bg.hsla())
                .child(
                    div().p_4().flex().flex_col().gap_4().children(
                        sections::all()
                            .iter()
                            .filter(|sec| sec.meta().id == id)
                            .map(|sec| sec.render(self, cx)),
                    ),
                )
                .into_any_element();
        }

        let entity = cx.entity().clone();
        div()
            .id("all-specimens-scroll")
            .relative()
            .flex_1()
            .w_full()
            .min_w_0()
            .h_full()
            .bg(palette.surface_bg.hsla())
            .child(
                list(self.all_list_state.clone(), move |ix, _window, cx| {
                    entity.update(cx, |app, cx| {
                        div()
                            .px_4()
                            .pb_4()
                            .when(ix == 0, |el| el.pt_4())
                            .child(sections::all()[ix].render(app, cx))
                            .into_any_element()
                    })
                })
                .size_full(),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .child(Scrollbar::new(&self.all_list_state)),
            )
            .into_any_element()
    }
}
