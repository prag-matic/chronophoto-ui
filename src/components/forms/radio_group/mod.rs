//! `0px` radio group and radio option controls with 4-arrow RTL roving focus.

mod builders;
mod option;

use std::rc::Rc;

use gpui_kit::accesskit::Orientation;
use gpui_kit::base::{
    Disableable, FocusableExt, LogicalStyledExt, StyledExt as _, TestSupportExt as _,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use self::option::RadioOptionItem;
use crate::a11y::A11yExt as _;
use crate::components::shared::{RovingAxis, RovingFocusGroup, resolve_mono_font};
use crate::theme::ChronoAppExt;

/// Callback invoked when the selected value in a [`RadioGroup`] changes.
pub type RadioChangeHandler<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;

/// Single option descriptor inside a [`RadioGroup`].
#[derive(Clone)]
pub struct RadioOption<T> {
    /// Value emitted when this option is selected.
    pub value: T,
    /// Visible option label.
    pub label: SharedString,
    /// Optional muted helper description below the label.
    pub description: Option<SharedString>,
    /// Whether this individual option is disabled.
    pub disabled: bool,
}

/// `0px` radio group (`Role::RadioGroup`, `aria_orientation`) wrapping [`RovingFocusGroup`]
/// with 4-arrow RTL navigation, disabled skipping, wrapping, and selection-follows-focus.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::gpui_kit::Axis;
/// use chronophoto_ui::components::forms::{RadioGroup, RadioOption};
///
/// let group = RadioGroup::new("density")
///     .axis(Axis::Horizontal)
///     .value("md")
///     .option(RadioOption::new("sm", "Compact"))
///     .option(RadioOption::new("md", "Default"));
/// let _ = group;
/// ```
#[derive(IntoElement)]
pub struct RadioGroup<T: Clone + PartialEq + 'static> {
    pub(super) id: ElementId,
    pub(super) style: StyleRefinement,
    pub(super) axis: Axis,
    pub(super) selected: Option<T>,
    pub(super) options: Vec<RadioOption<T>>,
    pub(super) disabled: bool,
    pub(super) wrap: bool,
    pub(super) focus_ring_enabled: bool,
    pub(super) accessibility_label: Option<SharedString>,
    pub(super) on_change: Option<RadioChangeHandler<T>>,
}

impl<T: Clone + PartialEq + 'static> Styled for RadioGroup<T> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl<T: Clone + PartialEq + 'static> Disableable for RadioGroup<T> {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl<T: Clone + PartialEq + 'static> FocusableExt for RadioGroup<T> {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl<T: Clone + PartialEq + 'static> RenderOnce for RadioGroup<T> {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (palette, body_size, micro_size, well_size, pip_size, gap_xs, gap_sm, gap_md) = {
            let chrono = cx.chrono();
            (
                chrono.palette,
                chrono.typography.scale_token(chrono.tokens.typography.body),
                chrono
                    .typography
                    .scale_token(chrono.tokens.typography.micro),
                chrono.typography.scale(px(16.0)),
                chrono.typography.scale(px(6.0)),
                chrono.tokens.spacing.xs,
                chrono.tokens.spacing.sm,
                chrono.tokens.spacing.md,
            )
        };
        let mono = resolve_mono_font(cx);
        let active_idx = self
            .selected
            .as_ref()
            .and_then(|sel| self.options.iter().position(|o| &o.value == sel));
        let total_len = self.options.len();
        let values: Vec<T> = self.options.iter().map(|o| o.value.clone()).collect();
        let on_change = self.on_change;
        let roving_id: ElementId = (self.id.clone(), "roving").into();
        let orientation = match self.axis {
            Axis::Vertical => Orientation::Vertical,
            Axis::Horizontal => Orientation::Horizontal,
        };

        let mut roving = RovingFocusGroup::new(roving_id)
            .axis(RovingAxis::Grid { columns: 1 })
            .wrap(self.wrap)
            .active_index(active_idx)
            .when_some(on_change.clone(), |group, cb| {
                let vals = values.clone();
                group.on_focus_change(move |idx, window, cx| {
                    if let Some(val) = vals.get(idx) {
                        cb(val.clone(), window, cx);
                    }
                })
            });
        roving = match self.axis {
            Axis::Vertical => roving.w_full().flex().flex_col().gap(gap_xs),
            Axis::Horizontal => roving.w_full().flex_row_dir(cx).flex_wrap().gap(gap_md),
        };

        for (idx, opt) in self.options.into_iter().enumerate() {
            let opt_id: ElementId = (self.id.clone(), format!("opt-{idx}")).into();
            let opt_disabled = self.disabled || opt.disabled;
            let is_selected = self.selected.as_ref() == Some(&opt.value);
            let opt_val = opt.value;
            let opt_cb = on_change.clone();
            roving = roving.child(RadioOptionItem {
                id: opt_id,
                label: opt.label,
                description: opt.description,
                disabled: opt_disabled,
                selected: is_selected,
                focus_ring_enabled: self.focus_ring_enabled,
                position: idx + 1,
                set_size: total_len,
                palette,
                mono: mono.clone(),
                body_size,
                micro_size,
                well_size,
                pip_size,
                gap_sm,
                on_select: opt_cb.map(|cb| {
                    Rc::new(move |window: &mut Window, cx: &mut App| {
                        cb(opt_val.clone(), window, cx);
                    }) as Rc<dyn Fn(&mut Window, &mut App)>
                }),
            });
        }

        div()
            .id(self.id)
            .role(Role::RadioGroup)
            .aria_orientation(orientation)
            .when_some(self.accessibility_label, |el, l| el.aria_label(l))
            .w_full()
            .child(roving)
            .refine_style(&self.style)
            .a11y_disabled(self.disabled)
            .test_support()
    }
}
