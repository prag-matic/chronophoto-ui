//! Chronophoto-styled tooltip (`GridTooltip`) and `TooltipOverlay` trigger integration.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{
    Placement, StyledExt as _, Tooltip as BaseTooltip, TooltipOverlay, TooltipRequest,
};
use gpui_kit::{
    Action, AnyElement, AnyView, App, AppContext as _, Bounds, ElementId, InteractiveElement as _,
    IntoElement, MouseButton, ParentElement as _, Pixels, Render, RenderOnce, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _,
    relative,
};

use crate::components::shared::{Kbd, apply_shadow_for_palette, resolve_mono_font};
use crate::root::ChronoRootPlugin;
use crate::theme::ChronoAppExt;

type TooltipContentBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

#[derive(Clone)]
enum TooltipContent {
    Text(SharedString),
    Custom(TooltipContentBuilder),
}

struct ActionHint {
    action: Box<dyn Action>,
    context: Option<SharedString>,
}

impl Clone for ActionHint {
    fn clone(&self) -> Self {
        Self {
            action: self.action.boxed_clone(),
            context: self.context.clone(),
        }
    }
}

/// Chronophotographic `0px` tooltip card (`gpui_base::Tooltip` + `popover_bg` +
/// `1px chrome_border` + `TypeToken::micro` + optional [`Kbd`] hint).
///
/// Works both directly as a `RenderOnce` element and with GPUI `.tooltip(...)` or
/// [`GridTooltipExt::grid_tooltip`] via [`Self::build`].
///
/// # Examples
///
/// ```
/// use chronophoto_ui::gpui_kit::Keystroke;
/// use chronophoto_ui::prelude::*;
///
/// let tip = GridTooltip::new("Toggle grid")
///     .id("tip-grid")
///     .kbd(Kbd::new(Keystroke::parse("ctrl-g").unwrap()));
/// let _styled = tip.px_3();
/// ```
#[derive(IntoElement, Clone)]
pub struct GridTooltip {
    id: ElementId,
    style: StyleRefinement,
    content: TooltipContent,
    kbd: Option<Kbd>,
    action: Option<ActionHint>,
}

impl GridTooltip {
    /// Creates a new [`GridTooltip`] displaying `text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            id: "grid-tooltip".into(),
            style: StyleRefinement::default(),
            content: TooltipContent::Text(text.into()),
            kbd: None,
            action: None,
        }
    }

    /// Creates a new [`GridTooltip`] with a custom element builder.
    pub fn element<E: IntoElement>(builder: impl Fn(&mut Window, &mut App) -> E + 'static) -> Self {
        Self {
            id: "grid-tooltip".into(),
            style: StyleRefinement::default(),
            content: TooltipContent::Custom(Rc::new(move |window, cx| {
                builder(window, cx).into_any_element()
            })),
            kbd: None,
            action: None,
        }
    }

    /// Overrides the tooltip [`ElementId`] (defaults to `"grid-tooltip"`).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Resolves and displays the active keybinding for `action` in optional `context`.
    pub fn action(mut self, action: &dyn Action, context: Option<&str>) -> Self {
        self.action = Some(ActionHint {
            action: action.boxed_clone(),
            context: context.map(SharedString::from),
        });
        self
    }

    /// Attaches an explicit [`Kbd`] shortcut badge beside the tooltip text.
    pub fn kbd(mut self, kbd: impl Into<Kbd>) -> Self {
        self.kbd = Some(kbd.into());
        self
    }

    /// Attaches an optional [`Kbd`] shortcut badge.
    pub fn maybe_kbd(mut self, kbd: Option<Kbd>) -> Self {
        self.kbd = kbd;
        self
    }

    /// Wraps this tooltip in a GPUI view (`AnyView`) for `.tooltip(...)` or [`TooltipOverlay`].
    pub fn build(self, _window: &mut Window, cx: &mut App) -> AnyView {
        cx.new(|_| GridTooltipView(self)).into()
    }
}

impl Styled for GridTooltip {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for GridTooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let resolved_kbd = self.kbd.or_else(|| {
            self.action.as_ref().and_then(|hint| {
                Kbd::binding_for_action(hint.action.as_ref(), hint.context.as_deref(), window)
            })
        });

        let content_el = div()
            .min_w_0()
            .debug_selector(|| "chrono-grid-tooltip".to_string())
            .child(match self.content {
                TooltipContent::Text(text) => text.into_any_element(),
                TooltipContent::Custom(builder) => builder(window, cx),
            });

