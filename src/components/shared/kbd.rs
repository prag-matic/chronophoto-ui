//! Chronophoto-styled keyboard shortcut badge (`Kbd`) delegating formatting to `gpui_component::Kbd`.

use gpui_kit::base::StyledExt as _;
use gpui_kit::component::kbd::Kbd as InnerKbd;
use gpui_kit::{
    Action, App, ElementId, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    Keystroke, ParentElement as _, RenderOnce, SharedString, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px, relative,
};

use crate::components::shared::resolve_mono_font;
use crate::theme::ChronoAppExt;

#[derive(Clone, Debug)]
enum KbdSource {
    Keystroke(Keystroke),
    Inner(Box<InnerKbd>),
}

/// Chronophoto `0px` keyboard shortcut tag wrapping `gpui_component::Kbd` formatting.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::gpui_kit::Keystroke;
/// use chronophoto_ui::prelude::*;
///
/// let kbd = Kbd::new(Keystroke::parse("ctrl-k").unwrap());
/// assert_eq!(Kbd::format(&Keystroke::parse("a").unwrap()), "A");
/// let _styled = kbd.id("cmd-shortcut").px_2();
/// ```
#[derive(IntoElement, Clone, Debug)]
pub struct Kbd {
    id: Option<ElementId>,
    style: StyleRefinement,
    source: KbdSource,
    outline: bool,
}

impl From<Keystroke> for Kbd {
    fn from(stroke: Keystroke) -> Self {
        Self::new(stroke)
    }
}

impl From<InnerKbd> for Kbd {
    fn from(inner: InnerKbd) -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            source: KbdSource::Inner(Box::new(inner)),
            outline: false,
        }
    }
}

impl Kbd {
    /// Creates a new [`Kbd`] badge for the given [`Keystroke`].
    pub fn new(stroke: Keystroke) -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            source: KbdSource::Keystroke(stroke),
            outline: false,
        }
    }

    /// Assigns an optional [`ElementId`].
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Toggles an outline border treatment using `surface_bg` instead of `chrome_elevated`.
    pub fn outline(mut self, outline: bool) -> Self {
        self.outline = outline;
        self
    }

    /// Formats `key` using platform-native shortcut symbols (`⌘`/`⌃` on macOS, `Ctrl+` elsewhere).
    pub fn format(key: &Keystroke) -> String {
        InnerKbd::format(key)
    }

    /// Resolves the highest-precedence keybinding for `action` in an optional key `context`.
    pub fn binding_for_action(
        action: &dyn Action,
        context: Option<&str>,
        window: &Window,
    ) -> Option<Self> {
        InnerKbd::binding_for_action(action, context, window).map(Self::from)
    }

    /// Resolves the highest-precedence keybinding for `action` bound to `focus_handle`.
    pub fn binding_for_action_in(
        action: &dyn Action,
        focus_handle: &FocusHandle,
        window: &Window,
    ) -> Option<Self> {
        InnerKbd::binding_for_action_in(action, focus_handle, window).map(Self::from)
    }

    /// Resolves the first global keybinding registered for `action`.
    pub fn global_binding_for_action(action: &dyn Action, window: &Window) -> Option<Self> {
        InnerKbd::global_binding_for_action(action, window).map(Self::from)
    }
}

impl Styled for Kbd {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Kbd {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = &chrono.palette;
        let micro = chrono.tokens.typography.micro;
        let text_size = chrono.typography.scale_token(micro);
        let radius = chrono.tokens.radii.badge;
        let h_pad = chrono.tokens.spacing.xs;
        let v_pad = px(f32::from(chrono.tokens.spacing.xs) * 0.5);
        let mono = resolve_mono_font(cx);

        let bg = if self.outline {
            palette.surface_bg.hsla()
        } else {
            palette.chrome_elevated.hsla()
        };

        let (selector_label, content): (Option<SharedString>, gpui_kit::AnyElement) = match self
            .source
        {
            KbdSource::Keystroke(stroke) => {
                let formatted = InnerKbd::format(&stroke);
                let sel =
                    SharedString::from(format!("kbd:{}", stroke.unparse(cx.platform_info().os)));
                (Some(sel), formatted.into_any_element())
            }
            KbdSource::Inner(inner) => (None, inner.appearance(false).into_any_element()),
        };

        let el = div()
            .when_some(selector_label, |el, sel| {
                el.debug_selector(move || sel.to_string())
            })
            .bg(bg)
            .border_1()
            .border_color(palette.chrome_border.hsla())
            .rounded(radius)
            .px(h_pad)
            .py(v_pad)
            .min_w(chrono.typography.scale(px(18.0)))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .font_family(mono)
            .text_size(text_size)
            .line_height(relative(1.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(palette.chrome_muted.hsla())
            .whitespace_nowrap()
            .child(content)
            .refine_style(&self.style);

        if let Some(id) = self.id {
            el.id(id).into_any_element()
        } else {
            el.into_any_element()
        }
    }
}
