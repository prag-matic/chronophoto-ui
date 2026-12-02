//! Time value, precision, hour cycle, and segment editing helpers for [`super::TimeField`].

use std::rc::Rc;

use gpui_kit::{App, Entity, KeyDownEvent, Window};

/// Smallest unit edited by [`super::TimeField`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimePrecision {
    /// Hours and minutes (`HH:MM`).
    #[default]
    Minute,
    /// Hours, minutes, and seconds (`HH:MM:SS`).
    Second,
    /// Hours, minutes, seconds, and milliseconds (`HH:MM:SS.mmm`).
    Millisecond,
}

/// Clock hour cycle for [`super::TimeField`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HourCycle {
    /// 24-hour clock (`00`..`23`).
    #[default]
    H23,
    /// 12-hour clock (`01`..`12` with `AM`/`PM`).
    H12,
}

/// Editable segment kind within a [`super::TimeField`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeSegment {
    /// Hour segment.
    Hour,
    /// Minute segment.
    Minute,
    /// Second segment.
    Second,
    /// Millisecond segment.
    Millisecond,
    /// AM/PM period segment (12-hour cycle only).
    Period,
}

impl TimeSegment {
    pub(super) fn id_suffix(self) -> &'static str {
        match self {
            Self::Hour => "seg-hour",
            Self::Minute => "seg-minute",
            Self::Second => "seg-second",
            Self::Millisecond => "seg-millis",
            Self::Period => "seg-period",
        }
    }

    pub(super) fn a11y_label(self) -> &'static str {
        match self {
            Self::Hour => "Hour",
            Self::Minute => "Minute",
            Self::Second => "Second",
            Self::Millisecond => "Millisecond",
            Self::Period => "AM/PM",
        }
    }
}

/// Wall-clock time value (`hour`, `minute`, `second`, `millis`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TimeValue {
    /// Hour in `0..=23`.
    pub hour: u8,
    /// Minute in `0..=59`.
    pub minute: u8,
    /// Second in `0..=59`.
    pub second: u8,
    /// Millisecond in `0..=999`.
    pub millis: u16,
}

impl TimeValue {
    /// Creates a [`TimeValue`] with hours, minutes, and seconds (`millis = 0`).
    pub fn hms(hour: u8, minute: u8, second: u8) -> Self {
        Self::hms_ms(hour, minute, second, 0)
    }

    /// Creates a clamped [`TimeValue`] with millisecond precision.
    pub fn hms_ms(hour: u8, minute: u8, second: u8, millis: u16) -> Self {
        Self {
            hour: hour.min(23),
            minute: minute.min(59),
            second: second.min(59),
            millis: millis.min(999),
        }
    }

    pub(super) fn segments(precision: TimePrecision, cycle: HourCycle) -> Vec<TimeSegment> {
        let mut segs = vec![TimeSegment::Hour, TimeSegment::Minute];
        if matches!(
            precision,
            TimePrecision::Second | TimePrecision::Millisecond
        ) {
            segs.push(TimeSegment::Second);
        }
        if precision == TimePrecision::Millisecond {
            segs.push(TimeSegment::Millisecond);
        }
        if cycle == HourCycle::H12 {
            segs.push(TimeSegment::Period);
        }
        segs
    }

    pub(super) fn bounds(seg: TimeSegment, cycle: HourCycle) -> (u32, u32) {
        match (seg, cycle) {
            (TimeSegment::Hour, HourCycle::H23) => (0, 23),
            (TimeSegment::Hour, HourCycle::H12) => (1, 12),
            (TimeSegment::Minute | TimeSegment::Second, _) => (0, 59),
            (TimeSegment::Millisecond, _) => (0, 999),
            (TimeSegment::Period, _) => (0, 1),
        }
    }

    pub(super) fn get(self, seg: TimeSegment, cycle: HourCycle) -> u32 {
        match (seg, cycle) {
            (TimeSegment::Hour, HourCycle::H23) => self.hour as u32,
            (TimeSegment::Hour, HourCycle::H12) => ((self.hour as u32 + 11) % 12) + 1,
            (TimeSegment::Minute, _) => self.minute as u32,
            (TimeSegment::Second, _) => self.second as u32,
            (TimeSegment::Millisecond, _) => self.millis as u32,
            (TimeSegment::Period, _) => (self.hour / 12) as u32,
        }
    }

    pub(super) fn format_seg(self, seg: TimeSegment, cycle: HourCycle) -> String {
        match seg {
            TimeSegment::Period => {
                if self.hour < 12 {
                    "AM".to_string()
                } else {
                    "PM".to_string()
                }
            }
            TimeSegment::Millisecond => format!("{:03}", self.millis),
            _ => format!("{:02}", self.get(seg, cycle)),
        }
    }

