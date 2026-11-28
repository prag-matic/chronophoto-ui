//! Full-width semantic alert strip with leading icon and trailing action cells.

use gpui_kit::assets::IconNamed;
use gpui_kit::component::Icon;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::actions::GridCellButton;
use crate::components::shared::{AlertTone, resolve_mono_font};
use crate::theme::ChronoAppExt;

enum AlertActionItem {
    Cell(Box<GridCellButton>),
    Custom(AnyElement),
}

/// Full-width semantic alert strip (`Danger`, `Success`, or `Accent`) with leading icon,
/// truncated monospace message, optional tooltip, and trailing action cells.
#[derive(IntoElement)]
pub struct AlertBanner {
    id: ElementId,
    tone: AlertTone,
    on_surface: bool,
    icon_path: Option<SharedString>,
    message: SharedString,
    tooltip: Option<SharedString>,
    actions: Vec<AlertActionItem>,
}

impl AlertBanner {
    /// Creates a new [`AlertBanner`] displaying `message` (defaults to [`AlertTone::Danger`]).
    pub fn new(message: impl Into<SharedString>) -> Self {
        Self {
            id: "alert-banner".into(),
            tone: AlertTone::Danger,
            on_surface: false,
            icon_path: None,
            message: message.into(),
            tooltip: None,
            actions: Vec::new(),
        }
    }

    /// Overrides the banner element ID.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the semantic alert tone.
    pub fn tone(mut self, tone: AlertTone) -> Self {
        self.tone = tone;
        self
    }

    /// Uses work-surface text ink (`surface_text`) instead of chrome ink (`chrome_text`).
    pub fn on_surface(mut self, on_surface: bool) -> Self {
        self.on_surface = on_surface;
        self
    }

    /// Overrides the leading icon using any [`IconNamed`] value.
    pub fn icon(mut self, icon: impl IconNamed) -> Self {
        self.icon_path = Some(icon.path());
        self
    }

    /// Overrides the leading icon using a raw asset path.
    pub fn icon_path(mut self, path: impl Into<SharedString>) -> Self {
        self.icon_path = Some(path.into());
        self
    }

    /// Sets an optional hover tooltip over the message region.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Appends a trailing action element (for example a badge or custom control).
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions
            .push(AlertActionItem::Custom(action.into_any_element()));
        self
    }

    /// Appends a trailing [`GridCellButton`] styled with this banner's own semantic rest and hover colors.
    pub fn action_cell(mut self, button: GridCellButton) -> Self {
        self.actions.push(AlertActionItem::Cell(Box::new(button)));
        self
    }
}

impl ParentElement for AlertBanner {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.actions
            .extend(elements.into_iter().map(AlertActionItem::Custom));
    }
}

impl RenderOnce for AlertBanner {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let body_size = chrono.typography.scale(chrono.tokens.typography.body.size);
        let strip_height = chrono.typography.scale(px(32.0));
        let pad_md = chrono.tokens.spacing.md;
        let pad_sm = chrono.tokens.spacing.sm;
        let mono = resolve_mono_font(cx);

        let bg = self.tone.surface_bg(palette);
        let accent = self.tone.accent_color(palette);
        let icon_path = self
            .icon_path
            .unwrap_or_else(|| self.tone.default_icon().path());

        let text_color = if self.on_surface {
            palette.surface_text.hsla()
        } else {
            palette.chrome_text.hsla()
        };
        let tip = self.tooltip.unwrap_or_else(|| self.message.clone());
        let action_rest_bg = self.tone.action_rest_bg(palette);
        let action_hover_bg = self.tone.action_hover_bg(palette);
        let has_actions = !self.actions.is_empty();
        let rendered_actions: Vec<AnyElement> = self
            .actions
            .into_iter()
            .map(|item| match item {
                AlertActionItem::Cell(button) => button
                    .with_fallback_surface(action_rest_bg, text_color, action_hover_bg, text_color)
                    .into_any_element(),
                AlertActionItem::Custom(el) => el,
            })
            .collect();

        div()
            .h(strip_height)
            .pl(pad_md)
            .when(!has_actions, |el| el.pr(pad_md))
            .bg(bg)
            .border_1()
            .border_color(accent)
            .flex()
            .items_center()
            .justify_between()
            .gap(pad_sm)
            .child(
                div()
                    .id(self.id)
                    .flex_1()
                    .flex()
                    .items_center()
                    .gap(pad_sm)
                    .min_w_0()
                    .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                    .child(
                        Icon::default()
                            .path(icon_path)
                            .size(px(14.0))
                            .text_color(accent),
                    )
                    .child(
                        div()
                            .font_family(mono)
                            .text_size(body_size)
                            .line_height(relative(1.33))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(text_color)
                            .truncate()
                            .child(self.message),
                    ),
            )
            .when(has_actions, |el| {
                el.child(
                    div()
                        .h_full()
                        .flex_shrink_0()
                        .border_l_1()
                        .border_color(accent)
                        .flex()
                        .items_center()
                        .children(rendered_actions),
                )
            })
    }
}
