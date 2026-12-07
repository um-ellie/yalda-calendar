//! Gregorian calendar date representation, validation, and JDN conversion.

use super::{DateError, JalaliDate, Weekday, MAX_GREGORIAN_YEAR, MIN_GREGORIAN_YEAR};

/// Julian Day Number of `1900-01-01` (inclusive lower bound of supported range).
pub(crate) const MIN_JDN: i32 = 2_415_021;

/// Julian Day Number of `2100-12-31` (inclusive upper bound of supported range).
pub(crate) const MAX_JDN: i32 = 2_488_434;

/// Unix epoch (`1970-01-01`) expressed as a Julian Day Number.
const UNIX_EPOCH_JDN: i32 = 2_440_588;

const GREGORIAN_MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// A validated Gregorian calendar date within `1900-01-01` through `2100-12-31`.
///
/// Dates outside `1900..=2100` are rejected rather than approximated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GregorianDate {
    year: i32,
    month: u8,
    day: u8,
}

impl GregorianDate {
    /// Constructs a validated [`GregorianDate`].
    ///
    /// # Errors
    ///
    /// - [`DateError::OutOfRange`] if `year` is outside `1900..=2100`.
    /// - [`DateError::InvalidMonth`] if `month` is outside `1..=12`.
    /// - [`DateError::InvalidDay`] if `day` is outside `1..=days_in_month(year, month)`.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self, DateError> {
        if !(MIN_GREGORIAN_YEAR..=MAX_GREGORIAN_YEAR).contains(&year) {
            return Err(DateError::OutOfRange {
                details: format!(
                    "Gregorian year {year} is outside {MIN_GREGORIAN_YEAR}..={MAX_GREGORIAN_YEAR}"
                ),
            });
        }
        let max_day = Self::days_in_month(year, month)?;
        if day < 1 || day > max_day {
            return Err(DateError::InvalidDay {
                year,
                month,
                day,
                max_day,
            });
        }
        Ok(Self { year, month, day })
    }

    /// Returns the Gregorian year (`1900..=2100`).
    #[must_use]
    pub const fn year(self) -> i32 {
        self.year
    }

    /// Returns the Gregorian month (`1..=12`).
    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    /// Returns the day of the month (`1..=31`).
    #[must_use]
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Returns `true` if `year` is a Gregorian leap year.
    #[must_use]
    pub const fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
    }

    /// Returns the number of days in the given Gregorian `year` and `month`.
    ///
    /// # Errors
    ///
    /// Returns [`DateError::InvalidMonth`] if `month` is outside `1..=12`.
    pub const fn days_in_month(year: i32, month: u8) -> Result<u8, DateError> {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => Ok(31),
            4 | 6 | 9 | 11 => Ok(30),
            2 => Ok(if Self::is_leap_year(year) { 29 } else { 28 }),
            _ => Err(DateError::InvalidMonth { month }),
        }
    }

    /// Returns the standard English name for a Gregorian month (`1..=12`).
    ///
    /// # Errors
    ///
    /// Returns [`DateError::InvalidMonth`] if `month` is outside `1..=12`.
    pub const fn month_name(month: u8) -> Result<&'static str, DateError> {
        if month < 1 || month > 12 {
            return Err(DateError::InvalidMonth { month });
        }
        Ok(GREGORIAN_MONTH_NAMES[(month - 1) as usize])
    }

    /// Converts this Gregorian date to its exact [`JalaliDate`] equivalent.
    #[must_use]
    pub fn to_jalali(self) -> JalaliDate {
        JalaliDate::from_jdn_unchecked(self.to_jdn())
    }

    /// Returns the [`Weekday`] on which this date falls.
    #[must_use]
    pub const fn weekday(self) -> Weekday {
        Weekday::from_jdn(self.to_jdn())
    }

    /// Converts this Gregorian date to an integer Julian Day Number (JDN)
    /// using Howard Hinnant's civil-from-days / days-from-civil algorithm.
    #[must_use]
    pub(crate) const fn to_jdn(self) -> i32 {
        let y = if self.month <= 2 {
            self.year - 1
        } else {
            self.year
        };
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let m_adj = if self.month > 2 {
            self.month as i32 - 3
        } else {
            self.month as i32 + 9
        };
        let doy = (153 * m_adj + 2) / 5 + self.day as i32 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        let days_since_unix = era * 146_097 + doe - 719_468;
        days_since_unix + UNIX_EPOCH_JDN
    }

    /// Reconstructs a [`GregorianDate`] from a Julian Day Number within `MIN_JDN..=MAX_JDN`.
    #[must_use]
    pub(crate) const fn from_jdn_unchecked(jdn: i32) -> Self {
        let z = jdn - UNIX_EPOCH_JDN + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
        let year = if month <= 2 { y + 1 } else { y };
        Self { year, month, day }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gregorian_leap_year_century_rules() {
        assert!(!GregorianDate::is_leap_year(1900));
        assert!(GregorianDate::is_leap_year(2000));
        assert!(GregorianDate::is_leap_year(2024));
        assert!(!GregorianDate::is_leap_year(2025));
        assert!(!GregorianDate::is_leap_year(2100));
    }

    #[test]
    fn gregorian_month_lengths() {
        assert_eq!(GregorianDate::days_in_month(2024, 2), Ok(29));
        assert_eq!(GregorianDate::days_in_month(2025, 2), Ok(28));
        assert_eq!(GregorianDate::days_in_month(1900, 2), Ok(28));
        assert_eq!(GregorianDate::days_in_month(2000, 2), Ok(29));
        assert_eq!(GregorianDate::days_in_month(2025, 4), Ok(30));
        assert_eq!(GregorianDate::days_in_month(2025, 7), Ok(31));
        assert_eq!(
            GregorianDate::days_in_month(2025, 13),
            Err(DateError::InvalidMonth { month: 13 })
        );
    }

    #[test]
    fn gregorian_rejects_invalid_and_out_of_range() {
        assert!(matches!(
            GregorianDate::new(1899, 12, 31),
            Err(DateError::OutOfRange { .. })
        ));
        assert!(matches!(
            GregorianDate::new(2101, 1, 1),
            Err(DateError::OutOfRange { .. })
        ));
        assert_eq!(
            GregorianDate::new(2025, 0, 1),
            Err(DateError::InvalidMonth { month: 0 })
        );
        assert_eq!(
            GregorianDate::new(2025, 2, 29),
            Err(DateError::InvalidDay {
                year: 2025,
                month: 2,
                day: 29,
                max_day: 28,
            })
        );
    }

    #[test]
    fn gregorian_jdn_boundaries_match_constants() {
        let min = GregorianDate::new(1900, 1, 1).unwrap();
        let max = GregorianDate::new(2100, 12, 31).unwrap();
        assert_eq!(min.to_jdn(), MIN_JDN);
        assert_eq!(max.to_jdn(), MAX_JDN);
        assert_eq!(MAX_JDN - MIN_JDN + 1, 73_414);
        assert_eq!(GregorianDate::from_jdn_unchecked(MIN_JDN), min);
        assert_eq!(GregorianDate::from_jdn_unchecked(MAX_JDN), max);
    }

    #[test]
    fn gregorian_weekday_anchor() {
        let dec7 = GregorianDate::new(2026, 12, 7).unwrap();
        assert_eq!(dec7.weekday(), Weekday::Monday);
    }
}
