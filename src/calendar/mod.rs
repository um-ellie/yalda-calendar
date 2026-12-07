//! Pure dual-calendar date conversion, validation, and localization core.
//!
//! Supported range: Gregorian `1900-01-01` through `2100-12-31`
//! (Jalali `1278-10-11` through `1479-10-10`).

pub mod error;
pub mod format;
pub mod gregorian;
pub mod grid;
pub mod jalali;
pub mod weekday;

use chrono::Datelike;

pub use error::DateError;
pub use format::{format_digits, format_number, parse_date_target_tokens, DateTarget, DigitStyle};
pub use gregorian::GregorianDate;
pub use grid::{
    clamp_gregorian_month, clamp_jalali_month, parse_jump_date, CalendarMode, DayCell, MonthGrid,
    MonthHeader, OutOfMonthDisplay, ViewSettings, YearGrid,
};
pub use jalali::JalaliDate;
pub use weekday::{WeekStart, Weekday};

/// Inclusive minimum supported Gregorian year.
pub const MIN_GREGORIAN_YEAR: i32 = 1900;

/// Inclusive maximum supported Gregorian year.
pub const MAX_GREGORIAN_YEAR: i32 = 2100;

/// English and Persian name pair for a calendar month or weekday.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocalizedName {
    /// English name or standard transliteration.
    pub en: &'static str,
    /// Persian script name.
    pub fa: &'static str,
}

/// A synchronized pair of Gregorian and Jalali dates for the same calendar day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DualDate {
    /// The Gregorian representation of the date.
    pub gregorian: GregorianDate,
    /// The Jalali representation of the date.
    pub jalali: JalaliDate,
    /// The weekday on which this date falls.
    pub weekday: Weekday,
}

/// Returns today's date in both calendars based on the system's local clock.
///
/// # Errors
///
/// Returns [`DateError::OutOfRange`] if the local system date falls outside `1900-01-01..=2100-12-31`.
pub fn today() -> Result<DualDate, DateError> {
    let local = chrono::Local::now().date_naive();
    let gregorian = GregorianDate::new(local.year(), local.month() as u8, local.day() as u8)?;
    let jalali = gregorian.to_jalali();
    let weekday = gregorian.weekday();
    Ok(DualDate {
        gregorian,
        jalali,
        weekday,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn today_returns_consistent_dual_date() {
        let d = today().expect("system clock date should be within 1900..=2100");
        assert_eq!(d.gregorian.to_jalali(), d.jalali);
        assert_eq!(d.jalali.to_gregorian(), d.gregorian);
        assert_eq!(d.gregorian.weekday(), d.weekday);
        assert_eq!(d.jalali.weekday(), d.weekday);
    }
}
