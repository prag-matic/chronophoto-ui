//! Flush `1px`-divided segmented control (`SegmentedControl`) with horizontal
//! `RovingFocusGroup` navigation.

use std::collections::BTreeSet;
use std::rc::Rc;

use gpui_kit::base::{Disableable, LogicalStyledExt as _, StyledExt as _};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::segment_item::{SegmentItem, SegmentedSelectionMode};
use crate::a11y::A11yExt as _;
use crate::components::shared::{
    ControlSize, ControlSized, FocusRing, GridTone, GridTooltipExt as _, RovingAxis,
    RovingFocusGroup, resolve_focus_handle, resolve_mono_font,
};
use crate::motion::{chrono_spring, chrono_transition};
use crate::theme::ChronoAppExt;

type SegmentedChangeHandler = Rc<dyn Fn(&[usize], &mut Window, &mut App)>;
type SegmentedSelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Flush `0px` segmented control bar with `1px` construction-grid dividers and
/// horizontal [`RovingFocusGroup`] keyboard navigation.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::components::actions::*;
/// use chronophoto_ui::prelude::*;
/// let ctrl = SegmentedControl::new("view-mode")
///     .selection_mode(SegmentedSelectionMode::Single)
///     .items([SegmentItem::new("grid", "Grid"), SegmentItem::new("list", "List")])
///     .selected_index(Some(0));
/// assert_eq!(ctrl.selected(), &[0]);
/// ```
#[derive(IntoElement)]
pub struct SegmentedControl {
    id: ElementId,
    style: StyleRefinement,
    control_size: ControlSize,
    selection_mode: SegmentedSelectionMode,
    tone: GridTone,
    disabled: bool,
    items: Vec<SegmentItem>,
    selected: BTreeSet<usize>,
    accessibility_label: Option<SharedString>,
    on_change: Option<SegmentedChangeHandler>,
    on_select: Option<SegmentedSelectHandler>,
}

