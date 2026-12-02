//! Single-selection `Select<T>` picker with typeahead jump, `.clearable()`, and `Presence`.

mod builders;
mod state;

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::base::{Popup, Presence, Select as BaseSelect, StyledExt as _, Transition};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

pub use state::SelectState;

use super::select_option::{
    PickerTriggerProps, SelectOption, render_picker_trigger, step_enabled_index,
};
use crate::a11y::A11yExt as _;
use crate::components::navigation::{GridCheckOptionRow, GridDropdownSurface};
use crate::components::shared::{ControlSize, LayerPriority, resolve_mono_font};
use crate::theme::ChronoAppExt;

/// Callback invoked when [`Select`] changes its selected value.
pub type SelectChangeHandler<T> = Rc<dyn Fn(Option<T>, &mut Window, &mut App)>;

/// Single-selection dropdown picker (`Select<T>`) backed by [`SelectState<T>`],
/// `GridDropdownSurface`, `GridCheckOptionRow`, `Presence`, typeahead jump, and `.clearable()`.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::forms::{Select, SelectOption, SelectState};
///
/// # fn example(state: &Entity<SelectState<&'static str>>) {
/// let picker = Select::new(state)
///     .option(SelectOption::new("dark", "Dark"))
///     .option(SelectOption::new("light", "Light"))
///     .clearable(true);
/// let _ = picker;
/// # }
/// ```
#[derive(IntoElement)]
pub struct Select<T: Clone + PartialEq + 'static> {
    pub(super) id: Option<ElementId>,
    pub(super) style: StyleRefinement,
    pub(super) control_size: ControlSize,
    pub(super) state: Entity<SelectState<T>>,
    pub(super) options: Vec<SelectOption<T>>,
    pub(super) placeholder: SharedString,
    pub(super) clearable: bool,
    pub(super) disabled: bool,
    pub(super) invalid: bool,
    pub(super) focus_ring_enabled: bool,
    pub(super) accessibility_label: Option<SharedString>,
    pub(super) aria_description: Option<SharedString>,
    pub(super) on_change: Option<SelectChangeHandler<T>>,
}

