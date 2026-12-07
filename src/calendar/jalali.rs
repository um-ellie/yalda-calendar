//! Jalali (Solar Hijri) calendar date representation, validation, and JDN conversion.
//!
//! # Range and Leap-Year Rule
//!
//! Conversions are exact for the supported Gregorian span `1900-01-01` through `2100-12-31`
//! (Jalali `1278-10-11` through `1479-10-10`). Over this 201-year range, Jalali leap years
//! follow the 33-year Solar Hijri cycle (`year.rem_euclid(33)` in `{1, 5, 9, 13, 17, 22, 26, 30}`),
//! anchored to `1 Farvardin 1404 = 2025-03-21` (JDN `2460756`). Dates outside the supported
//! range are rejected with [`DateError::OutOfRange`] rather than approximated silently.

use super::gregorian::{MAX_JDN, MIN_JDN};
use super::{DateError, GregorianDate, LocalizedName, Weekday};

/// Julian Day Number of `1 Farvardin 1404` (`2025-03-21`).
const JALALI_1404_01_01_JDN: i64 = 2_460_756;

/// Number of days in a 33-year Jalali cycle (25 common years + 8 leap years).
const DAYS_PER_33_YEAR_CYCLE: i64 = 33 * 365 + 8;

/// English and Persian names for all 12 Jalali months in calendar order.
const JALALI_MONTH_NAMES: [LocalizedName; 12] = [
    LocalizedName {
        en: "Farvardin",
        fa: "فروردین",
    },
    LocalizedName {
        en: "Ordibehesht",
        fa: "اردیبهشت",
    },
    LocalizedName {
        en: "Khordad",
        fa: "خرداد",
    },
    LocalizedName {
        en: "Tir",
        fa: "تیر",
    },
    LocalizedName {
        en: "Mordad",
        fa: "مرداد",
    },
    LocalizedName {
        en: "Shahrivar",
        fa: "شهریور",
    },
    LocalizedName {
        en: "Mehr",
        fa: "مهر",
    },
    LocalizedName {
        en: "Aban",
        fa: "آبان",
    },
    LocalizedName {
        en: "Azar",
        fa: "آذر",
    },
    LocalizedName {
        en: "Dey",
        fa: "دی",
    },
    LocalizedName {
        en: "Bahman",
        fa: "بهمن",
    },
    LocalizedName {
        en: "Esfand",
        fa: "اسفند",
    },
];

/// A validated Jalali (Solar Hijri) calendar date within the supported
/// `1900-01-01` through `2100-12-31` Gregorian span (`1278-10-11` through `1479-10-10`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JalaliDate {
    year: i32,
    month: u8,
    day: u8,
}

