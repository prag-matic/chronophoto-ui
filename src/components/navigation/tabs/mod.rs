//! Hybrid `Line` / `Segmented` [`Tabs`] strip with [`TabItem`], optional `Role::TabPanel`,
//! closable tabs, and `reduce_motion`-aware active bar transition.

mod builders;

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::base::{
    LayoutDirection, LogicalStyledExt, StyledExt as _, Tab as BaseTab, Tabs as BaseTabs,
    TestSupportExt as _, Transition, transition,
};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

pub use builders::{TabItem, TabsVariant};

use crate::components::shared::{ControlSize, FocusRing, resolve_focus_handle, resolve_mono_font};
use crate::theme::ChronoAppExt;

type TabChangeHandler<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;
type TabCloseHandler<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;
type TabToggleExpandHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type TabContentFn<T> = Box<dyn Fn(&T, &mut Window, &mut App) -> AnyElement>;

/// Hybrid `Line` / `Segmented` [`Tabs`] strip wrapping `gpui_base::{Tabs, Tab}` with
/// [`crate::components::shared::ControlSized`], single-row scroll or `.wrap(true)`, optional
/// `Role::TabPanel`, and `reduce_motion`-aware active bar `Transition`.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::components::navigation::{TabItem, Tabs, TabsVariant};
///
/// let tabs = Tabs::new("view-tabs")
///     .variant(TabsVariant::Line)
///     .selected("grid")
///     .item(TabItem::new("grid", "GRID"))
///     .item(TabItem::new("loupe", "LOUPE"));
/// let _ = tabs;
/// ```
#[derive(IntoElement)]
pub struct Tabs<T: Clone + PartialEq + 'static> {
    pub(super) id: ElementId,
    pub(super) style: StyleRefinement,
    pub(super) variant: TabsVariant,
    pub(super) control_size: ControlSize,
    pub(super) selected: Option<T>,
    pub(super) items: Vec<TabItem<T>>,
    pub(super) wrap: bool,
    pub(super) closable: bool,
    pub(super) expanded: bool,
    pub(super) on_change: Option<TabChangeHandler<T>>,
    pub(super) on_close: Option<TabCloseHandler<T>>,
    pub(super) on_toggle_expand: Option<TabToggleExpandHandler>,
    pub(super) content: Option<TabContentFn<T>>,
}

