//! Keyed [`Accordion`] wrapping `gpui_base::Accordion`, [`RovingFocusGroup`],
//! `GridSectionHeader`-styled triggers, and `MotionReveal` (`140ms`).

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::{
    Accordion as BaseAccordion, AccordionItem as BaseAccordionItem, MotionReveal, StyledExt as _,
    TestSupportExt as _,
};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::a11y::A11yExt as _;
use crate::components::shared::{
    FocusRing, RovingAxis, RovingFocusGroup, apply_interactive_focus, resolve_focus_handle,
    resolve_mono_font,
};
use crate::theme::ChronoAppExt;

/// Single- or multi-expand mode for [`Accordion`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AccordionMode {
    /// At most one item is expanded at a time.
    #[default]
    Single,
    /// Multiple items may be expanded simultaneously.
    Multiple,
}

/// Item descriptor for [`Accordion`].
pub struct AccordionItem<K> {
    /// Key identifying this item.
    pub key: K,
    /// Trigger heading label.
    pub title: SharedString,
    /// Disables toggling for this item.
    pub disabled: bool,
    /// Panel body content.
    pub content: AnyElement,
}

impl<K> AccordionItem<K> {
    /// Creates a new [`AccordionItem`] with `key`, `title`, and `content`.
    pub fn new(key: K, title: impl Into<SharedString>, content: impl IntoElement) -> Self {
        Self {
            key,
            title: title.into(),
            disabled: false,
            content: content.into_any_element(),
        }
    }

    /// Disables interaction on this item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

type ExpandChangeHandler<K> = Rc<dyn Fn(&[K], &mut Window, &mut App)>;

/// Keyed [`Accordion`] with vertical [`RovingFocusGroup`], single/multiple expand,
/// `heading_level`, `GridSectionHeader`-styled triggers, and `MotionReveal` (`140ms`).
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::navigation::{Accordion, AccordionItem, AccordionMode};
///
/// let acc = Accordion::new("exif-acc")
///     .mode(AccordionMode::Single)
///     .item(AccordionItem::new("cam", "CAMERA", div().child("Leica M6")));
/// let _ = acc;
/// ```
#[derive(IntoElement)]
pub struct Accordion<K: Clone + PartialEq + 'static> {
    id: ElementId,
    style: StyleRefinement,
    mode: AccordionMode,
    heading_level: usize,
    expanded: Option<Vec<K>>,
    items: Vec<AccordionItem<K>>,
    on_expand_change: Option<ExpandChangeHandler<K>>,
}

impl<K: Clone + PartialEq + 'static> Accordion<K> {
    /// Creates a new [`Accordion`] with the given `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            mode: AccordionMode::Single,
            heading_level: 3,
            expanded: None,
            items: Vec::new(),
            on_expand_change: None,
        }
    }

    /// Sets [`AccordionMode::Single`] or [`AccordionMode::Multiple`].
    pub fn mode(mut self, mode: AccordionMode) -> Self {
        self.mode = mode;
        self
    }

    /// Sets the ARIA heading level for item triggers (defaults to `3`).
    pub fn heading_level(mut self, level: usize) -> Self {
        self.heading_level = level.clamp(1, 6);
        self
    }

    /// Controls expanded keys externally (defaults to keyed internal state).
    pub fn expanded(mut self, keys: Vec<K>) -> Self {
        self.expanded = Some(keys);
        self
    }

    /// Appends an [`AccordionItem`].
    pub fn item(mut self, item: AccordionItem<K>) -> Self {
        self.items.push(item);
        self
    }

    /// Registers an expand-change callback.
    pub fn on_expand_change(
        mut self,
        handler: impl Fn(&[K], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_expand_change = Some(Rc::new(handler));
        self
    }
}