impl JalaliDate {
    /// Constructs a validated [`JalaliDate`].
    ///
    /// # Errors
    ///
    /// - [`DateError::InvalidMonth`] if `month` is outside `1..=12`.
    /// - [`DateError::InvalidDay`] if `day` is outside `1..=days_in_month(year, month)`.
    /// - [`DateError::OutOfRange`] if the equivalent Gregorian date falls outside `1900-01-01..=2100-12-31`.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self, DateError> {
        let max_day = Self::days_in_month(year, month)?;
        if day < 1 || day > max_day {
            return Err(DateError::InvalidDay {
                year,
                month,
                day,
                max_day,
            });
        }
        let jdn = to_jdn_i64(year, month, day);
        if jdn < i64::from(MIN_JDN) || jdn > i64::from(MAX_JDN) {
            return Err(DateError::OutOfRange {
                details: format!(
                    "Jalali date {year:04}-{month:02}-{day:02} is outside supported Gregorian 1900-2100 range"
                ),
            });
        }
        Ok(Self { year, month, day })
    }

    /// Returns the Jalali year.
    #[must_use]
    pub const fn year(self) -> i32 {
        self.year
    }

    /// Returns the Jalali month (`1..=12`).
    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    /// Returns the day of the month (`1..=31`).
    #[must_use]
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Returns `true` if `year` is a Jalali leap year under the 33-year Solar Hijri cycle.
    ///
    /// Validated across the supported range (`1278..=1479` Jalali).
    #[must_use]
    pub const fn is_leap_year(year: i32) -> bool {
        matches!(year.rem_euclid(33), 1 | 5 | 9 | 13 | 17 | 22 | 26 | 30)
    }

    /// Returns the number of days in the given Jalali `year` and `month`.
    ///
    /// - Months `1..=6` (Farvardin–Shahrivar): 31 days.
    /// - Months `7..=11` (Mehr–Bahman): 30 days.
    /// - Month `12` (Esfand): 30 days in leap years, 29 days in common years.
    ///
    /// # Errors
    ///
    /// Returns [`DateError::InvalidMonth`] if `month` is outside `1..=12`.
    pub const fn days_in_month(year: i32, month: u8) -> Result<u8, DateError> {
        match month {
            1..=6 => Ok(31),
            7..=11 => Ok(30),
            12 => Ok(if Self::is_leap_year(year) { 30 } else { 29 }),
            _ => Err(DateError::InvalidMonth { month }),
        }
    }

    /// Returns the English and Persian names for a Jalali month (`1..=12`).
    ///
    /// # Errors
    ///
    /// Returns [`DateError::InvalidMonth`] if `month` is outside `1..=12`.
    pub const fn month_name(month: u8) -> Result<LocalizedName, DateError> {
        if month < 1 || month > 12 {
            return Err(DateError::InvalidMonth { month });
        }
        Ok(JALALI_MONTH_NAMES[(month - 1) as usize])
    }

    /// Converts this Jalali date to its exact [`GregorianDate`] equivalent.
    #[must_use]
    pub fn to_gregorian(self) -> GregorianDate {
        let jdn = to_jdn_i64(self.year, self.month, self.day) as i32;
        GregorianDate::from_jdn_unchecked(jdn)
    }

    /// Returns the [`Weekday`] on which this date falls.
    #[must_use]
    pub const fn weekday(self) -> Weekday {
        Weekday::from_jdn(to_jdn_i64(self.year, self.month, self.day) as i32)
    }

    /// Reconstructs a [`JalaliDate`] from a Julian Day Number within the supported range.
    #[must_use]
    pub(crate) const fn from_jdn_unchecked(jdn: i32) -> Self {
        let epoch_0_jdn = JALALI_1404_01_01_JDN - days_before_year(1404);
        let days = (jdn as i64) - epoch_0_jdn;
        let cycles = days.div_euclid(DAYS_PER_33_YEAR_CYCLE);
        let rem_days = days.rem_euclid(DAYS_PER_33_YEAR_CYCLE);

        // Estimate the year within the 33-year cycle and adjust at most once.
        let mut y_in_cycle = rem_days / 365;
        if y_in_cycle > 32 {
            y_in_cycle = 32;
        }
        if days_before_year(y_in_cycle) > rem_days {
            y_in_cycle -= 1;
        }

        let year = (cycles * 33 + y_in_cycle) as i32;
        let doy = (rem_days - days_before_year(y_in_cycle)) as u16;

        let (month, day) = if doy < 186 {
            ((doy / 31) as u8 + 1, (doy % 31) as u8 + 1)
        } else {
            let doy_second_half = doy - 186;
            (
                (doy_second_half / 30) as u8 + 7,
                (doy_second_half % 30) as u8 + 1,
            )
        };

        Self { year, month, day }
    }
}

/// Counts the number of Jalali leap years in `[0, year)` using the 33-year cycle.
const fn leap_years_before(year: i64) -> i64 {
    let cycles = year.div_euclid(33);
    let rem = year.rem_euclid(33);
    let extra = match rem {
        0 | 1 => 0,
        2..=5 => 1,
        6..=9 => 2,
        10..=13 => 3,
        14..=17 => 4,
        18..=22 => 5,
        23..=26 => 6,
        27..=30 => 7,
        _ => 8,
    };
    cycles * 8 + extra
}

