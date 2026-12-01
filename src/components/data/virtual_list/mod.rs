//! Virtualized [`VirtualList`] supporting uniform (`ControlSized`) and variable item sizing,
//! optional `Role::ListBox` keyboard selection, `0px` `Scrollbar`, and [`EmptyState`] fallback.

mod state;

use std::rc::Rc;

use gpui_kit::base::{
    LayoutDirection, ScrollbarMode, StyledExt as _, TestSupportExt as _, virtual_list,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

pub use state::VirtualListState;

use crate::components::indicators::GridSelectionBar;
use crate::components::layout::EmptyState;
use crate::components::shared::{ControlSize, ControlSized, FocusRing, chrono_scrollbar};
use crate::theme::ChronoAppExt;

type ItemRenderer = Rc<dyn Fn(usize, bool, bool, &mut Window, &mut App) -> AnyElement>;
type SelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Virtualized list supporting uniform (`ControlSized`) or variable item sizes across
/// `Axis::{Vertical, Horizontal}`, optional `Role::ListBox` selection, `0px` `Scrollbar`,
/// and [`EmptyState`] fallback.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::data::{VirtualList, VirtualListState};
///
/// # fn example(cx: &mut App, state: Entity<VirtualListState>) {
/// let list = VirtualList::new(&state)
///     .selectable(true)
///     .render_item(|ix, _sel, _foc, _, _| div().child(format!("Row {ix}")).into_any_element());
/// let _ = list;
/// # }
/// ```
#[derive(IntoElement)]
pub struct VirtualList {
    id: ElementId,
    style: StyleRefinement,
    state: Entity<VirtualListState>,
    axis: Axis,
    control_size: ControlSize,
    item_sizes: Option<Vec<Size<Pixels>>>,
    selectable: bool,
    scrollbar_mode: ScrollbarMode,
    empty_title: SharedString,
    render_item: Option<ItemRenderer>,
    on_select: Option<SelectHandler>,
}

impl VirtualList {
    /// Creates a new [`VirtualList`] bound to `state`.
    pub fn new(state: &Entity<VirtualListState>) -> Self {
        Self {
            id: ("virtual-list", state.entity_id().as_u64()).into(),
            style: StyleRefinement::default(),
            state: state.clone(),
            axis: Axis::Vertical,
            control_size: ControlSize::Md,
            item_sizes: None,
            selectable: false,
            scrollbar_mode: ScrollbarMode::Scrolling,
            empty_title: "NO ITEMS".into(),
            render_item: None,
            on_select: None,
        }
    }

    /// Overrides the element ID.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets `Axis::Vertical` (default) or `Axis::Horizontal`.
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// Supplies explicit per-item sizes (otherwise uniform `ControlSized` height/width is used).
    pub fn item_sizes(mut self, sizes: Vec<Size<Pixels>>) -> Self {
        self.item_sizes = Some(sizes);
        self
    }

    /// Enables `Role::ListBox`/`Role::ListItem` keyboard & click selection.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Sets the `0px` scrollbar visibility mode.
    pub fn scrollbar_mode(mut self, mode: ScrollbarMode) -> Self {
        self.scrollbar_mode = mode;
        self
    }

    /// Sets the [`EmptyState`] title shown when `item_count == 0`.
    pub fn empty_title(mut self, title: impl Into<SharedString>) -> Self {
        self.empty_title = title.into();
        self
    }

    /// Sets the item renderer `(index, is_selected, is_focused, window, cx) -> AnyElement`.
    pub fn render_item(
        mut self,
        f: impl Fn(usize, bool, bool, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.render_item = Some(Rc::new(f));
        self
    }

    /// Registers a selection callback invoked when an item is selected.
    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl Styled for VirtualList {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ControlSized for VirtualList {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

impl RenderOnce for VirtualList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (count, selected, focused_idx, focus_handle, scroll_handle) = {
            let s = self.state.read(cx);
            (
                s.item_count,
                s.selected,
                s.focused_index,
                s.focus_handle.clone(),
                s.scroll_handle.clone(),
            )
        };
        if count == 0 {
            return EmptyState::new((self.id, "empty"), self.empty_title)
                .refine_style(&self.style)
                .into_any_element();
        }

        let chrono = cx.chrono();
        let palette = chrono.palette;
        let row_h = self.control_size.scaled_height(chrono);
        let sizes = Rc::new(self.item_sizes.unwrap_or_else(|| {
            let item_sz = match self.axis {
                Axis::Vertical => gpui_kit::size(px(10_000.0), row_h),
                Axis::Horizontal => gpui_kit::size(row_h * 4.0, row_h),
            };
            vec![item_sz; count]
        }));

        let list_focused = self.selectable && focus_handle.is_focused(window);
        let rtl = LayoutDirection::global(cx).is_rtl();
        let selectable = self.selectable;
        let renderer = self.render_item;
        let st_render = self.state.clone();
        let on_sel = self.on_select.clone();
        let list_id = self.id.clone();

        let vlist = virtual_list(
            self.state.clone(),
            (self.id.clone(), "vlist"),
            self.axis,
            sizes,
            move |_, range, window, cx| {
                let app_cx: &mut App = cx;
                range
                    .map(|ix| {
                        let is_sel = selectable && selected == Some(ix);
                        let is_foc = list_focused && focused_idx == Some(ix);
                        let body = renderer
                            .as_ref()
                            .map(|f| f(ix, is_sel, is_foc, window, app_cx));
                        let st_clk = st_render.clone();
                        let cb_clk = on_sel.clone();
                        div()
                            .id((list_id.clone(), format!("item-{ix}")))
                            .relative()
                            .w_full()
                            .h_full()
                            .flex()
                            .items_center()
                            .when(selectable, |el| {
                                el.role(Role::ListItem)
                                    .bg(if is_sel {
                                        palette.surface_selected.hsla()
                                    } else {
                                        gpui_kit::transparent_black()
                                    })
                                    .on_click(move |_, window, cx| {
                                        st_clk.update(cx, |s, cx| s.set_selected(Some(ix), cx));
                                        if let Some(ref f) = cb_clk {
                                            f(ix, window, cx);
                                        }
                                    })
                                    .child(GridSelectionBar::new(is_sel))
                                    .child(FocusRing::rail().focused(is_foc))
                            })
                            .children(body)
                            .test_support()
                    })
                    .collect()
            },
        )
        .track_scroll(&scroll_handle)
        .size_full();

        let st_keys = self.state.clone();
        let on_sel_keys = self.on_select;
        let axis = self.axis;
        let role = if self.selectable {
            Role::ListBox
        } else {
            Role::List
        };

        let body_size = chrono.typography.scale_token(chrono.tokens.typography.body);
        let mono = crate::components::shared::resolve_mono_font(cx);

        div()
            .id(self.id)
            .role(role)
            .relative()
            .size_full()
            .overflow_hidden()
            .font_family(mono)
            .text_size(body_size)
            .text_color(palette.surface_text.hsla())
            .when(self.selectable, |el| {
                el.track_focus(&focus_handle.tab_stop(true)).on_key_down(
                    move |ev: &KeyDownEvent, window, cx| {
                        let (prev_k, next_k) = match axis {
                            Axis::Vertical => ("up", "down"),
                            Axis::Horizontal if rtl => ("right", "left"),
                            Axis::Horizontal => ("left", "right"),
                        };
                        match ev.keystroke.key.as_str() {
                            k if k == prev_k => st_keys.update(cx, |s, cx| s.step_focus(-1, cx)),
                            k if k == next_k => st_keys.update(cx, |s, cx| s.step_focus(1, cx)),
                            "pageup" => st_keys.update(cx, |s, cx| s.step_focus(-10, cx)),
                            "pagedown" => st_keys.update(cx, |s, cx| s.step_focus(10, cx)),
                            "home" => {
                                st_keys.update(cx, |s, cx| s.step_focus(-(count as isize), cx))
                            }
                            "end" => st_keys.update(cx, |s, cx| s.step_focus(count as isize, cx)),
                            "enter" => {
                                let ix = st_keys.update(cx, |s, cx| {
                                    if let Some(i) = s.focused_index {
                                        s.set_selected(Some(i), cx);
                                    }
                                    s.selected
                                });
                                if let (Some(i), Some(f)) = (ix, on_sel_keys.as_ref()) {
                                    f(i, window, cx);
                                }
                            }
                            _ => return,
                        }
                        cx.stop_propagation();
                    },
                )
            })
            .child(vlist)
            .child(div().absolute().inset_0().child(chrono_scrollbar(
                &scroll_handle,
                self.axis,
                self.scrollbar_mode,
                cx,
            )))
            .refine_style(&self.style)
            .test_support()
            .into_any_element()
    }
}
