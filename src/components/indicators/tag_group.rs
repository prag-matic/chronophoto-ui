//! Keyboard-navigable [`TagGroup`] container with `RovingFocusGroup` and
//! `Backspace`/`Delete` focus restoration on tag removal.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::{LogicalStyledExt as _, StyledExt as _};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::tag_item::{TagItem, next_focus_after_remove};
use crate::a11y::A11yExt as _;
use crate::components::shared::{
    ControlSize, ControlSized, FocusRing, RovingAxis, RovingFocusGroup, RovingFocusItem,
    resolve_focus_handle, resolve_mono_font,
};
use crate::theme::ChronoAppExt;

type TagIndexHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Horizontal roving-focus group of interactive/removable [`TagItem`]s that restores
/// focus to the next/previous tag (or group container) when a tag is removed.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::indicators::{TagGroup, TagItem};
///
/// let group = TagGroup::new("exif-tags")
///     .items([TagItem::new("RAW").removable(true), TagItem::new("35mm")]);
/// assert_eq!(group.len(), 2);
/// ```
#[derive(IntoElement)]
pub struct TagGroup {
    id: ElementId,
    style: StyleRefinement,
    control_size: ControlSize,
    items: Vec<TagItem>,
    accessibility_label: SharedString,
    on_select: Option<TagIndexHandler>,
    on_remove: Option<TagIndexHandler>,
}

