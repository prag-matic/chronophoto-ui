//! Full-width semantic alert strip backed by [`LiveRegion`].

use gpui_kit::assets::IconNamed;
use gpui_kit::base::{LogicalStyledExt as _, StyledExt as _};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::a11y::{Live, LiveRegion};
use crate::components::actions::GridCellButton;
use crate::components::shared::{AlertTone, GridTooltipExt as _, resolve_mono_font};
use crate::motion::enter_progress;
use crate::theme::ChronoAppExt;

enum AlertActionItem {
    Cell(Box<GridCellButton>),
    Custom(AnyElement),
}

/// Full-width semantic alert strip (`Danger`, `Warning`, `Success`, `Info`, or `Accent`)
/// with live-region AccessKit semantics (`Assertive` for `Danger|Warning`, `Polite` otherwise),
/// logical RTL layout, and trailing action cells.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::indicators::AlertBanner;
///
/// let banner = AlertBanner::new("disk-warning", "Low disk space")
///     .tone(AlertTone::Warning)
///     .on_surface(true);
/// let _styled = banner.my_2();
/// ```
#[derive(IntoElement)]
pub struct AlertBanner {
    id: ElementId,
    style: StyleRefinement,
    tone: AlertTone,
    on_surface: bool,
    icon_path: Option<SharedString>,
    message: SharedString,
    tooltip: Option<SharedString>,
    actions: Vec<AlertActionItem>,
}

impl AlertBanner {
    /// Creates a new [`AlertBanner`] with `id` and `message` (defaults to [`AlertTone::Danger`]).
    pub fn new(id: impl Into<ElementId>, message: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            tone: AlertTone::Danger,
            on_surface: false,
            icon_path: None,
            message: message.into(),
            tooltip: None,
            actions: Vec::new(),
        }
    }

    /// Sets the semantic alert tone (`Danger`, `Warning`, `Success`, `Info`, or `Accent`).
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

impl Styled for AlertBanner {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for AlertBanner {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.actions
            .extend(elements.into_iter().map(AlertActionItem::Custom));
    }
}

impl RenderOnce for AlertBanner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (palette, body_token, body_size, strip_height, icon_size, pad_md, pad_sm) = {
            let chrono = cx.chrono();
            let body = chrono.tokens.typography.body;
            (
                chrono.palette,
                body,
                chrono.typography.scale_token(body),
                chrono.typography.scale(px(32.0)),
                chrono.typography.scale(px(14.0)),
                chrono.tokens.spacing.md,
                chrono.tokens.spacing.sm,
            )
        };
        let mono = resolve_mono_font(cx);

        let bg = self.tone.surface_bg(&palette);
        let accent = self.tone.accent_color(&palette);
        let icon_path = self
            .icon_path
            .unwrap_or_else(|| self.tone.default_icon().path());
        let text_color = if self.on_surface {
            palette.surface_text.hsla()
        } else {
            palette.chrome_text.hsla()
        };
        let live = if matches!(self.tone, AlertTone::Danger | AlertTone::Warning) {
            Live::Assertive
        } else {
            Live::Polite
        };

        let tip = self.tooltip.unwrap_or_else(|| self.message.clone());
        let action_rest_bg = self.tone.action_rest_bg(&palette);
        let action_hover_bg = self.tone.action_hover_bg(&palette);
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

        let overlay_ms = cx.chrono().tokens.motion.overlay_ms;
        let enter_t = enter_progress(&self.id, overlay_ms, window, cx);
        let msg_id = (self.id.clone(), "msg");
        let region = LiveRegion::new(self.id, live)
            .label(self.message.clone())
            .min_h(strip_height)
            .ps(pad_md, cx)
            .when(!has_actions, |el| el.pe(pad_md, cx))
            .bg(bg)
            .border_1()
            .border_color(accent)
            .flex_row_dir(cx)
            .items_stretch()
            .justify_between()
            .gap(pad_sm)
            .child(
                div()
                    .id(msg_id)
                    .flex_1()
                    .py_1()
                    .flex_row_dir(cx)
                    .items_center()
                    .gap(pad_sm)
                    .min_w_0()
                    .grid_tooltip(tip)
                    .child(
                        Icon::default()
                            .path(icon_path)
                            .size(icon_size)
                            .flex_shrink_0()
                            .text_color(accent),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .font_family(mono)
                            .text_size(body_size)
                            .line_height(relative(body_token.line_height))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(text_color)
                            .child(self.message),
                    ),
            )
            .when(has_actions, |el| {
                el.child(
                    div()
                        .h_full()
                        .flex_shrink_0()
                        .border_s(px(1.0), cx)
                        .border_color(accent)
                        .flex_row_dir(cx)
                        .items_center()
                        .children(rendered_actions),
                )
            })
            .when(enter_t < 1.0, |el| el.opacity(0.65 + 0.35 * enter_t))
            .refine_style(&self.style);
        RenderOnce::render(region, window, cx)
    }
}
