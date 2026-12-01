//! Edge-docked [`Sheet`] drawer at [`LayerPriority::SHEET`] with RTL-mirrored
//! `SheetSide::{Start, End, Top, Bottom}`, `Presence` edge-slide, and `previous_focus` restore.

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{
    FocusTrapElement, LayoutDirection, Presence, StyledExt as _, TestSupportExt as _, Transition,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use super::modal_backdrop::restore_focus;
use crate::a11y::A11yExt as _;
use crate::components::shared::{
    CloseHandler, LayerPriority, apply_shadow_for_palette, resolve_focus_handle, resolve_mono_font,
};
use crate::theme::ChronoAppExt;

/// Docked edge for [`Sheet`]. `Start` and `End` mirror automatically in RTL layouts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SheetSide {
    /// Logical leading edge (`left` in LTR, `right` in RTL).
    Start,
    /// Logical trailing edge (`right` in LTR, `left` in RTL).
    #[default]
    End,
    /// Top viewport edge.
    Top,
    /// Bottom viewport edge.
    Bottom,
}

#[derive(Default)]
struct SheetFocusState {
    was_open: bool,
    previous_focus: Option<FocusHandle>,
}

/// Edge-docked modal drawer rendered at [`LayerPriority::SHEET`] with `Role::Dialog`,
/// `.a11y_modal(true)`, `Presence` (`140ms`/`120ms`) edge-slide, and `previous_focus` restoration.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::overlays::{Sheet, SheetSide};
///
/// let sheet = Sheet::new("inspector-sheet")
///     .side(SheetSide::End)
///     .size(px(360.0))
///     .open(true)
///     .title("EXIF METADATA")
///     .child(div().child("ISO 400"));
/// let _ = sheet;
/// ```
#[derive(IntoElement)]
pub struct Sheet {
    id: ElementId,
    style: StyleRefinement,
    side: SheetSide,
    size: Pixels,
    open: bool,
    close_on_backdrop_press: bool,
    title: Option<SharedString>,
    children: Vec<AnyElement>,
    footer: Option<AnyElement>,
    focus_handle: Option<FocusHandle>,
    on_close: Option<CloseHandler>,
}

impl Sheet {
    /// Creates a new [`Sheet`] with the given `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            side: SheetSide::End,
            size: px(360.0),
            open: false,
            close_on_backdrop_press: true,
            title: None,
            children: Vec::new(),
            footer: None,
            focus_handle: None,
            on_close: None,
        }
    }

    /// Sets the docked edge (defaults to [`SheetSide::End`]).
    pub fn side(mut self, side: SheetSide) -> Self {
        self.side = side;
        self
    }

    /// Sets the unscaled width (`Start`/`End`) or height (`Top`/`Bottom`), defaults to `360px`.
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    /// Controls visibility.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Whether clicking the scrim closes the sheet (defaults to `true`).
    pub fn close_on_backdrop_press(mut self, close: bool) -> Self {
        self.close_on_backdrop_press = close;
        self
    }

    /// Sets an optional mono title header.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets an optional flush footer element.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Binds a caller-owned [`FocusHandle`] for the sheet focus trap.
    pub fn focus_handle(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }

    /// Registers a close callback invoked on Escape or scrim press.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for Sheet {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Sheet {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Sheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus_state = window.use_keyed_state((self.id.clone(), "focus-state"), cx, |_, _| {
            SheetFocusState::default()
        });
        let focus = resolve_focus_handle(&self.id, self.focus_handle.as_ref(), window, cx);
        let focus_on_open = focus.clone();
        focus_state.update(cx, |st, cx| {
            if self.open && !st.was_open {
                st.previous_focus = window.focused(cx).filter(|h| h != &focus_on_open);
                focus_on_open.focus(window, cx);
            } else if !self.open && st.was_open {
                let prev = st.previous_focus.take();
                restore_focus(prev.as_ref(), window, cx);
            } else if self.open && !focus_on_open.contains_focused(window, cx) {
                focus_on_open.focus(window, cx);
            }
            st.was_open = self.open;
        });

        let duration_ms = if self.open { 140 } else { 120 };
        let sample = Presence::new((self.id.clone(), "presence"), self.open)
            .transition(Transition::new(Duration::from_millis(duration_ms)))
            .sample(window, cx);
        if !sample.should_render() {
            return div().into_any_element();
        }

        let rtl = LayoutDirection::global(cx).is_rtl();
        let chrono = cx.chrono();
        let palette = chrono.palette;
        let scaled = chrono.typography.scale(self.size);
        let slide = scaled * (1.0 - sample.progress.clamp(0.0, 1.0));
        let mono = resolve_mono_font(cx);
        let heading_size = chrono
            .typography
            .scale_token(chrono.tokens.typography.heading);

        let is_left = matches!(
            (self.side, rtl),
            (SheetSide::Start, false) | (SheetSide::End, true)
        );
        let is_right = matches!(
            (self.side, rtl),
            (SheetSide::End, false) | (SheetSide::Start, true)
        );

        let trap_id: ElementId = (self.id.clone(), "trap").into();
        let mut panel = div()
            .id((self.id.clone(), "panel"))
            .occlude()
            .bg(palette.chrome_elevated.hsla())
            .border_1()
            .border_color(palette.chrome_border.hsla())
            .flex()
            .flex_col()
            .when(is_left || is_right, |el| {
                el.w(scaled).max_w_full().h_full().top_0().bottom_0()
            })
            .when(is_left, |el| el.left(-slide))
            .when(is_right, |el| el.right(-slide))
            .when(self.side == SheetSide::Top, |el| {
                el.h(scaled).max_h_full().w_full().top(-slide).left_0()
            })
            .when(self.side == SheetSide::Bottom, |el| {
                el.h(scaled).max_h_full().w_full().bottom(-slide).left_0()
            })
            .absolute()
            .track_focus(&focus)
            .focus_trap(trap_id, &focus)
            .when_some(self.title, |el, t| {
                el.child(
                    div()
                        .p(chrono.tokens.spacing.md)
                        .border_b_1()
                        .border_color(palette.chrome_border.hsla())
                        .font_family(mono)
                        .text_size(heading_size)
                        .text_color(palette.chrome_text.hsla())
                        .child(t),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .p(chrono.tokens.spacing.md)
                    .children(self.children),
            )
            .children(self.footer)
            .refine_style(&self.style)
            .test_support();

        panel = apply_shadow_for_palette(panel, &palette);

        let close_esc = self.on_close.clone();
        let close_bg = self.on_close;
        let scrim = div()
            .id(self.id)
            .role(Role::Dialog)
            .a11y_modal(true)
            .absolute()
            .inset_0()
            .w_full()
            .h_full()
            .bg(palette.modal_scrim.hsla())
            .opacity(sample.progress.clamp(0.0, 1.0))
            .occlude()
            .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                if ev.keystroke.key == "escape" && !ev.keystroke.modifiers.modified() {
                    if let Some(ref cb) = close_esc {
                        cb(window, cx);
                    }
                    cx.stop_propagation();
                }
            })
            .when(self.close_on_backdrop_press, |el| {
                el.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    if let Some(ref cb) = close_bg {
                        cb(window, cx);
                    }
                    cx.stop_propagation();
                })
            })
            .child(panel.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()))
            .test_support();

        deferred(scrim)
            .with_priority(LayerPriority::SHEET)
            .into_any_element()
    }
}