impl<K: Clone + PartialEq + 'static> Styled for Accordion<K> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl<K: Clone + PartialEq + 'static> RenderOnce for Accordion<K> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state =
            window.use_keyed_state((self.id.clone(), "expanded"), cx, |_, _| Vec::<K>::new());
        let expanded_keys = self.expanded.unwrap_or_else(|| state.read(cx).clone());

        let chrono = cx.chrono();
        let palette = chrono.palette;
        let sp_md = chrono.tokens.spacing.md;
        let mono = resolve_mono_font(cx);
        let header_h = chrono
            .typography
            .scale(chrono.tokens.chrome.section_header_height);
        let header_size = chrono
            .typography
            .scale_token(chrono.tokens.typography.header);
        let icon_sz = chrono.typography.scale(px(12.0));
        let overlay_ms = chrono.tokens.motion.overlay_ms;
        let mode = self.mode;
        let heading_level = self.heading_level;

        let mut acc = BaseAccordion::new(self.id.clone())
            .w_full()
            .flex()
            .flex_col();

        for (idx, item) in self.items.into_iter().enumerate() {
            let is_open = expanded_keys.contains(&item.key);
            let progress = crate::motion::chrono_transition(
                (self.id.clone(), format!("rev-{idx}")),
                if is_open { 1.0_f32 } else { 0.0_f32 },
                overlay_ms,
                window,
                cx,
            );
            let hdr_id: ElementId = (self.id.clone(), format!("hdr-{idx}")).into();
            let focus = resolve_focus_handle(&hdr_id, None, window, cx);
            let tab_stop =
                RovingFocusGroup::register_item(&focus, item.disabled, Some(item.title.clone()))
                    .unwrap_or(true);
            let is_focused = !item.disabled && focus.is_focused(window);
            let key = item.key;
            let state_cl = state.clone();
            let cb = self.on_expand_change.clone();
            let current = expanded_keys.clone();

            let trigger = div()
                .id(hdr_id)
                .relative()
                .w_full()
                .h(header_h)
                .px(sp_md)
                .bg(palette.surface_header_bg.hsla())
                .border_b_1()
                .border_color(palette.chrome_border.hsla())
                .flex()
                .items_center()
                .justify_between()
                .font_family(mono.clone())
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(header_size)
                .text_color(if item.disabled {
                    palette.disabled_text.hsla()
                } else if is_open {
                    palette.chrome_text.hsla()
                } else {
                    palette.chrome_muted.hsla()
                });
            let trigger = apply_interactive_focus(trigger, &focus, tab_stop, item.disabled, window)
                .when(!item.disabled, |el| {
                    el.cursor_pointer()
                        .hover(move |s| {
                            s.bg(palette.chrome_hover.hsla())
                                .text_color(palette.chrome_text.hsla())
                        })
                        .on_click(move |_, window, cx| {
                            let mut next = current.clone();
                            if next.contains(&key) {
                                next.retain(|k| k != &key);
                            } else {
                                if mode == AccordionMode::Single {
                                    next.clear();
                                }
                                next.push(key.clone());
                            }
                            state_cl.update(cx, |s, cx| {
                                *s = next.clone();
                                cx.notify();
                            });
                            if let Some(ref f) = cb {
                                f(&next, window, cx);
                            }
                        })
                })
                .child(
                    div()
                        .id((self.id.clone(), format!("heading-{idx}")))
                        .role(Role::Heading)
                        .aria_level(heading_level)
                        .child(item.title),
                )
                .child(
                    Icon::new(if is_open {
                        IconName::ChevronDown
                    } else {
                        IconName::ChevronRight
                    })
                    .size(icon_sz),
                )
                .when(!item.disabled, |el| {
                    el.child(
                        FocusRing::rail()
                            .id((self.id.clone(), format!("focus-{idx}")))
                            .focused(is_focused),
                    )
                })
                .a11y_disabled(item.disabled)
                .test_support();

            let body = (is_open || progress > 0.01).then(|| {
                MotionReveal::new(
                    (self.id.clone(), format!("panel-{idx}")),
                    progress,
                    div().p(sp_md).child(item.content).into_any_element(),
                )
            });

            acc = acc.child(
                BaseAccordionItem::new()
                    .open(is_open)
                    .disabled(item.disabled)
                    .child(trigger)
                    .children(body),
            );
        }

        RovingFocusGroup::new((self.id, "roving"))
            .axis(RovingAxis::Vertical)
            .child(acc)
            .refine_style(&self.style)
    }
}