impl TagGroup {
    /// Creates a new [`TagGroup`] with the given element `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            control_size: ControlSize::Md,
            items: Vec::new(),
            accessibility_label: "Tags".into(),
            on_select: None,
            on_remove: None,
        }
    }

    /// Appends a single [`TagItem`].
    pub fn item(mut self, item: TagItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`TagItem`]s.
    pub fn items(mut self, items: impl IntoIterator<Item = TagItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Sets an explicit accessibility label (defaults to `"Tags"`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = label.into();
        self
    }

    /// Registers a callback invoked when a tag is clicked or activated via `Space`/`Enter`.
    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked when a tag is removed via `×`, `Backspace`, or `Delete`.
    pub fn on_remove(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_remove = Some(Rc::new(handler));
        self
    }

    /// Returns the number of tags in the group.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns `true` if there are no tags.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl Styled for TagGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ControlSized for TagGroup {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

impl RenderOnce for TagGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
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

        let container_focus =
            resolve_focus_handle(&(self.id.clone(), "container").into(), None, window, cx);
        let restore_state =
            window.use_keyed_state((self.id.clone(), "restore-target"), cx, |_, _| {
                None::<Option<usize>>
            });
        let pending_restore = restore_state.update(cx, |v, _| v.take());
        let total = self.items.len();

        if let Some(target) = pending_restore {
            match target {
                Some(target_idx) if target_idx < total => {
                    let target_id: ElementId =
                        (self.id.clone(), format!("roving-{target_idx}")).into();
                    let target_handle = resolve_focus_handle(&target_id, None, window, cx);
                    target_handle.focus(window, cx);
                }
                _ => container_focus.focus(window, cx),
            }
        }

        let mut group = RovingFocusGroup::new(self.id.clone())
            .axis(RovingAxis::Horizontal)
            .wrap(true)
            .role(Role::List)
            .aria_label(self.accessibility_label)
            .track_focus(&container_focus)
            .flex_row_dir(cx)
            .flex_wrap()
            .items_center()
            .gap(gap);

        for (idx, item) in self.items.into_iter().enumerate() {
            let tag_id: ElementId = (self.id.clone(), format!("tag-{idx}")).into();
            let roving_id: ElementId = (self.id.clone(), format!("roving-{idx}")).into();
            let rem_id: ElementId = (self.id.clone(), format!("remove-{idx}")).into();
            let focus_handle = resolve_focus_handle(&roving_id, None, window, cx);
            let is_focused = !item.disabled && focus_handle.is_focused(window);
            let (bg, fg, border) = if item.disabled {
                (
                    palette.disabled_bg.hsla(),
                    palette.disabled_text.hsla(),
                    palette.disabled_border.hsla(),
                )
            } else if item.selected {
                (
                    palette.surface_selected.hsla(),
                    palette.accent.hsla(),
                    palette.accent.hsla(),
                )
            } else {
                (
                    palette.chrome_elevated.hsla(),
                    item.tone.text_color(&palette),
                    item.tone.border_color(&palette),
                )
            };

            let rem_label: SharedString = format!("Remove {}", item.label).into();
            let on_sel = self.on_select.clone();
            let on_rem_click = self.on_remove.clone();
            let on_rem_key = self.on_remove.clone();
            let restore_click = restore_state.clone();
            let restore_key = restore_state.clone();
            let next_after_remove = next_focus_after_remove(total, idx);

            let chip = div()
                .id(tag_id)
                .role(Role::Button)
                .aria_label(
                    item.accessibility_label
                        .unwrap_or_else(|| item.label.clone()),
                )
                .aria_selected(item.selected)
                .relative()
                .h(height)
                .ps(h_pad, cx)
                .when(!item.removable, |el| el.pe(h_pad, cx))
                .rounded(radius)
                .border_1()
                .border_color(border)
                .bg(bg)
                .text_color(fg)
                .flex_row_dir(cx)
                .items_center()
                .gap(gap)
                .font_family(mono.clone())
                .text_size(text_size)
                .font_weight(item.tone.font_weight())
                .when(!item.disabled, |el| {
                    let h_bg = [palette.surface_hover, palette.surface_selected]
                        [usize::from(item.selected)]
                    .hsla();
                    let h_br =
                        [palette.accent, palette.accent_hover][usize::from(item.selected)].hsla();
                    el.cursor_pointer()
                        .hover(move |s| s.bg(h_bg).border_color(h_br))
                })
                .when(item.dot, |el| {
                    el.child(div().size(dot_size).rounded_full().bg(fg).flex_shrink_0())
                })
                .when_some(item.icon, |el, path| {
                    el.child(Icon::default().path(path).size(icon_size).flex_shrink_0())
                })
                .child(item.label.clone())
                .when(item.removable, |el| {
                    el.child(
                        div()
                            .id(rem_id)
                            .role(Role::Button)
                            .aria_label(rem_label)
                            .h_full()
                            .min_h(height)
                            .min_w(height)
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(!item.disabled, |r| {
                                r.cursor_pointer()
                                    .hover(move |s| s.bg(palette.chrome_border.hsla()))
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                        cx.stop_propagation()
                                    })
                                    .on_click(move |_, window, cx| {
                                        cx.stop_propagation();
                                        restore_click
                                            .update(cx, |v, _| *v = Some(next_after_remove));
                                        if let Some(ref f) = on_rem_click {
                                            f(idx, window, cx);
                                        }
                                    })
                            })
                            .child(Icon::new(IconName::Close).size(icon_size))
                            .test_support(),
                    )
                })
                .when(!item.disabled, |el| {
                    el.child(FocusRing::outer_halo().focused(is_focused).radius(radius))
                })
                .a11y_disabled(item.disabled)
                .test_support();
            let roving = RovingFocusItem::new(roving_id)
                .track_focus(&focus_handle)
                .disabled(item.disabled)
                .typeahead_label(item.label)
                .when(!item.disabled, |el| {
                    el.on_click(move |_, window, cx| {
                        if let Some(ref f) = on_sel {
                            f(idx, window, cx);
                        }
                    })
                    .when(item.removable, |el| {
                        el.on_key_down(move |ev, window, cx| {
                            let k = ev.keystroke.key.as_str();
                            if k == "backspace" || k == "delete" {
                                cx.stop_propagation();
                                restore_key.update(cx, |v, _| *v = Some(next_after_remove));
                                if let Some(ref f) = on_rem_key {
                                    f(idx, window, cx);
                                }
                            }
                        })
                    })
                })
                .child(chip);

            group = group.child(roving);
        }

        group.refine_style(&self.style)
    }
}
