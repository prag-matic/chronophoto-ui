//! Interactive action buttons and table-grid trigger primitives.

pub mod boxed_button;
pub mod cell_button;
pub mod link;
pub mod segment_item;
pub mod segmented_control;
pub mod toggle_button;

pub use boxed_button::*;
pub use cell_button::*;
pub use link::*;
pub use segment_item::*;
pub use segmented_control::*;
pub use toggle_button::*;

#[cfg(all(test, feature = "test-support"))]
mod link_tests;
#[cfg(all(test, feature = "test-support"))]
mod toggle_segmented_tests;

use crate::components::shared::{GridTone, RovingFocusItem};
use crate::palette::ThemePalette;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::collections::BTreeSet;
use std::rc::Rc;

pub(crate) fn toggle_colors(
    p: &ThemePalette,
    tone: GridTone,
    pressed: bool,
    disabled: bool,
) -> (Hsla, Hsla, Hsla, Hsla, Hsla, Hsla, Hsla) {
    if disabled {
        let (bg, fg, br) = (
            p.disabled_bg.hsla(),
            p.disabled_text.hsla(),
            p.disabled_border.hsla(),
        );
        return (bg, fg, br, bg, fg, br, bg);
    }
    let prim = usize::from(tone == GridTone::Primary);
    let act = [p.surface_selected, p.accent_active][prim].hsla();
    if pressed {
        let fg = [p.accent, p.accent_foreground][prim].hsla();
        let h_bg = [p.surface_selected, p.accent_hover][prim].hsla();
        return (
            act,
            fg,
            p.accent.hsla(),
            h_bg,
            fg,
            p.accent_hover.hsla(),
            act,
        );
    }
    (
        tone.rest_bg(p),
        tone.rest_fg(p),
        tone.border_color(p),
        tone.hover_bg(p),
        tone.hover_fg(p),
        p.accent.hsla(),
        act,
    )
}

pub(crate) fn segment_colors(
    p: &ThemePalette,
    tone: GridTone,
    disabled: bool,
) -> (Hsla, Hsla, Hsla, Hsla, Hsla, Hsla, Hsla) {
    let (border_col, rest_bg, rest_fg) = if disabled {
        (
            p.disabled_border.hsla(),
            p.disabled_bg.hsla(),
            p.disabled_text.hsla(),
        )
    } else {
        (tone.border_color(p), tone.rest_bg(p), tone.rest_fg(p))
    };
    (
        border_col,
        rest_bg,
        rest_fg,
        tone.hover_bg(p),
        tone.hover_fg(p),
        p.surface_selected.hsla(),
        p.accent.hsla(),
    )
}

pub(crate) fn segment_item_colors(
    p: &ThemePalette,
    disabled: bool,
    rest_bg: Hsla,
    rest_fg: Hsla,
    sel_bg: Hsla,
    sel_fg: Hsla,
    sel_t: f32,
) -> (Hsla, Hsla) {
    if disabled {
        (p.disabled_bg.hsla(), p.disabled_text.hsla())
    } else {
        (
            crate::motion::blend_hsla(rest_bg, sel_bg, sel_t),
            crate::motion::blend_hsla(rest_fg, sel_fg, sel_t),
        )
    }
}

pub(crate) fn toggled_attr(selected: bool) -> gpui_kit::accesskit::Toggled {
    if selected {
        gpui_kit::accesskit::Toggled::True
    } else {
        gpui_kit::accesskit::Toggled::False
    }
}

pub(crate) fn segment_active_bar(bar_w: f32, sel_fg: Hsla) -> Div {
    div()
        .absolute()
        .bottom_0()
        .left_0()
        .h(px(2.0))
        .w(relative(bar_w))
        .bg(sel_fg)
}

pub(crate) type SegmentSelectCb = Rc<dyn Fn(usize, &mut Window, &mut App)>;
pub(crate) type SegmentChangeCb = Rc<dyn Fn(&[usize], &mut Window, &mut App)>;

#[allow(clippy::too_many_arguments)]
pub(crate) fn wrap_roving_segment(
    roving_id: ElementId,
    focus_handle: &FocusHandle,
    item_disabled: bool,
    label: SharedString,
    inner: impl IntoElement,
    mode: segment_item::SegmentedSelectionMode,
    selected: BTreeSet<usize>,
    idx: usize,
    on_select: Option<SegmentSelectCb>,
    on_change: Option<SegmentChangeCb>,
) -> RovingFocusItem {
    RovingFocusItem::new(roving_id)
        .track_focus(focus_handle)
        .disabled(item_disabled)
        .typeahead_label(label)
        .h_full()
        .when(!item_disabled, |el| {
            el.on_click(move |_, window, cx| {
                if let Some(ref f) = on_select {
                    f(idx, window, cx);
                }
                if let Some(ref f) = on_change {
                    let list = segment_item::next_selection(mode, &selected, idx);
                    f(&list, window, cx);
                }
            })
        })
        .child(inner)
}