    pub(super) fn with_seg(self, seg: TimeSegment, cycle: HourCycle, val: u32) -> Self {
        let mut next = self;
        match (seg, cycle) {
            (TimeSegment::Hour, HourCycle::H23) => next.hour = val.min(23) as u8,
            (TimeSegment::Hour, HourCycle::H12) => {
                let pm = (self.hour / 12) * 12;
                next.hour = ((val.clamp(1, 12) % 12) as u8) + pm;
            }
            (TimeSegment::Minute, _) => next.minute = val.min(59) as u8,
            (TimeSegment::Second, _) => next.second = val.min(59) as u8,
            (TimeSegment::Millisecond, _) => next.millis = val.min(999) as u16,
            (TimeSegment::Period, _) => {
                let pm = val.min(1) as u8 * 12;
                next.hour = (self.hour % 12) + pm;
            }
        }
        next
    }

    pub(super) fn step(self, seg: TimeSegment, cycle: HourCycle, delta: i32) -> Self {
        let (min, max) = Self::bounds(seg, cycle);
        let span = (max - min + 1) as i32;
        let cur = self.get(seg, cycle) as i32 - min as i32;
        let next = (cur + delta).rem_euclid(span) as u32 + min;
        self.with_seg(seg, cycle, next)
    }
}

#[derive(Clone, Default)]
pub(super) struct TimeEditState {
    pub(super) pending_buf: Option<u32>,
    pub(super) pending_digits: u8,
    pub(super) pending_focus: Option<TimeSegment>,
}

pub(super) type TimeChangeFn = Rc<dyn Fn(TimeValue, &mut Window, &mut App)>;

#[allow(clippy::too_many_arguments)]
pub(super) fn handle_segment_key(
    ev: &KeyDownEvent,
    seg: TimeSegment,
    value: TimeValue,
    cycle: HourCycle,
    prev_seg: Option<TimeSegment>,
    next_seg: Option<TimeSegment>,
    rtl: bool,
    es_key: &Entity<TimeEditState>,
    on_change: &Option<TimeChangeFn>,
    window: &mut Window,
    cx: &mut App,
) {
    let k = ev.keystroke.key.as_str();
    let (min_v, max_v) = TimeValue::bounds(seg, cycle);
    let move_left = if rtl { next_seg } else { prev_seg };
    let move_right = if rtl { prev_seg } else { next_seg };
    match k {
        "up" | "down" => {
            cx.stop_propagation();
            let delta = if k == "up" { 1 } else { -1 };
            es_key.update(cx, |st, _| {
                st.pending_buf = None;
                st.pending_digits = 0;
            });
            if let Some(f) = on_change {
                f(value.step(seg, cycle, delta), window, cx);
            }
        }
        "left" | "right" => {
            let target = if k == "left" { move_left } else { move_right };
            if let Some(t) = target {
                cx.stop_propagation();
                es_key.update(cx, |st, _| st.pending_focus = Some(t));
                window.refresh();
            }
        }
        "a" | "A" | "p" | "P" if seg == TimeSegment::Period => {
            cx.stop_propagation();
            let pm = u32::from(k.eq_ignore_ascii_case("p"));
            if let Some(f) = on_change {
                f(value.with_seg(seg, cycle, pm), window, cx);
            }
        }
        s if s.len() == 1
            && s.chars().all(|c| c.is_ascii_digit())
            && seg != TimeSegment::Period =>
        {
            cx.stop_propagation();
            let d = s.chars().next().unwrap() as u32 - '0' as u32;
            let max_digits = if seg == TimeSegment::Millisecond {
                3
            } else {
                2
            };
            let (next_val, advance) = es_key.update(cx, |st, _| {
                let candidate = st.pending_buf.map_or(d, |b| b * 10 + d);
                let (v, digits) = if candidate <= max_v && st.pending_digits < max_digits {
                    (candidate, st.pending_digits + 1)
                } else {
                    (d, 1)
                };
                let complete = digits >= max_digits || v * 10 > max_v;
                st.pending_buf = if complete { None } else { Some(v) };
                st.pending_digits = if complete { 0 } else { digits };
                (v.max(min_v), complete)
            });
            if advance && let Some(t) = next_seg {
                es_key.update(cx, |st, _| st.pending_focus = Some(t));
                window.refresh();
            }
            if let Some(f) = on_change {
                f(value.with_seg(seg, cycle, next_val), window, cx);
            }
        }
        _ => {}
    }
}