impl<T: Clone + PartialEq + 'static> RenderOnce for Select<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self
            .id
            .unwrap_or_else(|| ("select", self.state.entity_id().as_u64()).into());
        let (open, selected, highlighted, trigger_focus, content_focus) = {
            let s = self.state.read(cx);
            (
                s.open && !self.disabled,
                s.selected.clone(),
                s.highlighted,
                s.trigger_focus.clone(),
                s.content_focus.clone(),
            )
        };
        let is_focused = !self.disabled
            && (trigger_focus.is_focused(window) || (open && content_focus.is_focused(window)));

        let sample = Presence::new((id.clone(), "presence"), open)
            .transition(Transition::new(Duration::from_millis(if open {
                120
            } else {
                100
            })))
            .sample(window, cx);

        let selected_label = selected
            .as_ref()
            .and_then(|v| self.options.iter().find(|o| &o.value == v))
            .map(|o| o.label.clone());
        let display = selected_label.clone().unwrap_or(self.placeholder);
        let mono = resolve_mono_font(cx);
        let chrono = cx.chrono();
        let palette = chrono.palette;
        let height = self.control_size.scaled_height(chrono);
        let icon_size = chrono.typography.scale(px(12.0));
        let max_menu_h = chrono.typography.scale(px(240.0));

        let clear_btn = (self.clearable && selected.is_some() && !self.disabled).then(|| {
            let st = self.state.clone();
            let cb = self.on_change.clone();
            div()
                .id((id.clone(), "clear"))
                .cursor_pointer()
                .flex_shrink_0()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(move |_, window, cx| {
                    st.update(cx, |s, cx| s.set_selected(None, cx));
                    if let Some(ref f) = cb {
                        f(None, window, cx);
                    }
                    cx.stop_propagation();
                })
                .child(
                    Icon::new(IconName::X)
                        .size(icon_size)
                        .text_color(palette.chrome_muted.hsla()),
                )
                .into_any_element()
        });

        let trigger = render_picker_trigger(
            chrono,
            PickerTriggerProps {
                mono,
                height,
                open,
                disabled: self.disabled,
                invalid: self.invalid,
                is_focused,
                focus_ring_enabled: self.focus_ring_enabled,
            },
            div()
                .truncate()
                .when(selected_label.is_none(), |el| {
                    el.text_color(palette.chrome_muted.hsla())
                })
                .child(display)
                .into_any_element(),
            clear_btn,
            cx,
        );

        let disabled_flags: Vec<bool> = self.options.iter().map(|o| o.disabled).collect();
        let labels: Vec<SharedString> = self.options.iter().map(|o| o.label.clone()).collect();
        let values: Vec<T> = self.options.iter().map(|o| o.value.clone()).collect();

        let popup_content = sample.should_render().then(|| {
            let mut list = div()
                .id((id.clone(), "list"))
                .max_h(max_menu_h)
                .overflow_y_scroll()
                .w_full();
            for (idx, opt) in self.options.into_iter().enumerate() {
                let opt_id: ElementId = (id.clone(), format!("opt-{idx}")).into();
                let is_sel = selected.as_ref() == Some(&opt.value);
                let is_hi = highlighted == Some(idx);
                let val = opt.value;
                let st = self.state.clone();
                let cb = self.on_change.clone();
                list = list.child(
                    div()
                        .id((id.clone(), format!("opt-wrap-{idx}")))
                        .when(is_hi, |el| el.aria_active_descendant())
                        .child(
                            GridCheckOptionRow::new(opt_id, opt.label)
                                .selected(is_sel)
                                .disabled(opt.disabled)
                                .when(is_hi && !is_sel, |el| el.bg(palette.surface_hover.hsla()))
                                .on_click(move |_, window, cx| {
                                    st.update(cx, |s, cx| {
                                        s.set_selected(Some(val.clone()), cx);
                                        s.set_open(false, window, cx);
                                    });
                                    if let Some(ref f) = cb {
                                        f(Some(val.clone()), window, cx);
                                    }
                                }),
                        ),
                );
            }
            let surface = GridDropdownSurface::new((id.clone(), "surface"))
                .min_w(chrono.typography.scale(px(180.0)))
                .child(list);

            let st_key = self.state.clone();
            let cb_key = self.on_change.clone();
            let flags = disabled_flags;
            let vals = values;
            let lbls = labels;
            deferred(
                div()
                    .id((id.clone(), "popup-box"))
                    .track_focus(&content_focus)
                    .opacity(sample.progress.clamp(0.0, 1.0))
                    .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                        let key = ev.keystroke.key.as_str();
                        match key {
                            "down" | "up" => {
                                let forward = key == "down";
                                st_key.update(cx, |s, cx| {
                                    s.highlighted =
                                        step_enabled_index(&flags, s.highlighted, forward);
                                    cx.notify();
                                });
                                cx.stop_propagation();
                            }
                            "enter" => {
                                let idx = st_key.read(cx).highlighted;
                                if let Some(i) = idx.filter(|&i| !flags[i]) {
                                    let v = vals[i].clone();
                                    st_key.update(cx, |s, cx| {
                                        s.set_selected(Some(v.clone()), cx);
                                        s.set_open(false, window, cx);
                                    });
                                    if let Some(ref f) = cb_key {
                                        f(Some(v), window, cx);
                                    }
                                    cx.stop_propagation();
                                }
                            }
                            _ if key.chars().count() == 1 && !ev.keystroke.modifiers.modified() => {
                                st_key.update(cx, |s, cx| {
                                    let expired = s.typeahead_at.is_none_or(|t| {
                                        t.elapsed() > std::time::Duration::from_millis(500)
                                    });
                                    if expired {
                                        s.typeahead.clear();
                                    }
                                    s.typeahead.push_str(&key.to_lowercase());
                                    s.typeahead_at = Some(std::time::Instant::now());
                                    if let Some(idx) = lbls.iter().enumerate().find_map(|(i, l)| {
                                        (!flags[i] && l.to_lowercase().starts_with(&s.typeahead))
                                            .then_some(i)
                                    }) {
                                        s.highlighted = Some(idx);
                                        cx.notify();
                                    }
                                });
                            }
                            _ => {}
                        }
                    })
                    .child(surface),
            )
            .with_priority(LayerPriority::POPUP)
        });

        let st_open = self.state.clone();
        let st_click = self.state.clone();
        let st_dismiss = self.state;
        let hover_bg = palette.surface_hover.hsla();
        let hover_border = if self.invalid {
            palette.danger
        } else {
            palette.accent
        }
        .hsla();
        let trigger = trigger
            .id((id.clone(), "trigger"))
            .when(!self.disabled, |el| {
                el.cursor_pointer()
                    .hover(move |s| s.bg(hover_bg).border_color(hover_border))
                    .on_click(move |_, window, cx| {
                        st_click.update(cx, |s, cx| s.set_open(!open, window, cx));
                        cx.stop_propagation();
                    })
            })
            .when_some(self.aria_description, |el, d| el.aria_description(d))
            .a11y_disabled(self.disabled);
        let popup = Popup::new((id.clone(), "popup"), trigger)
            .anchor(Anchor::BottomLeft)
            .when_some(popup_content, |p, content| p.content(content));

        BaseSelect::new(id)
            .open(open)
            .disabled(self.disabled)
            .focus_handle(&trigger_focus)
            .content_focus_handle(&content_focus)
            .when_some(self.accessibility_label, |el, l| el.accessibility_label(l))
            .when_some(selected_label, |el, v| el.accessibility_value(v))
            .on_open_change(move |next, window, cx| {
                st_open.update(cx, |s, cx| s.set_open(next, window, cx));
            })
            .on_dismiss(move |window, cx| {
                st_dismiss.update(cx, |s, cx| s.set_open(false, window, cx));
            })
            .w_full()
            .child(popup)
            .refine_style(&self.style)
    }
}
