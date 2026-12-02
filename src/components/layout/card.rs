//! Structured `0px` `1px`-bordered card container (`Card`) supporting static
//! `Role::Region` and interactive clickable/selectable `Role::Button` modes.

use std::rc::Rc;

use gpui_kit::base::{Disableable, LogicalStyledExt as _, Selectable, StyledExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::group_box::render_card_header;
use crate::a11y::A11yExt as _;
use crate::components::indicators::GridSelectionBar;
use crate::components::shared::{
    FocusRing, apply_interactive_focus, resolve_focus_handle, resolve_mono_font, resolve_sans_font,
};
use crate::theme::ChronoAppExt;

type CardClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Structured `0px` `1px`-bordered container supporting optional header, body,
/// and footer slots, static `Role::Region` mode, and interactive `Role::Button`
/// clickable/selectable mode.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::layout::Card;
///
/// let card = Card::new("info-card")
///     .title("Exposure")
///     .subtitle("1/125s f/4")
///     .selected(true);
/// assert!(card.is_selected());
/// ```
#[derive(IntoElement)]
pub struct Card {
    id: ElementId,
    style: StyleRefinement,
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    children: Vec<AnyElement>,
    interactive: bool,
    selected: bool,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    on_click: Option<CardClickHandler>,
}

impl Card {
    /// Creates a new [`Card`] with the given element `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            title: None,
            subtitle: None,
            header: None,
            footer: None,
            children: Vec::new(),
            interactive: false,
            selected: false,
            disabled: false,
            accessibility_label: None,
            on_click: None,
        }
    }

    /// Sets a header title string.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets an optional header subtitle string.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Sets a custom header element (replaces `title`/`subtitle` when provided).
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// Sets an optional footer element separated by a `1px` top border.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Forces interactive `Role::Button` mode even without an `on_click` handler.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// Marks the card as selected, rendering a leading [`GridSelectionBar`].
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Sets an explicit accessibility label.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Registers a click/activation callback and enables interactive `Role::Button` mode.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self.interactive = true;
        self
    }
}

impl Styled for Card {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Disableable for Card {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Selectable for Card {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl RenderOnce for Card {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = cx.chrono().palette;
        let chrono = cx.chrono();
        let pad = chrono.tokens.spacing.md;
        let gap = chrono.tokens.spacing.xs;
        let radius = chrono.tokens.radii.control;
        let title_size = chrono
            .typography
            .scale_token(chrono.tokens.typography.heading);
        let body_size = chrono.typography.scale_token(chrono.tokens.typography.body);
        let sub_size = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let min_h = chrono.typography.scale(px(24.0));
        let sans = resolve_sans_font(cx);
        let mono = resolve_mono_font(cx);

        let is_interactive = self.interactive || self.on_click.is_some();
        let focus_handle = is_interactive.then(|| resolve_focus_handle(&self.id, None, window, cx));
        let is_focused = focus_handle
            .as_ref()
            .is_some_and(|h| !self.disabled && h.is_focused(window));

        let (bg, border, fg) = if self.disabled {
            (
                palette.disabled_bg.hsla(),
                palette.disabled_border.hsla(),
                palette.disabled_text.hsla(),
            )
        } else if self.selected {
            (
                palette.surface_selected.hsla(),
                palette.accent.hsla(),
                palette.surface_text.hsla(),
            )
        } else {
            (
                palette.surface_bg.hsla(),
                palette.surface_border.hsla(),
                palette.surface_text.hsla(),
            )
        };

        let a11y_label = self.accessibility_label.or_else(|| self.title.clone());
        let header_el = self.header.or_else(|| {
            render_card_header(
                self.title,
                self.subtitle,
                title_size,
                sub_size,
                gap,
                fg,
                palette.surface_muted.hsla(),
                sans.clone(),
                mono.clone(),
                cx,
            )
        });
        let sel_bar_id: ElementId = (self.id.clone(), "sel-bar").into();
        let on_click = self.on_click;

        let has_body_or_footer = !self.children.is_empty() || self.footer.is_some();
        let content = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .when_some(header_el, |el, hdr| {
                el.child(
                    div()
                        .p(pad)
                        .when(has_body_or_footer, |h| h.border_b_1().border_color(border))
                        .child(hdr),
                )
            })
            .when(!self.children.is_empty(), |el| {
                el.child(
                    div()
                        .p(pad)
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(gap)
                        .font_family(sans)
                        .text_size(body_size)
                        .children(self.children),
                )
            })
            .when_some(self.footer, |el, ftr| {
                el.child(
                    div()
                        .p(pad)
                        .border_t_1()
                        .border_color(border)
                        .font_family(mono)
                        .text_size(sub_size)
                        .text_color(palette.surface_muted.hsla())
                        .child(ftr),
                )
            });

        let root = div()
            .id(self.id)
            .role(if is_interactive {
                Role::Button
            } else {
                Role::Region
            })
            .when_some(a11y_label, |el, lbl| el.aria_label(lbl))
            .when(is_interactive, |el| el.aria_selected(self.selected))
            .relative()
            .min_h(min_h)
            .rounded(radius)
            .border_1()
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .flex_row_dir(cx)
            .when(self.selected && !self.disabled, |el| {
                el.child(GridSelectionBar::new(true).id(sel_bar_id))
            })
            .child(content)
            .when(is_interactive && !self.disabled, |el| {
                el.cursor_pointer()
                    .when(!self.selected, |e| {
                        e.hover(move |s| s.border_color(palette.accent.hsla()))
                    })
                    .when_some(on_click, |e, cb| {
                        e.on_click(move |_, window, cx| cb(window, cx))
                    })
                    .child(FocusRing::outer_halo().focused(is_focused).radius(radius))
            })
            .when(is_interactive && self.disabled, |el| {
                el.cursor_default()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            })
            .refine_style(&self.style)
            .a11y_disabled(self.disabled)
            .test_support();

        if let Some(handle) = focus_handle {
            apply_interactive_focus(root, &handle, true, self.disabled, window).into_any_element()
        } else {
            root.into_any_element()
        }
    }
}
