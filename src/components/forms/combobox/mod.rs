//! Filterable single/multi-selection `Combobox<T>` with embedded `InputState` search.

mod builders;
mod state;

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{Combobox as BaseCombobox, Popup, Presence, StyledExt as _, Transition};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

pub use state::ComboboxState;

use super::input_box::GridInputBox;
use super::select_option::{PickerTriggerProps, SelectOption, render_picker_trigger};
use crate::a11y::A11yExt as _;
use crate::components::indicators::GridBadge;
use crate::components::navigation::{GridCheckOptionRow, GridDropdownSurface};
use crate::components::shared::{
    BadgeTone, ControlSize, ControlSized, LayerPriority, resolve_mono_font,
};
use crate::theme::ChronoAppExt;

/// Callback invoked when [`Combobox`] selection changes.
pub type ComboboxChangeHandler<T> = Rc<dyn Fn(&[T], &mut Window, &mut App)>;
/// Custom filter predicate `(option, query) -> bool`.
pub type ComboboxFilter<T> = Rc<dyn Fn(&SelectOption<T>, &str) -> bool>;

/// Filterable single/multi-selection picker (`Combobox<T>`) backed by [`ComboboxState<T>`],
/// embedded `InputState` search, `GridDropdownSurface`, `GridCheckOptionRow`, `Presence`, and
/// `previous_focus` restoration.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::forms::{Combobox, ComboboxState, SelectOption};
///
/// # fn example(state: &Entity<ComboboxState<&'static str>>) {
/// let combo = Combobox::new(state)
///     .multiple(true)
///     .option(SelectOption::new("raw", "RAW"))
///     .option(SelectOption::new("jpg", "JPEG"));
/// let _ = combo;
/// # }
/// ```
#[derive(IntoElement)]
pub struct Combobox<T: Clone + PartialEq + 'static> {
    pub(super) id: Option<ElementId>,
    pub(super) style: StyleRefinement,
    pub(super) control_size: ControlSize,
    pub(super) state: Entity<ComboboxState<T>>,
    pub(super) options: Vec<SelectOption<T>>,
    pub(super) multiple: bool,
    pub(super) filter: Option<ComboboxFilter<T>>,
    pub(super) placeholder: SharedString,
    pub(super) empty_label: SharedString,
    pub(super) disabled: bool,
    pub(super) invalid: bool,
    pub(super) focus_ring_enabled: bool,
    pub(super) accessibility_label: Option<SharedString>,
    pub(super) aria_description: Option<SharedString>,
    pub(super) on_change: Option<ComboboxChangeHandler<T>>,
}

