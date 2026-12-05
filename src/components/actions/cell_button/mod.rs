//! Full-height rectangular table-cell button primitive.

mod builders;

use gpui_kit::base::{
    Disableable, FocusableExt, LogicalStyledExt, Selectable, StyledExt as _, TestSupportExt as _,
};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::a11y::A11yExt as _;
use crate::components::shared::{
    CellBorder, ClickHandler, FocusRing, GridTone, GridTooltipExt as _, RovingFocusGroup,
    apply_interactive_focus, resolve_focus_handle, resolve_mono_font,
};
use crate::motion::{blend_hsla, use_detent_state};
use crate::theme::ChronoAppExt;

/// Full-height rectangular table-cell button with `1px` logical dividers, Rail Focus,
/// and accent hover fill.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::actions::GridCellButton;
///
/// let btn = GridCellButton::new("save-cell")
///     .icon(IconName::Check)
///     .label("SAVE")
///     .tone(GridTone::Primary)
///     .border(CellBorder::Start)
///     .disabled(false);
/// let _styled = btn.w(px(96.0));
/// ```
#[derive(IntoElement)]
pub struct GridCellButton {
    pub(super) id: ElementId,
    pub(super) style: StyleRefinement,
    pub(super) icon_path: Option<SharedString>,
    pub(super) label: Option<SharedString>,
    pub(super) tooltip: Option<SharedString>,
    pub(super) accessibility_label: Option<SharedString>,
    pub(super) tone: GridTone,
    pub(super) rest_bg_override: Option<Hsla>,
    pub(super) rest_fg_override: Option<Hsla>,
    pub(super) hover_bg_override: Option<Hsla>,
    pub(super) hover_fg_override: Option<Hsla>,
    pub(super) border: CellBorder,
    pub(super) h_pad_override: Option<Pixels>,
    pub(super) icon_size_override: Option<Pixels>,
    pub(super) compact: bool,
    pub(super) disabled: bool,
    pub(super) focus_ring_enabled: bool,
    pub(super) suppress_focus_ring: bool,
    pub(super) aria_selected: Option<bool>,
    pub(super) tab_stop: bool,
    pub(super) focus_handle: Option<FocusHandle>,
    pub(super) on_click: Option<ClickHandler>,
}

impl Styled for GridCellButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for GridCellButton {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Selectable for GridCellButton {
    fn selected(mut self, selected: bool) -> Self {
        self.aria_selected = Some(selected);
        self
    }

    fn is_selected(&self) -> bool {
        self.aria_selected.unwrap_or(false)
    }
}

impl GridCellButton {
    #[cfg(feature = "components-menus")]
    pub(crate) fn element_id(&self) -> ElementId {
        self.id.clone()
    }
}

impl FocusableExt for GridCellButton {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl RenderOnce for GridCellButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let tab_stop =
            RovingFocusGroup::register_item(&focus_handle, self.disabled, self.label.clone())
                .unwrap_or(self.tab_stop);
        let is_focused = focus_handle.is_focused(window);
        let aria_label = self
            .accessibility_label
            .clone()
            .or_else(|| self.label.clone())
            .or_else(|| self.tooltip.clone());

        let (palette, tokens, text_size, icon_size) = {
            let chrono = cx.chrono();
            let base_icon = self.icon_size_override.unwrap_or(px(14.0));
            (
                chrono.palette,
                chrono.tokens,
                chrono
                    .typography
                    .scale_token(chrono.tokens.typography.micro),
                chrono.typography.scale(base_icon),
            )
        };
        let (rest_bg, rest_fg) = if self.disabled {
            (palette.disabled_bg.hsla(), palette.disabled_text.hsla())
        } else {
            (
                self.rest_bg_override
                    .unwrap_or_else(|| self.tone.rest_bg(&palette)),
                self.rest_fg_override
                    .unwrap_or_else(|| self.tone.rest_fg(&palette)),
            )
        };
        let hover_bg = self
            .hover_bg_override
            .unwrap_or_else(|| self.tone.hover_bg(&palette));
        let hover_fg = self
            .hover_fg_override
            .unwrap_or_else(|| self.tone.hover_fg(&palette));
        let h_pad = self
            .h_pad_override
            .unwrap_or([tokens.spacing.md, tokens.spacing.sm][usize::from(self.compact)]);
        let mono = resolve_mono_font(cx);

        let detent_state = use_detent_state(
            &self.id,
            "detent",
            tokens.motion.detent_flash_ms,
            window,
            cx,
        );
        let detent_flash = if self.disabled {
            0.0
        } else {
            detent_state.read(cx).intensity(cx)
        };
        let detent_col = if self.tone == GridTone::Primary {
            palette.accent_foreground.hsla()
        } else {
            palette.accent.hsla()
        };
        let border_col = blend_hsla(self.tone.border_color(&palette), detent_col, detent_flash);
        let focus_id: ElementId = (self.id.clone(), "focus").into();
        let mut root = div()
            .id(self.id)
            .role(Role::Button)
            .when_some(aria_label, |el, label| el.aria_label(label))
            .when_some(self.aria_selected, |el, sel| el.aria_selected(sel))
            .relative()
            .h_full()
            .min_h(px(24.0))
            .min_w_0()
            .px(h_pad);
        if self.border.has_start() {
            root = root.border_s(px(1.0), cx).border_color(border_col);
        }
        if self.border.has_end() {
            root = root.border_e(px(1.0), cx).border_color(border_col);
        }
        let active_bg = if self.tone == GridTone::Primary {
            palette.accent_active.hsla()
        } else {
            palette.surface_selected.hsla()
        };
        let click_handler = (!self.disabled).then_some(self.on_click).flatten();
        let root = root
            .bg(rest_bg)
            .when(!self.disabled, |el| {
                let detent_click = detent_state.clone();
                el.hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                    .active(move |s| s.bg(active_bg))
                    .cursor_pointer()
                    .on_click(move |ev, window, cx| {
                        detent_click.update(cx, |st, cx| st.trigger(&detent_click, window, cx));
                        if let Some(ref handler) = click_handler {
                            handler(ev, window, cx);
                        }
                    })
            })
            .when(self.disabled, |el| {
                el.cursor_default()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            })
            .flex_row_dir(cx)
            .items_center()
            .justify_center()
            .gap_1p5()
            .font_family(mono)
            .text_size(text_size)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rest_fg)
            .when_some(self.tooltip, |el, tip| el.grid_tooltip(tip))
            .when_some(self.icon_path, |el, path| {
                el.child(Icon::default().path(path).size(icon_size).flex_shrink_0())
            })
            .when_some(self.label, |el, text| {
                el.child(div().min_w_0().truncate().child(text))
            })
            .when(detent_flash > 0.01, |el| {
                el.child(
                    div()
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .right_0()
                        .h(px(2.0))
                        .bg(detent_col.opacity(detent_flash)),
                )
            })
            .when(!self.suppress_focus_ring && !self.disabled, |el| {
                el.child(
                    FocusRing::rail()
                        .id(focus_id)
                        .focused(is_focused)
                        .focus_ring(self.focus_ring_enabled)
                        .on_accent_fill(self.tone == GridTone::Primary),
                )
            })
            .refine_style(&self.style)
            .a11y_disabled(self.disabled)
            .test_support();

        apply_interactive_focus(root, &focus_handle, tab_stop, self.disabled, window)
    }
}
