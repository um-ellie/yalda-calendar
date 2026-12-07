//! Weekday representation, English/Persian names, and week-start ordering.

use super::LocalizedName;

/// Days of the week.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weekday {
    /// Saturday (Shanbeh / شنبه).
    Saturday,
    /// Sunday (Yekshanbeh / یک‌شنبه).
    Sunday,
    /// Monday (Doshanbeh / دوشنبه).
    Monday,
    /// Tuesday (Seshanbeh / سه‌شنبه).
    Tuesday,
    /// Wednesday (Chaharshanbeh / چهارشنبه).
    Wednesday,
    /// Thursday (Panjshanbeh / پنج‌شنبه).
    Thursday,
    /// Friday (Jomeh / جمعه).
    Friday,
}

const WEEKDAY_NAMES: [LocalizedName; 7] = [
    LocalizedName {
        en: "Saturday",
        fa: "شنبه",
    },
    LocalizedName {
        en: "Sunday",
        fa: "یک‌شنبه",
    },
    LocalizedName {
        en: "Monday",
        fa: "دوشنبه",
    },
    LocalizedName {
        en: "Tuesday",
        fa: "سه‌شنبه",
    },
    LocalizedName {
        en: "Wednesday",
        fa: "چهارشنبه",
    },
    LocalizedName {
        en: "Thursday",
        fa: "پنج‌شنبه",
    },
    LocalizedName {
        en: "Friday",
        fa: "جمعه",
    },
];

impl Weekday {
    /// Returns the English and Persian names for this weekday.
    #[must_use]
    pub const fn name(self) -> LocalizedName {
        match self {
            Self::Saturday => WEEKDAY_NAMES[0],
            Self::Sunday => WEEKDAY_NAMES[1],
            Self::Monday => WEEKDAY_NAMES[2],
            Self::Tuesday => WEEKDAY_NAMES[3],
            Self::Wednesday => WEEKDAY_NAMES[4],
            Self::Thursday => WEEKDAY_NAMES[5],
            Self::Friday => WEEKDAY_NAMES[6],
        }
    }

    /// Computes the [`Weekday`] from an integer Julian Day Number (JDN).
    ///
    /// JDN `2440588` (`1970-01-01`) was a Thursday, and `2440588 % 7 == 3`,
    /// so `jdn.rem_euclid(7)` maps `0 => Monday`, `1 => Tuesday`, ..., `6 => Sunday`.
    #[must_use]
    pub(crate) const fn from_jdn(jdn: i32) -> Self {
        match jdn.rem_euclid(7) {
            0 => Self::Monday,
            1 => Self::Tuesday,
            2 => Self::Wednesday,
            3 => Self::Thursday,
            4 => Self::Friday,
            5 => Self::Saturday,
            _ => Self::Sunday,
        }
    }
}

/// Configures which day begins a 7-day calendar week.
///
/// The Jalali calendar week always starts on [`WeekStart::Saturday`].
/// Gregorian views can be configured to start on [`WeekStart::Sunday`] or [`WeekStart::Monday`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WeekStart {
    /// Week begins on Saturday (fixed convention for Jalali calendar).
    #[default]
    Saturday,
    /// Week begins on Sunday (common US Gregorian convention).
    Sunday,
    /// Week begins on Monday (ISO 8601 Gregorian convention).
    Monday,
}

impl WeekStart {
    /// Returns the fixed week-start convention for the Jalali calendar ([`WeekStart::Saturday`]).
    #[must_use]
    pub const fn jalali_default() -> Self {
        Self::Saturday
    }

    /// Returns the 7 weekdays ordered from the configured first day of the week.
    #[must_use]
    pub const fn weekdays(self) -> [Weekday; 7] {
        match self {
            Self::Saturday => [
                Weekday::Saturday,
                Weekday::Sunday,
                Weekday::Monday,
                Weekday::Tuesday,
                Weekday::Wednesday,
                Weekday::Thursday,
                Weekday::Friday,
            ],
            Self::Sunday => [
                Weekday::Sunday,
                Weekday::Monday,
                Weekday::Tuesday,
                Weekday::Wednesday,
                Weekday::Thursday,
                Weekday::Friday,
                Weekday::Saturday,
            ],
            Self::Monday => [
                Weekday::Monday,
                Weekday::Tuesday,
                Weekday::Wednesday,
                Weekday::Thursday,
                Weekday::Friday,
                Weekday::Saturday,
                Weekday::Sunday,
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weekday_names_have_english_and_persian() {
        assert_eq!(
            Weekday::Saturday.name(),
            LocalizedName {
                en: "Saturday",
                fa: "شنبه"
            }
        );
        assert_eq!(
            Weekday::Friday.name(),
            LocalizedName {
                en: "Friday",
                fa: "جمعه"
            }
        );
    }

    #[test]
    fn week_start_orderings() {
        assert_eq!(WeekStart::jalali_default(), WeekStart::Saturday);

        let sat = WeekStart::Saturday.weekdays();
        assert_eq!(sat[0], Weekday::Saturday);
        assert_eq!(sat[6], Weekday::Friday);

        let sun = WeekStart::Sunday.weekdays();
        assert_eq!(sun[0], Weekday::Sunday);
        assert_eq!(sun[6], Weekday::Saturday);

        let mon = WeekStart::Monday.weekdays();
        assert_eq!(mon[0], Weekday::Monday);
        assert_eq!(mon[6], Weekday::Sunday);
    }
}
