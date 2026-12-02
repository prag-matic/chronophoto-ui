//! Pure-Rust Gregorian date and selection types for [`super::Calendar`] and [`super::DatePicker`].

use std::fmt;

use gpui_kit::SharedString;

/// Calendar date (`year`, `month` `1..=12`, `day` `1..=31`) with pure-Rust
/// Gregorian arithmetic and ISO-8601 formatting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    /// Four-digit Gregorian year.
    pub year: i32,
    /// Month in `1..=12`.
    pub month: u8,
    /// Day of month in `1..=31`.
    pub day: u8,
}

impl CalendarDate {
    /// Creates a clamped [`CalendarDate`].
    pub fn new(year: i32, month: u8, day: u8) -> Self {
        let month = month.clamp(1, 12);
        let max_d = days_in_month(year, month);
        Self {
            year,
            month,
            day: day.clamp(1, max_d),
        }
    }

    /// Formats as `YYYY-MM-DD`.
    pub fn to_iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// Day of week (`0 = Sunday .. 6 = Saturday`, Tomohiko Sakamoto's algorithm).
    pub fn weekday(self) -> u8 {
        const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let mut y = self.year;
        let m = self.month as usize;
        if m < 3 {
            y -= 1;
        }
        ((y + y / 4 - y / 100 + y / 400 + T[m - 1] + self.day as i32).rem_euclid(7)) as u8
    }

    /// Returns a new [`CalendarDate`] shifted by `delta` days.
    pub fn add_days(self, delta: i32) -> Self {
        let jdn = to_jdn(self.year, self.month, self.day) + delta as i64;
        from_jdn(jdn)
    }

    /// Returns a new [`CalendarDate`] shifted by `delta` months, clamping day.
    pub fn add_months(self, delta: i32) -> Self {
        let total = self.year * 12 + (self.month as i32 - 1) + delta;
        let year = total.div_euclid(12);
        let month = (total.rem_euclid(12) + 1) as u8;
        Self::new(year, month, self.day)
    }
}

impl fmt::Display for CalendarDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Controlled selection value for [`super::Calendar`] and [`super::DatePicker`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarSelection {
    /// Single-date selection.
    Single(Option<CalendarDate>),
    /// Inclusive date-range selection (`start`, `end`).
    Range(Option<CalendarDate>, Option<CalendarDate>),
}

impl CalendarSelection {
    /// Returns the primary/start date if present.
    pub fn start(self) -> Option<CalendarDate> {
        match self {
            Self::Single(d) | Self::Range(d, _) => d,
        }
    }

    /// Returns `true` if `date` is an endpoint of the selection.
    pub fn is_selected(self, date: CalendarDate) -> bool {
        match self {
            Self::Single(d) => d == Some(date),
            Self::Range(a, b) => a == Some(date) || b == Some(date),
        }
    }

    /// Returns `true` if `date` falls strictly inside a complete range.
    pub fn is_in_range(self, date: CalendarDate) -> bool {
        matches!(self, Self::Range(Some(a), Some(b)) if date >= a && date <= b)
    }

    /// Advances selection when `date` is activated.
    pub fn select(self, date: CalendarDate) -> Self {
        match self {
            Self::Single(_) => Self::Single(Some(date)),
            Self::Range(None, _) => Self::Range(Some(date), None),
            Self::Range(Some(start), None) if date >= start => Self::Range(Some(start), Some(date)),
            Self::Range(Some(_), _) => Self::Range(Some(date), None),
        }
    }

    pub(super) fn display_text(self, placeholder: &SharedString) -> (SharedString, bool) {
        match self {
            Self::Single(Some(d)) => (d.to_iso().into(), false),
            Self::Range(Some(a), Some(b)) => {
                (format!("{} – {}", a.to_iso(), b.to_iso()).into(), false)
            }
            Self::Range(Some(a), None) => (format!("{} – …", a.to_iso()).into(), false),
            _ => (placeholder.clone(), true),
        }
    }
}

pub(super) fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

pub(super) fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

pub(super) fn month_label(year: i32, month: u8) -> String {
    const NAMES: [&str; 12] = [
        "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
    ];
    let name = NAMES
        .get((month as usize).saturating_sub(1))
        .copied()
        .unwrap_or("JAN");
    format!("{name} {year:04}")
}

pub(super) fn month_grid_days(year: i32, month: u8) -> Vec<CalendarDate> {
    let first = CalendarDate::new(year, month, 1);
    let offset = first.weekday() as i32;
    let start = first.add_days(-offset);
    (0..42).map(|i| start.add_days(i)).collect()
}

fn to_jdn(year: i32, month: u8, day: u8) -> i64 {
    let y = year as i64;
    let m = month as i64;
    let d = day as i64;
    let a = (14 - m) / 12;
    let y2 = y + 4800 - a;
    let m2 = m + 12 * a - 3;
    d + (153 * m2 + 2) / 5 + 365 * y2 + y2 / 4 - y2 / 100 + y2 / 400 - 32045
}

fn from_jdn(jdn: i64) -> CalendarDate {
    let a = jdn + 32044;
    let b = (4 * a + 3) / 146097;
    let c = a - (146097 * b) / 4;
    let d = (4 * c + 3) / 1461;
    let e = c - (1461 * d) / 4;
    let m = (5 * e + 2) / 153;
    let day = (e - (153 * m + 2) / 5 + 1) as u8;
    let month = (m + 3 - 12 * (m / 10)) as u8;
    let year = (100 * b + d - 4800 + (m / 10)) as i32;
    CalendarDate::new(year, month, day)
}