impl<T: Clone + PartialEq + 'static> RenderOnce for Combobox<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self
            .id
            .unwrap_or_else(|| ("combobox", self.state.entity_id().as_u64()).into());
        let (open, selected, highlighted, trigger_focus, search, query) = {
            let s = self.state.read(cx);
            (
                s.open && !self.disabled,
                s.selected.clone(),
                s.highlighted,
                s.trigger_focus.clone(),
                s.search.clone(),
                s.search.read(cx).value(),
            )
        };
        let search_focus = search.read(cx).focus_handle(cx);
        let is_focused = !self.disabled
            && (trigger_focus.is_focused(window) || (open && search_focus.is_focused(window)));

        let sample = Presence::new((id.clone(), "presence"), open)
            .transition(Transition::new(Duration::from_millis(if open {
                120
            } else {
                100
            })))
            .sample(window, cx);

        let q_lower = query.to_lowercase();
        let filtered: Vec<SelectOption<T>> = self
            .options
            .iter()
            .filter(|opt| {
                if let Some(ref f) = self.filter {
                    f(opt, query.as_ref())
                } else if q_lower.is_empty() {
                    true
                } else {
                    opt.label.to_lowercase().contains(&q_lower)
                }
            })
            .cloned()
            .collect();

        let mono = resolve_mono_font(cx);
        let chrono = cx.chrono();
        let palette = chrono.palette;
        let height = self.control_size.scaled_height(chrono);
        let max_menu_h = chrono.typography.scale(px(240.0));
        let summary: SharedString = if selected.is_empty() {
            self.placeholder
        } else if self.multiple {
            format!("{} selected", selected.len()).into()
        } else {
            self.options
                .iter()
                .find(|o| selected.first() == Some(&o.value))
                .map_or_else(|| self.placeholder.clone(), |o| o.label.clone())
        };
        let badge = (self.multiple && !selected.is_empty()).then(|| {
            GridBadge::new(selected.len().to_string())
                .tone(BadgeTone::Accent)
                .into_any_element()
        });

        let trigger = render_picker_trigger(
            chrono,
            PickerTriggerProps {
                mono: mono.clone(),
                height,
                open,
                disabled: self.disabled,
                invalid: self.invalid,
                is_focused,
                focus_ring_enabled: self.focus_ring_enabled,
            },
            div()
                .truncate()
                .when(selected.is_empty(), |el| {
                    el.text_color(palette.chrome_muted.hsla())
                })
                .child(summary)
                .into_any_element(),
            badge,
            cx,
        );

        let disabled_flags: Vec<bool> = filtered.iter().map(|o| o.disabled).collect();
        let values: Vec<T> = filtered.iter().map(|o| o.value.clone()).collect();

        let popup_content = sample.should_render().then(|| {
            let mut list = div()
                .id((id.clone(), "list"))
                .max_h(max_menu_h)
                .overflow_y_scroll()
                .w_full();
            if filtered.is_empty() {
                list = list.child(
                    div()
                        .p(chrono.tokens.spacing.md)
                        .font_family(mono)
                        .text_size(
                            chrono
                                .typography
                                .scale_token(chrono.tokens.typography.micro),
                        )
                        .text_color(palette.chrome_muted.hsla())
                        .child(self.empty_label),
                );
            } else {
                for (idx, opt) in filtered.into_iter().enumerate() {
                    let opt_id: ElementId = (id.clone(), format!("opt-{idx}")).into();
                    let is_sel = selected.contains(&opt.value);
                    let is_hi = highlighted == Some(idx);
                    let has_match = !q_lower.is_empty();
                    let val = opt.value;
                    let st = self.state.clone();
                    let cb = self.on_change.clone();
                    let mult = self.multiple;
                    list = list.child(
                        div()
                            .id((id.clone(), format!("opt-wrap-{idx}")))
                            .when(is_hi, |el| el.aria_active_descendant())
                            .child(
                                GridCheckOptionRow::new(opt_id, opt.label)
                                    .selected(is_sel)
                                    .disabled(opt.disabled)
                                    .when(is_hi && !is_sel, |el| {
                                        el.bg(palette.surface_hover.hsla())
                                    })
                                    .when(has_match, |el| {
                                        el.trailing(GridBadge::new("MATCH").tone(BadgeTone::Accent))
                                    })
                                    .on_click(move |_, window, cx| {
                                        let next = st.update(cx, |s, cx| {
                                            s.toggle(val.clone(), mult, cx);
                                            if !mult {
                                                s.set_open(false, window, cx);
                                            }
                                            s.selected.clone()
                                        });
                                        if let Some(ref f) = cb {
                                            f(&next, window, cx);
                                        }
                                    }),
                            ),
                    );
                }
            }

            let surface = GridDropdownSurface::new((id.clone(), "surface"))
                .min_w(chrono.typography.scale(px(220.0)))
                .flex()
                .flex_col()
                .child(
                    div()
                        .p(chrono.tokens.spacing.xs)
                        .border_b_1()
                        .border_color(palette.chrome_border.hsla())
                        .child(GridInputBox::new(&search).sm()),
                )
                .child(list);

            let st_key = self.state.clone();
            let cb_key = self.on_change.clone();
            let mult = self.multiple;
            let flags = disabled_flags;
            let vals = values;
            deferred(
                div()
                    .id((id.clone(), "popup-box"))
                    .opacity(sample.progress.clamp(0.0, 1.0))
                    .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                        if builders::handle_combobox_key(
                            &st_key,
                            ev,
                            (&flags, &vals),
                            mult,
                            cb_key.as_ref(),
                            window,
                            cx,
                        ) {
                            cx.stop_propagation();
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
            .when_some(self.accessibility_label, |el, l| el.aria_label(l))
            .when_some(self.aria_description, |el, d| el.aria_description(d))
            .a11y_disabled(self.disabled);
        let popup = Popup::new((id.clone(), "popup"), trigger)
            .anchor(Anchor::BottomLeft)
            .when_some(popup_content, |p, content| p.content(content));

        BaseCombobox::new(id)
            .open(open)
            .disabled(self.disabled)
            .focus_handle(&trigger_focus)
            .content_focus_handle(&search_focus)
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
