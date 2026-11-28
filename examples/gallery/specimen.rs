//! Trait contract for self-contained gallery specimen sections.

use gpui_kit::{AnyElement, Context, assets::IconName};

use crate::GalleryApp;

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
