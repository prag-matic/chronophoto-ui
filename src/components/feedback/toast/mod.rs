//! [`ToastStack`] and [`ToastCard`] rendered at [`LayerPriority::TOAST`] with RTL corner
//! mirroring, `LiveRegion` announcements without duplication, and `reduce_motion` support.

mod state;

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::base::{
    LayoutDirection, LogicalStyledExt, StyledExt as _, TestSupportExt as _, ToastMotion,
    ToastStack as BaseToastStack,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

pub use state::{ToastItem, ToastStackState};

use crate::a11y::{Live, LiveRegion};
use crate::components::actions::{GridBoxedButton, GridCellButton};
use crate::components::shared::{
    AlertTone, CellBorder, ControlSize, ControlSized as _, LayerPriority, apply_shadow_for_palette,
    resolve_mono_font, resolve_sans_font,
};
use crate::theme::ChronoAppExt;

type DismissHandler = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// Individual `0px` toast card with `3px` leading [`AlertTone`] bar, optional action,
/// dismiss `X` button, and [`LiveRegion`] (`Alert`/`Assertive` vs `Status`/`Polite`).
///
/// # Examples
///
/// ```
/// use chronophoto_ui::components::feedback::{ToastCard, ToastItem};
/// use chronophoto_ui::components::shared::AlertTone;
///
/// let card = ToastCard::new(
///     ToastItem::new("saved", "EXPORT COMPLETE").tone(AlertTone::Success),
/// );
/// let _ = card;
/// ```
#[derive(IntoElement)]
pub struct ToastCard {
    item: ToastItem,
    on_dismiss: Option<DismissHandler>,
}

impl ToastCard {
    /// Creates a new [`ToastCard`] from `item`.
    pub fn new(item: ToastItem) -> Self {
        Self {
            item,
            on_dismiss: None,
        }
    }

    /// Registers a dismiss callback invoked with the toast ID when `X` is clicked.
    pub fn on_dismiss(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ToastCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = chrono.palette;
        let mono = resolve_mono_font(cx);
        let sans = resolve_sans_font(cx);
        let max_w = chrono.typography.scale(px(380.0));
        let bar_w = chrono.typography.scale(px(3.0));
        let heading_sz = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let body_sz = chrono.typography.scale_token(chrono.tokens.typography.body);

        let is_urgent = matches!(self.item.tone, AlertTone::Danger | AlertTone::Warning);
        let bar_col = self.item.tone.accent_color(&palette);
        let live_mode = if is_urgent {
            Live::Assertive
        } else {
            Live::Polite
        };

        let id = self.item.id.clone();
        let dismiss_cb = self.on_dismiss;
        let dismiss_id: ElementId = SharedString::from(format!("toast-dismiss-{id}")).into();
        let dismiss_btn = GridCellButton::new(dismiss_id)
            .icon(IconName::Close)
            .accessibility_label("Dismiss notification")
            .border(CellBorder::Start)
            .h_auto()
            .on_click(move |_, window, cx| {
                if let Some(ref f) = dismiss_cb {
                    f(&id, window, cx);
                }
            });

        let action_id: ElementId =
            SharedString::from(format!("toast-action-{}", self.item.id)).into();
        let action_btn = self.item.action_label.map(|lbl| {
            let on_act = self.item.on_action;
            GridBoxedButton::new(action_id)
                .label(lbl)
                .control_size(ControlSize::Sm)
                .when_some(on_act, |b, f| b.on_click(move |ev, w, cx| f(ev, w, cx)))
        });

        let live_id: ElementId = SharedString::from(format!("toast-live-{}", self.item.id)).into();
        let content_col = LiveRegion::new(live_id, live_mode)
            .flex_1()
            .min_w_0()
            .p(chrono.tokens.spacing.sm)
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                div()
                    .font_family(mono)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(heading_sz)
                    .text_color(palette.chrome_text.hsla())
                    .child(self.item.title),
            )
            .when_some(self.item.description, |el, desc| {
                el.child(
                    div()
                        .font_family(sans)
                        .text_size(body_sz)
                        .text_color(palette.chrome_muted.hsla())
                        .child(desc),
                )
            })
            .children(action_btn);

        let card_id: ElementId = SharedString::from(format!("toast-card-{}", self.item.id)).into();
        let card = div()
            .id(card_id)
            .w(max_w)
            .max_w_full()
            .bg(palette.popover_bg.hsla())
            .border_1()
            .border_color(palette.chrome_border.hsla())
            .rounded(chrono.tokens.radii.control)
            .flex_row_dir(cx)
            .items_stretch()
            .child(div().w(bar_w).flex_shrink_0().bg(bar_col))
            .child(content_col)
            .child(dismiss_btn)
            .test_support();

        apply_shadow_for_palette(card, &palette)
    }
}

