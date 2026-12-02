//! Interactive and removable chip (`Tag`) with `BadgeTone` variants, optional
//! leading icon/dot, `ControlSized` (`>= 24px` floor), and `-2px` outer focus halo.

use std::rc::Rc;

use gpui_kit::assets::{IconName, IconNamed};
use gpui_kit::base::{Disableable, LogicalStyledExt as _, Selectable, StyledExt as _};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::a11y::A11yExt as _;
use crate::components::shared::{
    BadgeTone, ControlSize, ControlSized, FocusRing, apply_interactive_focus, resolve_focus_handle,
    resolve_mono_font,
};
use crate::theme::ChronoAppExt;

type TagHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Interactive / removable metadata chip (`Role::Button`) supporting [`BadgeTone`],
/// leading icon or status dot, selection, and `>= 24px` hit targets.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::indicators::Tag;
///
/// let tag = Tag::new("iso-tag", "ISO 400")
///     .tone(BadgeTone::Accent)
///     .selected(true)
///     .removable(true);
/// assert!(tag.is_selected());
/// ```
#[derive(IntoElement)]
pub struct Tag {
    id: ElementId,
    style: StyleRefinement,
    label: SharedString,
    tone: BadgeTone,
    control_size: ControlSize,
    icon: Option<SharedString>,
    dot: bool,
    selected: bool,
    removable: bool,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    accessibility_label: Option<SharedString>,
    on_click: Option<TagHandler>,
    on_remove: Option<TagHandler>,
}

impl Tag {
    /// Creates a new [`Tag`] with the given `id` and `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            label: label.into(),
            tone: BadgeTone::Neutral,
            control_size: ControlSize::Md,
            icon: None,
            dot: false,
            selected: false,
            removable: false,
            disabled: false,
            focus_handle: None,
            accessibility_label: None,
            on_click: None,
            on_remove: None,
        }
    }

    /// Sets the semantic [`BadgeTone`].
    pub fn tone(mut self, tone: BadgeTone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets an optional leading icon from any [`IconNamed`] value.
    pub fn icon(mut self, icon: impl IconNamed) -> Self {
        self.icon = Some(icon.path());
        self
    }

    /// Shows a compact leading status dot when `true`.
    pub fn dot(mut self, dot: bool) -> Self {
        self.dot = dot;
        self
    }

    /// Marks this tag as selected (`aria_selected`).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Enables a trailing `×` remove button when `true`.
    pub fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    /// Binds a caller-owned [`FocusHandle`].
    pub fn track_focus(mut self, focus_handle: &FocusHandle) -> Self {
        self.focus_handle = Some(focus_handle.clone());
        self
    }

    /// Sets an explicit accessibility label.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Registers a click/activation callback.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked when the remove button is clicked.
    pub fn on_remove(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_remove = Some(Rc::new(handler));
        self
    }
}

impl Styled for Tag {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for Tag {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Selectable for Tag {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl ControlSized for Tag {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

impl RenderOnce for Tag {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let is_focused = !self.disabled && focus_handle.is_focused(window);
        let palette = cx.chrono().palette;
        let chrono = cx.chrono();
        let height = self.control_size.scaled_height(chrono);
        let h_pad = chrono.tokens.spacing.sm;
        let gap = chrono.tokens.spacing.xs;
        let icon_size = chrono.typography.scale(px(12.0));
        let dot_size = chrono.typography.scale(px(6.0));
        let text_size = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let radius = chrono.tokens.radii.badge;
        let mono = resolve_mono_font(cx);

        let (bg, fg, border) = if self.disabled {
            (
                palette.disabled_bg.hsla(),
                palette.disabled_text.hsla(),
                palette.disabled_border.hsla(),
            )
        } else if self.selected {
            (
                palette.surface_selected.hsla(),
                palette.accent.hsla(),
                palette.accent.hsla(),
            )
        } else {
            (
                palette.chrome_elevated.hsla(),
                self.tone.text_color(&palette),
                self.tone.border_color(&palette),
            )
        };

        let a11y_label = self
            .accessibility_label
            .unwrap_or_else(|| self.label.clone());
        let rem_id: ElementId = (self.id.clone(), "remove").into();
        let remove_label: SharedString = format!("Remove {}", self.label).into();
        let on_click = self.on_click;
        let on_remove = self.on_remove;

        let chip = div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(a11y_label)
            .aria_selected(self.selected)
            .relative()
            .h(height)
            .min_h(height)
            .ps(h_pad, cx)
            .when(!self.removable, |el| el.pe(h_pad, cx))
            .rounded(radius)
            .border_1()
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .flex_row_dir(cx)
            .items_center()
            .gap(gap)
            .font_family(mono)
            .text_size(text_size)
            .font_weight(self.tone.font_weight())
            .when(!self.disabled, |el| {
                let (h_bg, h_br) = if self.selected {
                    (palette.surface_selected.hsla(), palette.accent_hover.hsla())
                } else {
                    (palette.surface_hover.hsla(), palette.accent.hsla())
                };
                el.cursor_pointer()
                    .when(on_click.is_some() || self.selected, |e| {
                        e.hover(move |s| s.bg(h_bg).border_color(h_br))
                    })
                    .when_some(on_click, |e, cb| {
                        e.on_click(move |_, window, cx| cb(window, cx))
                    })
            })
            .when(self.disabled, |el| {
                el.cursor_default()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            })
            .when(self.dot, |el| {
                el.child(div().size(dot_size).rounded_full().bg(fg).flex_shrink_0())
            })
            .when_some(self.icon, |el, path| {
                el.child(Icon::default().path(path).size(icon_size).flex_shrink_0())
            })
            .child(self.label)
            .when(self.removable, |el| {
                el.child(
                    div()
                        .id(rem_id)
                        .role(Role::Button)
                        .aria_label(remove_label)
                        .h_full()
                        .min_h(height)
                        .min_w(height)
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(!self.disabled, |r| {
                            r.cursor_pointer()
                                .hover(move |s| s.bg(palette.chrome_border.hsla()))
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .when_some(on_remove, |r, cb| {
                                    r.on_click(move |_, window, cx| {
                                        cx.stop_propagation();
                                        cb(window, cx);
                                    })
                                })
                        })
                        .child(Icon::new(IconName::Close).size(icon_size))
                        .test_support(),
                )
            })
            .when(!self.disabled, |el| {
                el.child(FocusRing::outer_halo().focused(is_focused).radius(radius))
            })
            .refine_style(&self.style)
            .a11y_disabled(self.disabled)
            .test_support();

        apply_interactive_focus(chip, &focus_handle, true, self.disabled, window)
    }
}
