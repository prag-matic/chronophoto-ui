//! Inline hyperlink control (`Link`) with `ChronoTheme` tokens, `Enter`-only
//! keyboard activation, visited/disabled/external states, and `-2px` outer focus halo.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::{Disableable, FocusableExt, LogicalStyledExt as _, StyledExt as _};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::a11y::A11yExt as _;
use crate::components::shared::{
    FocusRing, GridTooltipExt as _, apply_interactive_focus, resolve_focus_handle,
    resolve_sans_font,
};
use crate::theme::ChronoAppExt;

type LinkActivateHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type LinkOpenHandler = Rc<dyn Fn(&str, &ClickEvent, &mut Window, &mut App)>;

/// Inline hyperlink control (`Role::Link`) with `Enter`-only keyboard activation,
/// hover underline, optional external-link indicator, visited/disabled states, and
/// `-2px` outer focus halo.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::actions::Link;
///
/// let link = Link::new("docs-link")
///     .label("Documentation")
///     .href("https://example.com/docs")
///     .external(true);
/// assert!(!link.is_visited());
/// ```
#[derive(IntoElement)]
pub struct Link {
    id: ElementId,
    style: StyleRefinement,
    label: Option<SharedString>,
    href: Option<SharedString>,
    external: bool,
    visited: bool,
    disabled: bool,
    focus_ring_enabled: bool,
    tab_stop: bool,
    focus_handle: Option<FocusHandle>,
    tooltip: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    open_with: Option<LinkOpenHandler>,
    on_activate: Option<LinkActivateHandler>,
}

impl Link {
    /// Creates a new [`Link`] with the given element `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            label: None,
            href: None,
            external: false,
            visited: false,
            disabled: false,
            focus_ring_enabled: true,
            tab_stop: true,
            focus_handle: None,
            tooltip: None,
            accessibility_label: None,
            open_with: None,
            on_activate: None,
        }
    }

    /// Sets the visible link text.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the target URL or route string passed to [`Link::open_with`].
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// Displays a trailing external-link icon when `true`.
    pub fn external(mut self, external: bool) -> Self {
        self.external = external;
        self
    }

    /// Marks the link as visited, applying a muted accent ink.
    pub fn visited(mut self, visited: bool) -> Self {
        self.visited = visited;
        self
    }

    /// Returns whether the link is marked visited.
    pub fn is_visited(&self) -> bool {
        self.visited
    }

    /// Sets a hover tooltip string.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Sets an explicit accessibility label.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets whether this link participates in `Tab` focus traversal (default `true`).
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    /// Binds a caller-owned [`FocusHandle`] instead of allocating keyed focus state.
    pub fn track_focus(mut self, focus_handle: &FocusHandle) -> Self {
        self.focus_handle = Some(focus_handle.clone());
        self
    }

    /// Injects the handler used to open `href` on pointer or `Enter` activation.
    pub fn open_with(
        mut self,
        open: impl Fn(&str, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.open_with = Some(Rc::new(open));
        self
    }

    /// Registers a callback invoked on pointer or `Enter` activation.
    pub fn on_activate(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_activate = Some(Rc::new(handler));
        self
    }
}

impl Styled for Link {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for Link {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl FocusableExt for Link {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl RenderOnce for Link {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus_handle = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let is_focused = !self.disabled && focus_handle.is_focused(window);
        let enter_state = window.use_keyed_state((self.id.clone(), "enter-key"), cx, |_, _| false);
        let enter_down = enter_state.clone();
        let enter_mouse = enter_state.clone();

        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let text_size = chrono.typography.scale_token(chrono.tokens.typography.body);
        let icon_size = chrono.typography.scale(px(12.0));
        let min_h = chrono.typography.scale(px(24.0));
        let gap = chrono.tokens.spacing.xs;
        let h_pad = chrono.tokens.spacing.xs;
        let radius = chrono.tokens.radii.control;
        let sans_font = resolve_sans_font(cx);

        let rest_fg = if self.disabled {
            palette.disabled_text.hsla()
        } else if self.visited {
            palette.accent_active.hsla()
        } else {
            palette.accent.hsla()
        };
        let hover_fg = palette.accent_hover.hsla();
        let active_fg = palette.accent_active.hsla();
        let a11y_label = self.accessibility_label.or_else(|| self.label.clone());

        let href = self.href;
        let open_with = self.open_with;
        let on_activate = self.on_activate;
        let activates =
            !self.disabled && (on_activate.is_some() || (href.is_some() && open_with.is_some()));

        let root = div()
            .id(self.id)
            .role(Role::Link)
            .when_some(a11y_label, |el, lbl| el.aria_label(lbl))
            .relative()
            .flex()
            .flex_row_dir(cx)
            .items_center()
            .min_h(min_h)
            .px(h_pad)
            .gap(gap)
            .font_family(sans_font)
            .text_size(text_size)
            .text_color(rest_fg)
            .when(is_focused, |el| el.underline())
            .when(!self.disabled, |el| {
                el.cursor_pointer()
                    .hover(move |s| s.text_color(hover_fg).underline())
                    .active(move |s| s.text_color(active_fg).underline())
                    .on_key_down(move |ev, _, cx| {
                        enter_down.update(cx, |v, _| *v = ev.keystroke.key == "enter");
                    })
                    .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                        enter_mouse.update(cx, |v, _| *v = false);
                    })
            })
            .when(self.disabled, |el| {
                el.cursor_default()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            })
            .when(activates, |el| {
                el.on_click(move |ev, window, cx| {
                    if matches!(ev, ClickEvent::Keyboard(_)) && !*enter_state.read(cx) {
                        return;
                    }
                    if let (Some(href), Some(open)) = (&href, &open_with) {
                        open(href.as_ref(), ev, window, cx);
                    }
                    if let Some(cb) = &on_activate {
                        cb(ev, window, cx);
                    }
                })
            })
            .when_some(self.tooltip, |el, tip| el.grid_tooltip(tip))
            .when_some(self.label, |el, text| el.child(text))
            .when(self.external, |el| {
                el.child(
                    Icon::new(IconName::ExternalLink)
                        .size(icon_size)
                        .flex_shrink_0(),
                )
            })
            .when(!self.disabled, |el| {
                el.child(
                    FocusRing::outer_halo()
                        .focused(is_focused)
                        .focus_ring(self.focus_ring_enabled)
                        .radius(radius),
                )
            })
            .refine_style(&self.style)
            .a11y_disabled(self.disabled)
            .test_support();

        apply_interactive_focus(root, &focus_handle, self.tab_stop, self.disabled, window)
    }
}
