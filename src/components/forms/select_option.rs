//! Shared `SelectOption<T>` descriptor and picker navigation/rendering helpers.

use gpui_kit::assets::IconName;
use gpui_kit::base::{FocusableExt, LogicalStyledExt};
use gpui_kit::component::Icon;
use gpui_kit::*;

use crate::components::shared::FocusRing;
use crate::palette::ThemePalette;
use crate::theme::ChronoTheme;

/// Shared option descriptor for [`crate::components::forms::Select`] and
/// [`crate::components::forms::Combobox`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectOption<T> {
    /// Option value emitted on selection.
    pub value: T,
    /// Primary display label.
    pub label: SharedString,
    /// Optional secondary description.
    pub description: Option<SharedString>,
    /// Whether this option is disabled and skipped by keyboard navigation.
    pub disabled: bool,
}

impl<T> SelectOption<T> {
    /// Creates a new enabled [`SelectOption`] with `value` and `label`.
    pub fn new(value: T, label: impl Into<SharedString>) -> Self {
        Self {
            value,
            label: label.into(),
            description: None,
            disabled: false,
        }
    }

    /// Sets an optional secondary description.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Disables this option.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

pub(super) fn step_enabled_index(
    disabled_flags: &[bool],
    current: Option<usize>,
    forward: bool,
) -> Option<usize> {
    let len = disabled_flags.len();
    if len == 0 {
        return None;
    }
    let start = match current {
        Some(i) if forward => (i + 1) % len,
        Some(i) => (i + len - 1) % len,
        None if forward => 0,
        None => len - 1,
    };
    (0..len).find_map(|offset| {
        let idx = if forward {
            (start + offset) % len
        } else {
            (start + len - offset) % len
        };
        (!disabled_flags[idx]).then_some(idx)
    })
}

pub(super) struct PickerTriggerProps {
    pub mono: SharedString,
    pub height: Pixels,
    pub open: bool,
    pub disabled: bool,
    pub invalid: bool,
    pub is_focused: bool,
    pub focus_ring_enabled: bool,
}

pub(super) fn render_picker_trigger(
    chrono: &ChronoTheme,
    props: PickerTriggerProps,
    body: AnyElement,
    trailing: Option<AnyElement>,
    cx: &App,
) -> Div {
    let PickerTriggerProps {
        mono,
        height,
        open,
        disabled,
        invalid,
        is_focused,
        focus_ring_enabled,
    } = props;
    let palette: &ThemePalette = &chrono.palette;
    let radius = chrono.tokens.radii.control;
    let h_pad = chrono.tokens.spacing.sm;
    let micro_size = chrono
        .typography
        .scale_token(chrono.tokens.typography.micro);
    let icon_size = chrono.typography.scale(px(12.0));
    let border_col = if disabled {
        palette.disabled_border
    } else if invalid {
        palette.danger
    } else if open {
        palette.accent
    } else {
        palette.chrome_border
    }
    .hsla();
    let bg = if disabled {
        palette.disabled_bg
    } else {
        palette.input_bg
    }
    .hsla();
    let fg = if disabled {
        palette.disabled_text
    } else {
        palette.chrome_text
    }
    .hsla();

    let mut trigger = div()
        .relative()
        .w_full()
        .min_h(height)
        .px(h_pad)
        .bg(bg)
        .border_1()
        .border_color(border_col)
        .rounded(radius)
        .flex_row_dir(cx)
        .items_center()
        .justify_between()
        .gap(chrono.tokens.spacing.xs)
        .font_family(mono)
        .text_size(micro_size)
        .text_color(fg)
        .child(div().flex_1().min_w_0().child(body));

    if let Some(extra) = trailing {
        trigger = trigger.child(extra);
    }

    trigger = trigger.child(
        Icon::new(if open {
            IconName::ChevronUp
        } else {
            IconName::ChevronDown
        })
        .size(icon_size)
        .flex_shrink_0()
        .text_color(if disabled {
            palette.disabled_text.hsla()
        } else {
            palette.chrome_muted.hsla()
        }),
    );

    if !disabled {
        trigger = trigger.child(
            FocusRing::outer_halo()
                .focused(is_focused)
                .focus_ring(focus_ring_enabled)
                .radius(radius),
        );
    }
    trigger
}
