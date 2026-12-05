//! Dual `0px` keyboard focus indicator (`FocusRing`) and focus-handle utilities.

use gpui_kit::base::{FocusableExt, LogicalStyledExt};
use gpui_kit::{
    App, ElementId, Empty, FocusHandle, Hsla, InteractiveElement, IntoElement, ParentElement,
    Pixels, RenderOnce, Styled, Window, div, px,
};

use crate::motion::chrono_transition;
use crate::palette::ThemePalette;
use crate::theme::ChronoAppExt;

/// Visual geometry of a [`FocusRing`] indicator.
///
/// Flush table-grid cells use [`Self::Rail`] (zero layout shift inside clipped rows),
/// while standalone bordered components use [`Self::OuterHalo`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FocusRingStyle {
    /// `3px` leading-edge bar plus `2px` top and bottom horizontal rails.
    #[default]
    Rail,
    /// `-2px` (`-(focus_ring_width + focus_ring_offset)`) outer perimeter halo.
    OuterHalo,
}

/// Keyboard-only WCAG 2.4.13 focus ring [`Primitive`](crate) supporting both Rail Focus
/// for flush table-grid cells and `-2px` outer halos for standalone components.
///
/// Driven by `DesignTokens.chrome.focus_ring_width` (`2px` default), `focus_ring_offset`,
/// and `indicator_bar_width` (`3px` default), and gated on
/// `FocusableExt::is_focus_ring_enabled() && window.last_input_was_keyboard()`.
///
/// # Examples
///
/// ```rust,no_run
/// use chronophoto_ui::components::shared::FocusRing;
///
/// let _rail = FocusRing::rail().focused(true);
/// let _halo = FocusRing::outer_halo().focused(true);
/// ```
#[derive(IntoElement)]
pub struct FocusRing {
    id: Option<ElementId>,
    kind: FocusRingStyle,
    focused: Option<bool>,
    focus_handle: Option<FocusHandle>,
    focus_ring_enabled: bool,
    on_accent_fill: bool,
    color: Option<Hsla>,
    radius: Option<Pixels>,
}

impl FocusRing {
    /// Creates a [`FocusRing`] with the given [`FocusRingStyle`].
    pub fn new(kind: FocusRingStyle) -> Self {
        Self {
            id: None,
            kind,
            focused: None,
            focus_handle: None,
            focus_ring_enabled: true,
            on_accent_fill: false,
            color: None,
            radius: None,
        }
    }

    /// Assigns an optional element ID to enable smooth focus lock-on animation.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Creates a Rail Focus ring (`3px` leading bar + `2px` top/bottom rails) for flush cells.
    pub fn rail() -> Self {
        Self::new(FocusRingStyle::Rail)
    }

    /// Creates a `-2px` outer halo ring for standalone components.
    pub fn outer_halo() -> Self {
        Self::new(FocusRingStyle::OuterHalo)
    }

    /// Explicitly specifies whether the host element is currently focused.
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = Some(focused);
        self
    }

    /// Binds the host [`FocusHandle`] so [`Self::render`] queries `is_focused(window)`.
    pub fn focus_handle(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }

    /// Uses `palette.accent_foreground` instead of `palette.focus_ring` for primary accent fills.
    pub fn on_accent_fill(mut self, on_accent: bool) -> Self {
        self.on_accent_fill = on_accent;
        self
    }

    /// Overrides the focus ring stroke/rail color.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// Overrides the corner radius for [`FocusRingStyle::OuterHalo`].
    pub fn radius(mut self, radius: Pixels) -> Self {
        self.radius = Some(radius);
        self
    }
}

impl FocusableExt for FocusRing {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl RenderOnce for FocusRing {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_focused = self.focused.unwrap_or_else(|| {
            self.focus_handle
                .as_ref()
                .is_some_and(|handle| handle.is_focused(window))
        });
        let enabled = self.is_focus_ring_enabled();
        let active = enabled && is_focused && window.last_input_was_keyboard();
        let micro_ms = cx.chrono().tokens.motion.micro_ms;
        let lock = if let Some(id) = self.id {
            if enabled {
                chrono_transition(id, if active { 1.0 } else { 0.0 }, micro_ms, window, cx)
            } else {
                0.0
            }
        } else if active {
            1.0
        } else {
            0.0
        };
        if lock <= 0.01 {
            return Empty.into_any_element();
        }

        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let ring_width = chrono.tokens.chrome.focus_ring_width;
        let ring_offset = chrono.tokens.chrome.focus_ring_offset;
        let bar_width = chrono.tokens.chrome.indicator_bar_width;
        let radius = self.radius.unwrap_or(chrono.tokens.radii.control);
        let color = self
            .color
            .unwrap_or_else(|| focus_ring_color(palette, self.on_accent_fill))
            .opacity(lock);

        match self.kind {
            FocusRingStyle::Rail => div()
                .debug_selector(|| "chrono-focus-ring-rail".to_string())
                .absolute()
                .inset_0()
                .border_t(ring_width)
                .border_b(ring_width)
                .border_color(color)
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .inset_s(px(0.0), cx)
                        .w(bar_width)
                        .bg(color),
                )
                .into_any_element(),
            FocusRingStyle::OuterHalo => div()
                .debug_selector(|| "chrono-focus-ring-halo".to_string())
                .absolute()
                .inset(-(ring_width + ring_offset))
                .rounded(radius)
                .border(ring_width)
                .border_color(color)
                .into_any_element(),
        }
    }
}

#[allow(dead_code)]
pub(crate) fn focus_ring_color(palette: &ThemePalette, on_accent_fill: bool) -> Hsla {
    if on_accent_fill {
        palette.accent_foreground.hsla()
    } else {
        palette.focus_ring.hsla()
    }
}

#[allow(dead_code)]
pub(crate) fn focus_ring_overlay(color: Hsla, radius: Pixels) -> gpui_kit::Div {
    div()
        .absolute()
        .inset(px(1.0))
        .rounded(radius)
        .border_1()
        .border_color(color)
}

#[allow(dead_code)]
pub(crate) fn is_keyboard_focused(
    focus_handle: &FocusHandle,
    disabled: bool,
    window: &Window,
) -> bool {
    !disabled && focus_handle.is_focused(window) && window.last_input_was_keyboard()
}

#[allow(dead_code)]
pub(crate) fn resolve_focus_handle(
    id: &ElementId,
    provided: Option<&FocusHandle>,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    provided.cloned().unwrap_or_else(|| {
        window
            .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone()
    })
}

#[allow(dead_code)]
pub(crate) fn apply_interactive_focus<E: InteractiveElement>(
    el: E,
    focus_handle: &FocusHandle,
    tab_stop: bool,
    disabled: bool,
    window: &Window,
) -> E {
    if !disabled || focus_handle.is_focused(window) {
        el.track_focus(
            &focus_handle
                .clone()
                .tab_index(0)
                .tab_stop(tab_stop && !disabled),
        )
    } else {
        el
    }
}