impl<T: Clone + PartialEq + 'static> RenderOnce for Tabs<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = chrono.palette;
        let sp_xs = chrono.tokens.spacing.xs;
        let mono = resolve_mono_font(cx);
        let height = self.control_size.scaled_height(chrono);
        let micro = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let icon_sz = chrono.typography.scale(px(12.0));
        let close_pad = chrono.typography.scale(px(2.0));
        let close_sz = chrono.typography.scale(px(10.0));
        let h_pad = chrono.tokens.spacing.md;
        let total = self.items.len();
        let rtl = LayoutDirection::global(cx).is_rtl();

        let is_plate = self.variant == TabsVariant::Plate;
        let is_segmented = self.variant == TabsVariant::Segmented;
        let is_line = self.variant == TabsVariant::Line;
        let soft_border = palette.chrome_border.hsla().opacity(0.65);

        let mut list = BaseTabs::new((self.id.clone(), "list"))
            .h(height)
            .flex_row_dir(cx)
            .items_center()
            .when(self.wrap, |el| el.flex_wrap().h_auto())
            .when(is_segmented, |el| {
                el.border_1()
                    .border_color(palette.chrome_border.hsla())
                    .bg(palette.chrome_bg.hsla())
            })
            .when(is_plate, |el| {
                el.w_full()
                    .bg(palette.chrome_elevated.hsla().opacity(0.5))
                    .when(self.expanded, |e| e.border_b_1().border_color(soft_border))
            })
            .when(is_line && self.expanded, |el| {
                el.border_b_1().border_color(palette.chrome_border.hsla())
            });

        for (idx, item) in self.items.into_iter().enumerate() {
            let is_sel = self.expanded && self.selected.as_ref() == Some(&item.value);
            let show_close = item.closable.unwrap_or(self.closable) && !item.disabled;
            let bar_w = transition(
                (self.id.clone(), format!("bar-{idx}")),
                if is_sel { 1.0_f32 } else { 0.0_f32 },
                Transition::new(Duration::from_millis(120)),
                window,
                cx,
            );
            let tab_id: ElementId = (self.id.clone(), format!("tab-{idx}")).into();
            let tab_focus = resolve_focus_handle(&tab_id, None, window, cx);
            let is_focused = !item.disabled && tab_focus.is_focused(window);
            let close_label: SharedString = format!("Close {}", item.label).into();
            let val_click = item.value.clone();
            let on_change = self.on_change.clone();
            let on_toggle_for_tab = self.on_toggle_expand.clone();
            let was_expanded = self.expanded;
            let val_close = item.value;
            let on_close = self.on_close.clone();

            let tab = BaseTab::new(tab_id)
                .track_focus(&tab_focus)
                .selected(is_sel)
                .disabled(item.disabled)
                .set_position(idx + 1, total)
                .relative()
                .h(height)
                .px(h_pad)
                .flex_row_dir(cx)
                .items_center()
                .gap(sp_xs)
                .font_family(mono.clone())
                .text_size(micro)
                .text_color(if item.disabled {
                    palette.disabled_text.hsla()
                } else if is_sel {
                    palette.chrome_text.hsla()
                } else {
                    palette.chrome_muted.hsla()
                })
                .when(is_segmented && idx > 0, |el| {
                    el.border_color(palette.chrome_border.hsla())
                        .when(rtl, |e| e.border_r_1())
                        .when(!rtl, |e| e.border_l_1())
                })
                .when(is_plate, |el| {
                    el.border_color(soft_border)
                        .when(rtl, |e| e.border_l_1())
                        .when(!rtl, |e| e.border_r_1())
                })
                .when((is_segmented || is_plate) && is_sel, |el| {
                    el.bg(palette.surface_selected.hsla())
                })
                .when(!item.disabled, |el| {
                    let (hover_bg, hover_fg) = if is_sel && (is_segmented || is_plate) {
                        (palette.surface_selected.hsla(), palette.chrome_text.hsla())
                    } else {
                        (palette.surface_hover.hsla(), palette.chrome_text.hsla())
                    };
                    el.cursor_pointer()
                        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                        .on_click(move |_, window, cx| {
                            if let Some(ref f) = on_change {
                                f(&val_click, window, cx);
                            }
                            if !was_expanded && let Some(ref toggle) = on_toggle_for_tab {
                                toggle(true, window, cx);
                            }
                        })
                })
                .when_some(item.icon, |el, icon| el.child(icon.size(icon_sz)))
                .child(div().truncate().child(item.label))
                .when(show_close, |el| {
                    el.child(
                        div()
                            .id((self.id.clone(), format!("close-{idx}")))
                            .role(Role::Button)
                            .aria_label(close_label)
                            .p(close_pad)
                            .cursor_pointer()
                            .hover(move |s| {
                                s.bg(palette.surface_hover.hsla())
                                    .text_color(palette.chrome_text.hsla())
                            })
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(move |_, window, cx| {
                                if let Some(ref f) = on_close {
                                    f(&val_close, window, cx);
                                }
                                cx.stop_propagation();
                            })
                            .child(Icon::new(IconName::Close).size(close_sz))
                            .test_support(),
                    )
                })
                .when((is_line || is_plate) && bar_w > 0.01, |el| {
                    el.child(
                        div()
                            .absolute()
                            .when(is_line, |d| d.bottom_0())
                            .when(is_plate, |d| d.top_0())
                            .left_0()
                            .right_0()
                            .h(px(2.0))
                            .opacity(bar_w.clamp(0.0, 1.0))
                            .bg(palette.accent.hsla()),
                    )
                })
                .when(!item.disabled, |el| {
                    el.child(FocusRing::rail().focused(is_focused))
                });

            list = list.child(tab);
        }

        let strip = if self.wrap {
            div().w_full().child(list).into_any_element()
        } else {
            div()
                .id((self.id.clone(), "strip"))
                .w_full()
                .overflow_x_scroll()
                .child(list)
                .into_any_element()
        };

        let header = if let Some(on_toggle) = self.on_toggle_expand {
            div()
                .w_full()
                .flex_row_dir(cx)
                .items_stretch()
                .child(div().flex_1().min_w_0().child(strip))
                .child(builders::render_collapse_toggle(
                    &self.id,
                    self.expanded,
                    is_plate,
                    is_line,
                    height,
                    icon_sz,
                    soft_border,
                    rtl,
                    on_toggle,
                    cx,
                ))
                .into_any_element()
        } else {
            strip
        };

        let panel = self
            .expanded
            .then(|| {
                self.selected.as_ref().and_then(|sel| {
                    self.content.as_ref().map(|render| {
                        div()
                            .id((self.id.clone(), "panel"))
                            .role(Role::TabPanel)
                            .w_full()
                            .child(render(sel, window, cx))
                            .test_support()
                    })
                })
            })
            .flatten();

        div()
            .id(self.id)
            .w_full()
            .flex()
            .flex_col()
            .child(header)
            .children(panel)
            .refine_style(&self.style)
    }
}