/// Returns total days from `0000-01-01` (Jalali proleptic) to `year-01-01`.
const fn days_before_year(year: i64) -> i64 {
    year * 365 + leap_years_before(year)
}

/// Converts a Jalali `(year, month, day)` to an `i64` Julian Day Number.
const fn to_jdn_i64(year: i32, month: u8, day: u8) -> i64 {
    let doy_zero_based = if month <= 6 {
        ((month as i64) - 1) * 31 + ((day as i64) - 1)
    } else {
        186 + ((month as i64) - 7) * 30 + ((day as i64) - 1)
    };
    JALALI_1404_01_01_JDN
        + (days_before_year(year as i64) - days_before_year(1404))
        + doy_zero_based
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jalali_leap_years_and_esfand_lengths() {
        assert!(JalaliDate::is_leap_year(1399));
        assert!(JalaliDate::is_leap_year(1403));
        assert!(!JalaliDate::is_leap_year(1404));
        assert!(!JalaliDate::is_leap_year(1405));
        assert!(JalaliDate::is_leap_year(1408));

        assert_eq!(JalaliDate::days_in_month(1403, 12), Ok(30));
        assert_eq!(JalaliDate::days_in_month(1404, 12), Ok(29));
        assert_eq!(JalaliDate::days_in_month(1404, 1), Ok(31));
        assert_eq!(JalaliDate::days_in_month(1404, 6), Ok(31));
        assert_eq!(JalaliDate::days_in_month(1404, 7), Ok(30));
        assert_eq!(JalaliDate::days_in_month(1404, 11), Ok(30));
    }

    #[test]
    fn jalali_rejects_invalid_and_out_of_range() {
        assert_eq!(
            JalaliDate::new(1404, 7, 31),
            Err(DateError::InvalidDay {
                year: 1404,
                month: 7,
                day: 31,
                max_day: 30,
            })
        );
        assert_eq!(
            JalaliDate::new(1404, 12, 30),
            Err(DateError::InvalidDay {
                year: 1404,
                month: 12,
                day: 30,
                max_day: 29,
            })
        );
        assert_eq!(
            JalaliDate::new(1404, 13, 1),
            Err(DateError::InvalidMonth { month: 13 })
        );
        assert!(matches!(
            JalaliDate::new(1278, 10, 10),
            Err(DateError::OutOfRange { .. })
        ));
        assert!(matches!(
            JalaliDate::new(1479, 10, 11),
            Err(DateError::OutOfRange { .. })
        ));
    }

    #[test]
    fn jalali_month_names_are_complete_and_bilingual() {
        let expected = [
            ("Farvardin", "فروردین"),
            ("Ordibehesht", "اردیبهشت"),
            ("Khordad", "خرداد"),
            ("Tir", "تیر"),
            ("Mordad", "مرداد"),
            ("Shahrivar", "شهریور"),
            ("Mehr", "مهر"),
            ("Aban", "آبان"),
            ("Azar", "آذر"),
            ("Dey", "دی"),
            ("Bahman", "بهمن"),
            ("Esfand", "اسفند"),
        ];
        for (idx, (en, fa)) in expected.iter().enumerate() {
            let name = JalaliDate::month_name((idx + 1) as u8).unwrap();
            assert_eq!(name.en, *en);
            assert_eq!(name.fa, *fa);
        }
        assert_eq!(
            JalaliDate::month_name(0),
            Err(DateError::InvalidMonth { month: 0 })
        );
    }

    #[test]
    fn jalali_weekday_anchor() {
        let azar16 = JalaliDate::new(1405, 9, 16).unwrap();
        assert_eq!(azar16.weekday(), Weekday::Monday);
    }
}
