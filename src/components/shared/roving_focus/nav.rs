use std::time::{Duration, Instant};

use gpui_kit::base::LayoutDirection;
use gpui_kit::{App, KeyDownEvent, Window};

use super::{FocusChangeHandler, RovingAxis, RovingEntry, RovingGroupState, RovingRegistry};

pub(super) fn sync_tab_stops(registry: &RovingRegistry, window: &mut Window, cx: &mut App) {
    let mut state = registry.borrow_mut();
    let len = state.entries.len();

    let focused_idx = state
        .entries
        .iter()
        .position(|e| !e.disabled && e.focus_handle.is_focused(window));
    if let Some(idx) = focused_idx {
        state.last_focused_index = Some(idx);
    }

    let stop_idx = focused_idx
        .or_else(|| {
            state
                .last_focused_index
                .filter(|&i| i < len && !state.entries[i].disabled)
        })
        .or_else(|| {
            state
                .pending_active_index
                .filter(|&i| i < len && !state.entries[i].disabled)
        })
        .or_else(|| (0..len).find(|&i| !state.entries[i].disabled));

    state.tab_stop_index = stop_idx;
    let mut changed = false;
    for (idx, entry) in state.entries.iter().enumerate() {
        let is_stop = stop_idx == Some(idx);
        if let Some(ref entity) = entry.focus_state {
            entity.update(cx, |handle, _| {
                if handle.tab_stop != is_stop {
                    *handle = handle.clone().tab_stop(is_stop);
                    changed = true;
                }
            });
        }
        if entry.rendered_tab_stop != is_stop {
            changed = true;
        }
    }
    if changed {
        window.refresh();
    }
}

#[derive(Clone, Copy)]
enum NavStep {
    Next,
    Previous,
    ColNext(usize),
    ColPrev(usize),
    First,
    Last,
}

#[derive(Clone, Copy)]
pub(super) struct RovingConfig {
    pub(super) axis: RovingAxis,
    pub(super) wrap: bool,
    pub(super) typeahead: bool,
}

pub(super) fn handle_key_down(
    config: RovingConfig,
    registry: &RovingRegistry,
    on_focus_change: Option<&FocusChangeHandler>,
    ev: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let modifiers = &ev.keystroke.modifiers;
    let key = ev.keystroke.key.as_str();
    if matches!(key, "enter" | "space" | "tab") {
        return;
    }

    let rtl = LayoutDirection::global(cx).is_rtl();
    let nav_step = if modifiers.modified() {
        None
    } else {
        match (config.axis, key) {
            (RovingAxis::Vertical, "up") => Some(NavStep::Previous),
            (RovingAxis::Vertical, "down") => Some(NavStep::Next),
            (RovingAxis::Horizontal, "left") | (RovingAxis::Grid { .. }, "left") => Some(if rtl {
                NavStep::Next
            } else {
                NavStep::Previous
            }),
            (RovingAxis::Horizontal, "right") | (RovingAxis::Grid { .. }, "right") => {
                Some(if rtl {
                    NavStep::Previous
                } else {
                    NavStep::Next
                })
            }
            (RovingAxis::Grid { columns }, "up") => Some(NavStep::ColPrev(columns.max(1))),
            (RovingAxis::Grid { columns }, "down") => Some(NavStep::ColNext(columns.max(1))),
            (_, "home") => Some(NavStep::First),
            (_, "end") => Some(NavStep::Last),
            _ => None,
        }
    };

    let move_result = {
        let mut state = registry.borrow_mut();
        let Some(current) = state
            .entries
            .iter()
            .position(|entry| entry.focus_handle.is_focused(window))
        else {
            return;
        };

        let target = if let Some(step) = nav_step {
            resolve_nav_step(&state.entries, current, step, config.wrap)
        } else if config.typeahead && !modifiers.control && !modifiers.alt && !modifiers.platform {
            resolve_typeahead(&mut state, current, ev)
        } else {
            return;
        };

        target.map(|idx| (idx, idx != current, state.entries[idx].focus_handle.clone()))
    };

    if let Some((target_idx, changed, handle)) = move_result {
        {
            let mut state = registry.borrow_mut();
            state.last_focused_index = Some(target_idx);
            state.tab_stop_index = Some(target_idx);
        }
        window.focus(&handle, cx);
        sync_tab_stops(registry, window, cx);
        if changed && let Some(cb) = on_focus_change {
            cb(target_idx, window, cx);
        }
        cx.stop_propagation();
    } else if nav_step.is_some() {
        cx.stop_propagation();
    }
}

fn resolve_nav_step(
    entries: &[RovingEntry],
    current: usize,
    step: NavStep,
    wrap: bool,
) -> Option<usize> {
    let enabled: Vec<usize> = (0..entries.len())
        .filter(|&i| !entries[i].disabled)
        .collect();
    let (&first, &last) = (enabled.first()?, enabled.last()?);

    match step {
        NavStep::First => Some(first),
        NavStep::Last => Some(last),
        NavStep::Next => enabled
            .iter()
            .copied()
            .find(|&i| i > current)
            .or_else(|| wrap.then_some(first)),
        NavStep::Previous => enabled
            .iter()
            .rev()
            .copied()
            .find(|&i| i < current)
            .or_else(|| wrap.then_some(last)),
        NavStep::ColNext(cols) => {
            let mut i = current + cols;
            while i < entries.len() {
                if !entries[i].disabled {
                    return Some(i);
                }
                i += cols;
            }
            if wrap {
                let mut r = current % cols;
                while r < current {
                    if !entries[r].disabled {
                        return Some(r);
                    }
                    r += cols;
                }
            }
            None
        }
        NavStep::ColPrev(cols) => {
            let mut i = current;
            while let Some(prev) = i.checked_sub(cols) {
                if !entries[prev].disabled {
                    return Some(prev);
                }
                i = prev;
            }
            if wrap {
                let col = current % cols;
                let max_k = (entries.len().saturating_sub(1).saturating_sub(col)) / cols;
                let mut r = col + max_k * cols;
                while r > current {
                    if !entries[r].disabled {
                        return Some(r);
                    }
                    if r < cols {
                        break;
                    }
                    r -= cols;
                }
            }
            None
        }
    }
}

fn resolve_typeahead(
    state: &mut RovingGroupState,
    current: usize,
    ev: &KeyDownEvent,
) -> Option<usize> {
    let raw = ev
        .keystroke
        .key_char
        .as_deref()
        .unwrap_or(ev.keystroke.key.as_str());
    let mut chars = raw.chars();
    let ch = chars.next()?;
    if chars.next().is_some() || ch.is_control() || ch.is_whitespace() {
        return None;
    }
    let lower = ch.to_lowercase().to_string();
    let now = Instant::now();
    let expired = state
        .typeahead_at
        .is_none_or(|t| now.saturating_duration_since(t) > Duration::from_millis(500));
    if expired {
        state.typeahead_buffer.clear();
    }
    state.typeahead_buffer.push_str(&lower);
    state.typeahead_at = Some(now);

    let len = state.entries.len();
    let find_match = |prefix: &str| {
        (1..=len).find_map(|offset| {
            let idx = (current + offset) % len;
            let entry = &state.entries[idx];
            if entry.disabled {
                return None;
            }
            let label = entry.typeahead_label.as_ref()?;
            label.to_lowercase().starts_with(prefix).then_some(idx)
        })
    };

    find_match(&state.typeahead_buffer).or_else(|| {
        if state.typeahead_buffer.len() > lower.len() {
            state.typeahead_buffer = lower.clone();
            find_match(&lower)
        } else {
            None
        }
    })
}