/// Anchored toast stack rendering [`ToastCard`]s at [`LayerPriority::TOAST`].
///
/// Defaults to `Anchor::BottomRight` (mirrored to `BottomLeft` in RTL).
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::feedback::{ToastStack, ToastStackState};
///
/// # fn example(cx: &mut App, state: Entity<ToastStackState>) {
/// let stack = ToastStack::new(&state).id("main-toasts");
/// let _ = stack;
/// # }
/// ```
#[derive(IntoElement)]
pub struct ToastStack {
    id: ElementId,
    style: StyleRefinement,
    state: Entity<ToastStackState>,
    anchor: Anchor,
}

impl ToastStack {
    /// Creates a new [`ToastStack`] bound to `state` (defaults to `Anchor::BottomRight`).
    pub fn new(state: &Entity<ToastStackState>) -> Self {
        Self {
            id: ("toast-stack", state.entity_id().as_u64()).into(),
            style: StyleRefinement::default(),
            state: state.clone(),
            anchor: Anchor::BottomRight,
        }
    }

    /// Overrides the element ID.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the logical corner anchor (RTL mirrors `Left`/`Right`).
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }
}

impl Styled for ToastStack {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ToastStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let items: Vec<(SharedString, ToastItem)> = self
            .state
            .read(cx)
            .visible_items()
            .map(|(id, item, _)| (id.clone(), item.clone()))
            .collect();
        if items.is_empty() {
            return div().into_any_element();
        }

        let rtl = LayoutDirection::global(cx).is_rtl();
        let placement = match (self.anchor, rtl) {
            (Anchor::BottomRight, true) => Anchor::BottomLeft,
            (Anchor::BottomLeft, true) => Anchor::BottomRight,
            (Anchor::TopRight, true) => Anchor::TopLeft,
            (Anchor::TopLeft, true) => Anchor::TopRight,
            (a, _) => a,
        };

        let mut motion = ToastMotion::sonner();
        if cx.reduce_motion() {
            motion.duration = Duration::ZERO;
            motion.exit_duration = Duration::ZERO;
        }

        let chrono = cx.chrono();
        let stack_w = chrono.typography.scale(px(380.0));
        let pad = chrono.tokens.spacing.md;
        let st_read = self.state.read(cx);
        let stack_state = st_read.stack_state.clone();
        let focus_handle = st_read.focus_handle.clone();

        let mut stack = BaseToastStack::new(self.id, stack_state)
            .placement(placement)
            .motion(motion)
            .focus_handle(focus_handle)
            .w(stack_w)
            .max_w_full();

        for (id, item) in items {
            let st_dis = self.state.clone();
            let item_id: ElementId = SharedString::from(format!("toast-item-{id}")).into();
            stack = stack.item(
                item_id,
                ToastCard::new(item).on_dismiss(move |tid, _, cx| {
                    st_dis.update(cx, |s, cx| {
                        s.dismiss_toast(tid, cx);
                    });
                }),
            );
        }

        let is_bottom = matches!(placement, Anchor::BottomLeft | Anchor::BottomRight);
        let is_right = matches!(placement, Anchor::TopRight | Anchor::BottomRight);
        let vp = window.viewport_size();
        let overlay = div()
            .absolute()
            .top_0()
            .left_0()
            .when(vp.width > px(0.0) && vp.height > px(0.0), |el| {
                el.w(vp.width).h(vp.height)
            })
            .when(vp.width <= px(0.0) || vp.height <= px(0.0), |el| {
                el.inset_0()
            })
            .p(pad)
            .flex()
            .when(is_bottom, |el| el.items_end())
            .when(!is_bottom, |el| el.items_start())
            .when(is_right, |el| el.justify_end())
            .when(!is_right, |el| el.justify_start())
            .child(stack.refine_style(&self.style));

        deferred(overlay)
            .with_priority(LayerPriority::TOAST)
            .into_any_element()
    }
}
