//! Virtualized [`Tree`] wrapping `gpui_base::Tree` with `ControlSized` uniform rows,
//! `ui_scale`-scaled `16px` logical indentation, `.indent_guides(bool)`, RTL chevrons,
//! `GridSelectionBar` + Rail `FocusRing`, and context-menu integration.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::{
    LayoutDirection, LogicalStyledExt, ScrollbarMode, StyledExt as _, Tree as BaseTree,
};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

pub use gpui_kit::base::{TreeEntry, TreeEntryState, TreeEvent, TreeItem, TreeState};

use crate::a11y::A11yExt as _;
use crate::components::indicators::GridSelectionBar;
use crate::components::layout::EmptyState;
use crate::components::shared::{
    ControlSize, ControlSized, FocusRing, chrono_scrollbar, resolve_focus_handle, resolve_mono_font,
};
use crate::theme::ChronoAppExt;

type ContextMenuHandler = Rc<dyn Fn(usize, &TreeEntry, &MouseDownEvent, &mut Window, &mut App)>;

/// Virtualized tree view wrapping `gpui_base::Tree` with `ControlSized` row heights,
/// `0px` `Scrollbar`, `ui_scale`-scaled `16px` logical indentation, `.indent_guides(bool)`,
/// RTL folder chevrons, `GridSelectionBar`, Rail `FocusRing`, and [`EmptyState`] fallback.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::data::{Tree, TreeState};
///
/// # fn example(cx: &mut App, state: Entity<TreeState>) {
/// let tree = Tree::new(&state)
///     .id("catalog-tree")
///     .indent_guides(true)
///     .control_size(ControlSize::Sm);
/// let _ = tree;
/// # }
/// ```
#[derive(IntoElement)]
pub struct Tree {
    id: ElementId,
    style: StyleRefinement,
    state: Entity<TreeState>,
    control_size: ControlSize,
    indent_guides: bool,
    scrollbar_mode: ScrollbarMode,
    empty_title: SharedString,
    on_context_menu: Option<ContextMenuHandler>,
}

impl Tree {
    /// Creates a new [`Tree`] bound to `state`.
    pub fn new(state: &Entity<TreeState>) -> Self {
        Self {
            id: ("tree", state.entity_id().as_u64()).into(),
            style: StyleRefinement::default(),
            state: state.clone(),
            control_size: ControlSize::Md,
            indent_guides: false,
            scrollbar_mode: ScrollbarMode::Scrolling,
            empty_title: "NO ENTRIES".into(),
            on_context_menu: None,
        }
    }

    /// Overrides the element ID.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Toggles `1px` vertical indentation guides per nesting level.
    pub fn indent_guides(mut self, guides: bool) -> Self {
        self.indent_guides = guides;
        self
    }

    /// Sets the `0px` scrollbar visibility mode.
    pub fn scrollbar_mode(mut self, mode: ScrollbarMode) -> Self {
        self.scrollbar_mode = mode;
        self
    }

    /// Sets the [`EmptyState`] title shown when `entries` is empty.
    pub fn empty_title(mut self, title: impl Into<SharedString>) -> Self {
        self.empty_title = title.into();
        self
    }

    /// Registers a right-click context-menu handler `(index, entry, event, window, cx)`.
    pub fn on_context_menu(
        mut self,
        handler: impl Fn(usize, &TreeEntry, &MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_context_menu = Some(Rc::new(handler));
        self
    }
}

impl Styled for Tree {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ControlSized for Tree {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

impl RenderOnce for Tree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let outer_focus = resolve_focus_handle(&self.id, None, window, cx);
        let (is_empty, scroll_handle, tree_focused) = {
            let s = self.state.read(cx);
            (
                s.entry(0).is_none(),
                s.scroll_handle().clone(),
                outer_focus.contains_focused(window, cx),
            )
        };
        if is_empty {
            return EmptyState::new((self.id, "empty"), self.empty_title)
                .refine_style(&self.style)
                .into_any_element();
        }

        let chrono = cx.chrono();
        let palette = chrono.palette;
        let sp_sm = chrono.tokens.spacing.sm;
        let sp_xs = chrono.tokens.spacing.xs;
        let mono = resolve_mono_font(cx);
        let row_h = self.control_size.scaled_height(chrono);
        let micro = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let indent_px = chrono.typography.scale(px(16.0));
        let icon_sz = chrono.typography.scale(px(12.0));
        let rtl = LayoutDirection::global(cx).is_rtl();
        let guides = self.indent_guides;
        let ctx_cb = self.on_context_menu;
        let tree_id = self.id.clone();

        let mut list_style = StyleRefinement::default();
        list_style.size.width = Some(relative(1.0).into());
        list_style.size.height = Some(relative(1.0).into());

        let tree = BaseTree::new(&self.state)
            .size_full()
            .list_style(list_style)
            .item(move |ix, entry, entry_state, _window, cx| {
                let depth = entry.depth();
                let is_sel = entry_state.is_selected();
                let is_dis = entry.is_disabled();
                let is_rclick = entry_state.is_right_clicked();
                let is_folder = entry.is_folder();
                let is_exp = entry.is_expanded();
                let chevron = if is_exp {
                    IconName::ChevronDown
                } else if rtl {
                    IconName::ChevronLeft
                } else {
                    IconName::ChevronRight
                };
                let entry_cl = entry.clone();
                let cb = ctx_cb.clone();

                let mut row = div()
                    .id((tree_id.clone(), format!("row-{ix}")))
                    .relative()
                    .w_full()
                    .h(row_h)
                    .px(sp_sm)
                    .flex_row_dir(cx)
                    .items_center()
                    .gap(sp_xs)
                    .font_family(mono.clone())
                    .text_size(micro)
                    .bg(if is_sel {
                        palette.surface_selected.hsla()
                    } else {
                        gpui_kit::transparent_black()
                    })
                    .text_color(if is_dis {
                        palette.disabled_text.hsla()
                    } else if is_sel {
                        palette.chrome_text.hsla()
                    } else {
                        palette.chrome_muted.hsla()
                    })
                    .when(is_rclick, |el| {
                        el.border_1().border_color(palette.accent.hsla())
                    })
                    .when(!is_dis, |el| {
                        el.when_some(cb, |e, f| {
                            e.on_mouse_down(MouseButton::Right, move |ev, window, cx| {
                                f(ix, &entry_cl, ev, window, cx);
                            })
                        })
                    })
                    .child(GridSelectionBar::new(is_sel))
                    .child(FocusRing::rail().focused(tree_focused && is_sel));

                for _ in 0..depth {
                    row = row.child(div().w(indent_px).h_full().flex_shrink_0().when(
                        guides,
                        |el| {
                            el.border_color(palette.chrome_border.hsla())
                                .when(rtl, |e| e.border_r_1())
                                .when(!rtl, |e| e.border_l_1())
                        },
                    ));
                }

                if is_folder {
                    row = row.child(Icon::new(chevron).size(icon_sz));
                } else {
                    row = row.child(div().w(icon_sz).flex_shrink_0());
                }

                row.child(div().min_w_0().truncate().child(entry.item().label.clone()))
                    .a11y_disabled(is_dis)
                    .test_support()
                    .into_any_element()
            });

        div()
            .id(self.id)
            .track_focus(&outer_focus)
            .relative()
            .size_full()
            .child(tree)
            .child(div().absolute().inset_0().child(chrono_scrollbar(
                &scroll_handle,
                Axis::Vertical,
                self.scrollbar_mode,
                cx,
            )))
            .refine_style(&self.style)
            .test_support()
            .into_any_element()
    }
}
