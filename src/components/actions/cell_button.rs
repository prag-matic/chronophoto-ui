//! Full-height rectangular table-cell button primitive.

use std::rc::Rc;

use gpui_kit::assets::IconNamed;
use gpui_kit::base::LogicalStyledExt;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::{
    CellBorder, ClickHandler, GridTone, GridTooltipExt as _, apply_interactive_focus,
    focus_ring_color, focus_ring_overlay, is_keyboard_focused, resolve_focus_handle,
    resolve_mono_font,
};
use crate::theme::ChronoAppExt;

/// Full-height rectangular table-cell button with `1px` vertical dividers and accent hover fill.
#[derive(IntoElement)]
pub struct GridCellButton {
    id: ElementId,
    icon_path: Option<SharedString>,
    label: Option<SharedString>,
    tooltip: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    tone: GridTone,
    rest_bg_override: Option<Hsla>,
    rest_fg_override: Option<Hsla>,
    hover_bg_override: Option<Hsla>,
    hover_fg_override: Option<Hsla>,
    border: CellBorder,
    compact: bool,
    disabled: bool,
    tab_stop: bool,
    ring_radius: Pixels,
    focus_handle: Option<FocusHandle>,
    on_click: Option<ClickHandler>,
}

impl GridCellButton {
    /// Creates a new [`GridCellButton`] with the given element `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            icon_path: None,
            label: None,
            tooltip: None,
            accessibility_label: None,
            tone: GridTone::Chrome,
            rest_bg_override: None,
            rest_fg_override: None,
            hover_bg_override: None,
            hover_fg_override: None,
            border: CellBorder::None,
            compact: false,
            disabled: false,
            tab_stop: true,
            ring_radius: px(0.0),
            focus_handle: None,
            on_click: None,
        }
    }

    /// Sets the button icon from any [`IconNamed`] value (Lucide [`gpui_kit::assets::IconName`] or custom SVG enum).
    pub fn icon(mut self, icon: impl IconNamed) -> Self {
        self.icon_path = Some(icon.path());
        self
    }

    /// Sets an optional icon from any [`IconNamed`] value.
    pub fn maybe_icon(mut self, icon: Option<impl IconNamed>) -> Self {
        self.icon_path = icon.map(IconNamed::path);
        self
    }

    /// Sets the button icon from a raw asset path.
    pub fn icon_path(mut self, path: impl Into<SharedString>) -> Self {
        self.icon_path = Some(path.into());
        self
    }

    /// Sets the button label text.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets an optional button label text.
    pub fn maybe_label(mut self, label: Option<impl Into<SharedString>>) -> Self {
        self.label = label.map(Into::into);
        self
    }

    /// Sets a hover tooltip string.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Sets an optional hover tooltip string.
    pub fn maybe_tooltip(mut self, tooltip: Option<impl Into<SharedString>>) -> Self {
        self.tooltip = tooltip.map(Into::into);
        self
    }

    /// Sets the surface polarity and emphasis tone.
    pub fn tone(mut self, tone: GridTone) -> Self {
        self.tone = tone;
        self
    }

    /// Returns the configured [`GridTone`].
    pub const fn active_tone(&self) -> GridTone {
        self.tone
    }

    /// Overrides the resting background fill color.
    pub fn rest_bg(mut self, bg: Hsla) -> Self {
        self.rest_bg_override = Some(bg);
        self
    }

    /// Overrides the resting foreground text and icon color.
    pub fn rest_fg(mut self, fg: Hsla) -> Self {
        self.rest_fg_override = Some(fg);
        self
    }

    /// Overrides the hovered background fill color.
    pub fn hover_bg(mut self, bg: Hsla) -> Self {
        self.hover_bg_override = Some(bg);
        self
    }

    /// Overrides the hovered foreground text and icon color.
    pub fn hover_fg(mut self, fg: Hsla) -> Self {
        self.hover_fg_override = Some(fg);
        self
    }

    pub(crate) fn with_fallback_surface(
        mut self,
        rest_bg: Hsla,
        rest_fg: Hsla,
        hover_bg: Hsla,
        hover_fg: Hsla,
    ) -> Self {
        self.rest_bg_override.get_or_insert(rest_bg);
        self.rest_fg_override.get_or_insert(rest_fg);
        self.hover_bg_override.get_or_insert(hover_bg);
        self.hover_fg_override.get_or_insert(hover_fg);
        self
    }

    /// Sets which vertical `1px` cell dividers to render.
    pub fn border(mut self, border: CellBorder) -> Self {
        self.border = border;
        self
    }

    /// Enables tighter horizontal padding (`px_2p5` instead of `px_3`).
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Disables pointer and keyboard activation and dims the control.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets whether this button participates in `Tab` focus traversal (default `true`).
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    /// Binds a caller-owned [`FocusHandle`] instead of allocating keyed focus state.
    pub fn track_focus(mut self, focus_handle: &FocusHandle) -> Self {
        self.focus_handle = Some(focus_handle.clone());
        self
    }

    /// Sets an explicit accessibility label (defaults to the visible label or tooltip).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub(crate) fn ring_radius(mut self, radius: Pixels) -> Self {
        self.ring_radius = radius;
        self
    }

    /// Registers a click callback.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for GridCellButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let is_focused = is_keyboard_focused(&focus_handle, self.disabled, window);
        let aria_label = self
            .accessibility_label
            .clone()
            .or_else(|| self.label.clone())
            .or_else(|| self.tooltip.clone());

        let (palette, tokens, text_size) = {
            let chrono = cx.chrono();
            (
                chrono.palette,
                chrono.tokens,
                chrono.typography.scale(chrono.tokens.typography.micro.size),
            )
        };
        let border_col = self.tone.border_color(&palette);
        let rest_bg = self
            .rest_bg_override
            .unwrap_or_else(|| self.tone.rest_bg(&palette));
        let rest_fg = if self.disabled {
            self.tone.muted_fg(&palette)
        } else {
            self.rest_fg_override
                .unwrap_or_else(|| self.tone.rest_fg(&palette))
        };
        let hover_bg = self
            .hover_bg_override
            .unwrap_or_else(|| self.tone.hover_bg(&palette));
        let hover_fg = self
            .hover_fg_override
            .unwrap_or_else(|| self.tone.hover_fg(&palette));
        let ring_col = focus_ring_color(&palette, self.tone == GridTone::Primary);
        let h_pad = [tokens.spacing.md, tokens.spacing.sm][usize::from(self.compact)];
        let mono = resolve_mono_font(cx);

        let mut root = div()
            .id(self.id)
            .role(Role::Button)
            .when_some(aria_label, |el, label| el.aria_label(label))
            .relative()
            .h_full()
            .min_w_0()
            .px(h_pad);
        if self.border.has_start() {
            root = root.border_s(px(1.0), cx).border_color(border_col);
        }
        if self.border.has_end() {
            root = root.border_e(px(1.0), cx).border_color(border_col);
        }
        let root = root
            .bg(rest_bg)
            .when(!self.disabled, |el| {
                el.hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                    .cursor_pointer()
            })
            .when(self.disabled, |el| {
                el.cursor_default()
                    .opacity(0.55)
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            })
            .flex()
            .items_center()
            .justify_center()
            .gap_1p5()
            .font_family(mono)
            .text_size(text_size)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rest_fg)
            .when_some(self.tooltip, |el, tip| el.grid_tooltip(tip))
            .when_some(
                (!self.disabled).then_some(self.on_click).flatten(),
                |el, handler| el.on_click(move |ev, window, cx| handler(ev, window, cx)),
            )
            .when_some(self.icon_path, |el, path| {
                el.child(Icon::default().path(path).size(px(14.0)).flex_shrink_0())
            })
            .when_some(self.label, |el, text| {
                el.child(div().min_w_0().truncate().child(text))
            })
            .when(is_focused, |el| {
                el.child(focus_ring_overlay(ring_col, self.ring_radius))
            });

        apply_interactive_focus(root, &focus_handle, self.tab_stop, self.disabled, window)
    }
}