        let (palette, text_size, h_pad, v_pad, gap, radius, line_h) = {
            let chrono = cx.chrono();
            let micro = chrono.tokens.typography.micro;
            (
                chrono.palette,
                chrono.typography.scale_token(micro),
                chrono.tokens.spacing.sm,
                chrono.tokens.spacing.xs,
                chrono.tokens.spacing.sm,
                chrono.tokens.radii.control,
                micro.line_height,
            )
        };
        let mono = resolve_mono_font(cx);

        let card = BaseTooltip::new(self.id)
            .bg(palette.popover_bg.hsla())
            .border_1()
            .border_color(palette.chrome_border.hsla())
            .rounded(radius)
            .px(h_pad)
            .py(v_pad)
            .flex()
            .items_center()
            .justify_between()
            .gap(gap)
            .font_family(mono)
            .text_size(text_size)
            .line_height(relative(line_h))
            .text_color(palette.chrome_text.hsla())
            .child(content_el)
            .when_some(resolved_kbd, |el, kbd| el.child(kbd));

        apply_shadow_for_palette(card, &palette).refine_style(&self.style)
    }
}

struct GridTooltipView(GridTooltip);

impl Render for GridTooltipView {
    fn render(
        &mut self,
        _window: &mut Window,
        _cx: &mut gpui_kit::Context<Self>,
    ) -> impl IntoElement {
        self.0.clone()
    }
}

/// Attaches a managed [`GridTooltip`] routed through [`ChronoRootPlugin`]'s [`TooltipOverlay`]
/// at [`LayerPriority::TOOLTIP`](crate::components::shared::LayerPriority::TOOLTIP) (`200`),
/// falling back to GPUI's native `.tooltip(...)` when no `Root` plugin is mounted.
pub trait GridTooltipExt: StatefulInteractiveElement + gpui_kit::base::ElementExt + Sized {
    /// Displays a [`GridTooltip`] with `text` on hover.
    fn grid_tooltip(self, text: impl Into<SharedString>) -> Self {
        let text = text.into();
        self.grid_tooltip_with(None, None, move |window, cx| {
            GridTooltip::new(text.clone())
                .id("chrono-hover-tooltip")
                .build(window, cx)
        })
    }

    /// Displays a custom [`GridTooltip`] view built by `build_tooltip` with optional placement
    /// and show delay overrides.
    fn grid_tooltip_with(
        self,
        placement: Option<Placement>,
        show_delay: Option<Duration>,
        build_tooltip: impl Fn(&mut Window, &mut App) -> AnyView + 'static,
    ) -> Self {
        let build_tooltip = Rc::new(build_tooltip);
        let bounds_cell = Rc::new(RefCell::new(Bounds::<Pixels>::default()));
        let bounds_writer = bounds_cell.clone();
        let fallback_builder = build_tooltip.clone();

        self.on_prepaint(move |bounds, _, _| {
            *bounds_writer.borrow_mut() = bounds;
        })
        .on_hover(move |hovered, window, cx| {
            let Some(overlay) = ChronoRootPlugin::tooltip_overlay(window, cx) else {
                return;
            };
            let bounds = *bounds_cell.borrow();
            overlay.update(cx, |overlay: &mut TooltipOverlay, cx| {
                if *hovered {
                    let build = build_tooltip.clone();
                    let mut req = TooltipRequest::new(bounds, move |w, cx| build(w, cx));
                    if let Some(p) = placement {
                        req = req.with_placement(p);
                    }
                    if let Some(d) = show_delay {
                        req = req.with_show_delay(d);
                    }
                    overlay.request_show(req, window, cx);
                } else {
                    overlay.request_hide(window, cx);
                }
            });
        })
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            if let Some(overlay) = ChronoRootPlugin::tooltip_overlay(window, cx) {
                overlay.update(cx, |overlay, cx| overlay.hide(cx));
            }
        })
        .tooltip(move |window, cx| {
            if ChronoRootPlugin::tooltip_overlay(window, cx).is_some() {
                cx.new(|_| gpui_kit::EmptyView).into()
            } else {
                fallback_builder(window, cx)
            }
        })
    }
}

impl<E: StatefulInteractiveElement + gpui_kit::base::ElementExt> GridTooltipExt for E {}
