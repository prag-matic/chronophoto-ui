//! `0px` [`EmptyState`] plate with scaled icon, mono heading, description, and CTA slots.

use gpui_kit::base::{StyledExt as _, TestSupportExt as _};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::{resolve_mono_font, resolve_sans_font};
use crate::theme::ChronoAppExt;

/// `0px` empty-state plate with `ui_scale`-scaled icon, title, description, and CTA slots.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::layout::EmptyState;
///
/// let empty = EmptyState::new("no-frames", "NO FRAMES")
///     .icon(IconName::Folder)
///     .description("Import a film roll to begin.");
/// let _ = empty;
/// ```
#[derive(IntoElement)]
pub struct EmptyState {
    id: ElementId,
    style: StyleRefinement,
    icon: Option<Icon>,
    title: SharedString,
    description: Option<SharedString>,
    actions: Vec<AnyElement>,
}

impl EmptyState {
    /// Creates a new [`EmptyState`] with `id` and `title`.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            icon: None,
            title: title.into(),
            description: None,
            actions: Vec::new(),
        }
    }

    /// Sets an icon from `IconName` or any [`Into<Icon>`].
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Sets the muted secondary description.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Appends a CTA action element.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
}

impl Styled for EmptyState {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = chrono.palette;
        let mono = resolve_mono_font(cx);
        let sans = resolve_sans_font(cx);
        let icon_sz = chrono.typography.scale(px(32.0));
        let heading_sz = chrono
            .typography
            .scale_token(chrono.tokens.typography.heading);
        let body_sz = chrono.typography.scale_token(chrono.tokens.typography.body);

        div()
            .id(self.id)
            .role(Role::Region)
            .w_full()
            .p(chrono.tokens.spacing.xl)
            .bg(palette.chrome_bg.hsla())
            .border_1()
            .border_color(palette.chrome_border.hsla())
            .rounded(chrono.tokens.radii.control)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(chrono.tokens.spacing.sm)
            .when_some(self.icon, |el, icon| {
                el.child(icon.size(icon_sz).text_color(palette.chrome_muted.hsla()))
            })
            .child(
                div()
                    .font_family(mono)
                    .text_size(heading_sz)
                    .text_color(palette.chrome_text.hsla())
                    .child(self.title),
            )
            .when_some(self.description, |el, desc| {
                el.child(
                    div()
                        .font_family(sans)
                        .text_size(body_sz)
                        .text_color(palette.chrome_muted.hsla())
                        .child(desc),
                )
            })
            .when(!self.actions.is_empty(), |el| {
                el.child(
                    div()
                        .pt(chrono.tokens.spacing.xs)
                        .flex()
                        .items_center()
                        .gap(chrono.tokens.spacing.sm)
                        .children(self.actions),
                )
            })
            .refine_style(&self.style)
            .test_support()
    }
}