impl SegmentedControl {
    /// Creates a new [`SegmentedControl`] with the given element `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            control_size: ControlSize::Md,
            selection_mode: SegmentedSelectionMode::Single,
            tone: GridTone::default(),
            disabled: false,
            items: Vec::new(),
            selected: BTreeSet::new(),
            accessibility_label: None,
            on_change: None,
            on_select: None,
        }
    }

    /// Sets single-select or multi-select mode.
    pub fn selection_mode(mut self, mode: SegmentedSelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// Sets the surface polarity and emphasis tone.
    pub fn tone(mut self, tone: GridTone) -> Self {
        self.tone = tone;
        self
    }

    /// Appends a single [`SegmentItem`].
    pub fn item(mut self, item: SegmentItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`SegmentItem`]s.
    pub fn items(mut self, items: impl IntoIterator<Item = SegmentItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Sets the active index for single-select mode.
    pub fn selected_index(mut self, index: Option<usize>) -> Self {
        self.selected.clear();
        if let Some(i) = index {
            self.selected.insert(i);
        }
        self
    }

    /// Sets the active indices (useful for [`SegmentedSelectionMode::Multiple`]).
    pub fn selected_indices(mut self, indices: impl IntoIterator<Item = usize>) -> Self {
        self.selected = indices.into_iter().collect();
        self
    }

    /// Returns the currently selected indices in ascending order.
    pub fn selected(&self) -> Vec<usize> {
        self.selected.iter().copied().collect()
    }

    /// Sets an explicit accessibility label for the group container.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Registers a callback invoked with the updated selected indices slice.
    pub fn on_change(
        mut self,
        handler: impl Fn(&[usize], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked with the activated segment index.
    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl Styled for SegmentedControl {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for SegmentedControl {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl ControlSized for SegmentedControl {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

impl RenderOnce for SegmentedControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = cx.chrono().palette;
        let chrono = cx.chrono();
        let height = self.control_size.scaled_height(chrono);
        let h_pad = self.control_size.horizontal_padding(&chrono.tokens);
        let icon_size = chrono.typography.scale(self.control_size.icon_size());
        let radius = chrono.tokens.radii.control;
        let text_size = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let gap = chrono.tokens.spacing.xs;
        let mono_font = resolve_mono_font(cx);

        let (border_col, rest_bg, rest_fg, hover_bg, hover_fg, sel_bg, sel_fg) =
            super::segment_colors(&palette, self.tone, self.disabled);
        let (micro_ms, state_ms) = (chrono.tokens.motion.micro_ms, chrono.tokens.motion.state_ms);

        let active_index = self.selected.iter().next().copied();
        let mut group = RovingFocusGroup::new(self.id.clone())
            .axis(RovingAxis::Horizontal)
            .wrap(true)
            .active_index(active_index)
            .role(Role::Group)
            .when_some(self.accessibility_label, |el, lbl| el.aria_label(lbl))
            .flex_row_dir(cx)
            .items_center()
            .h(height)
            .rounded(radius)
            .border_1()
            .border_color(border_col)
            .bg(rest_bg);

        for (idx, item) in self.items.into_iter().enumerate() {
            let item_disabled = self.disabled || item.disabled;
            let is_selected = self.selected.contains(&idx);
            let seg_id: ElementId = (self.id.clone(), format!("seg-{idx}")).into();
            let roving_id: ElementId = (self.id.clone(), format!("roving-{idx}")).into();
            let focus_handle = resolve_focus_handle(&roving_id, None, window, cx);
            let is_focused = !item_disabled && focus_handle.is_focused(window);
            let target = if is_selected { 1.0 } else { 0.0 };
            let sel_t = chrono_transition(
                (self.id.clone(), format!("sel-{idx}")),
                target,
                micro_ms,
                window,
                cx,
            );
            let bar_w = chrono_spring(
                (self.id.clone(), format!("bar-{idx}")),
                target,
                state_ms,
                window,
                cx,
            );
            let (item_bg, item_fg) = super::segment_item_colors(
                &palette,
                item_disabled,
                rest_bg,
                rest_fg,
                sel_bg,
                sel_fg,
                sel_t,
            );
            let (on_change, on_select, mode, current_selected) = (
                self.on_change.clone(),
                self.on_select.clone(),
                self.selection_mode,
                self.selected.clone(),
            );
            let a11y_label = item
                .accessibility_label
                .unwrap_or_else(|| item.label.clone());

            let inner = div()
                .id(seg_id)
                .role(Role::Button)
                .aria_label(a11y_label)
                .aria_toggled(super::toggled_attr(is_selected))
                .relative()
                .h_full()
                .min_h(px(24.0))
                .px(h_pad)
                .flex_row_dir(cx)
                .items_center()
                .justify_center()
                .gap(gap)
                .font_family(mono_font.clone())
                .text_size(text_size)
                .font_weight(FontWeight::SEMIBOLD)
                .bg(item_bg)
                .text_color(item_fg)
                .when(idx > 0, |el| {
                    el.border_s(px(1.0), cx).border_color(border_col)
                })
                .when(!item_disabled, |el| {
                    el.cursor_pointer()
                        .hover(move |s| match is_selected {
                            true => s.bg(sel_bg).text_color(sel_fg),
                            false => s.bg(hover_bg).text_color(hover_fg),
                        })
                        .active(move |s| s.bg(sel_bg).text_color(sel_fg))
                })
                .when(item_disabled, |el| {
                    el.cursor_default()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                })
                .when_some(item.tooltip, |el, tip| el.grid_tooltip(tip))
                .when_some(item.icon, |el, path| {
                    el.child(Icon::default().path(path).size(icon_size).flex_shrink_0())
                })
                .child(div().min_w_0().truncate().child(item.label.clone()))
                .when(!item_disabled && bar_w > 0.01, |el| {
                    el.child(super::segment_active_bar(bar_w, sel_fg))
                })
                .when(!item_disabled, |el| {
                    el.child(
                        FocusRing::rail()
                            .id((self.id.clone(), format!("focus-{idx}")))
                            .focused(is_focused),
                    )
                })
                .a11y_disabled(item_disabled)
                .test_support();

            let seg = super::wrap_roving_segment(
                roving_id,
                &focus_handle,
                item_disabled,
                item.label.clone(),
                inner,
                mode,
                current_selected,
                idx,
                on_select,
                on_change,
            );

            group = group.child(seg);
        }

        group.refine_style(&self.style)
    }
}
