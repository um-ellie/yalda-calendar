//! Data model types for cultural, holiday, and astronomical calendar events.

use serde::Deserialize;

use crate::calendar::{DualDate, Weekday};

/// Category of a calendar event, each mapped to a dedicated palette color slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventCategory {
    /// Ancient and cultural Iranian festival.
    IranianFestival,
    /// Standard Gregorian holiday or observance.
    GregorianHoliday,
    /// Jalali season start or astronomical equinox/solstice marker.
    SeasonMarker,
}

impl EventCategory {
    /// Human-readable label for display in detail and upcoming panels.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::IranianFestival => "Iranian Festival",
            Self::GregorianHoliday => "Holiday",
            Self::SeasonMarker => "Season",
        }
    }
}

/// Weekday identifier for TOML event rule deserialization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleWeekday {
    /// Saturday.
    Saturday,
    /// Sunday.
    Sunday,
    /// Monday.
    Monday,
    /// Tuesday.
    Tuesday,
    /// Wednesday.
    Wednesday,
    /// Thursday.
    Thursday,
    /// Friday.
    Friday,
}

impl From<RuleWeekday> for Weekday {
    fn from(value: RuleWeekday) -> Self {
        match value {
            RuleWeekday::Saturday => Self::Saturday,
            RuleWeekday::Sunday => Self::Sunday,
            RuleWeekday::Monday => Self::Monday,
            RuleWeekday::Tuesday => Self::Tuesday,
            RuleWeekday::Wednesday => Self::Wednesday,
            RuleWeekday::Thursday => Self::Thursday,
            RuleWeekday::Friday => Self::Friday,
        }
    }
}

/// Algorithmically computed movable event rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComputedRule {
    /// Gregorian Easter Sunday (Meeus/Jones/Butcher computus).
    EasterSunday,
    /// Last Tuesday evening before Nowruz (1 Farvardin).
    ChaharshanbeSuri,
    /// Astronomical March (vernal) equinox.
    MarchEquinox,
    /// Astronomical June (summer) solstice.
    JuneSolstice,
    /// Astronomical September (autumnal) equinox.
    SeptemberEquinox,
    /// Astronomical December (winter) solstice.
    DecemberSolstice,
}

/// Date resolution rule for a calendar event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DateRule {
    /// Fixed month and day in the Jalali calendar.
    FixedJalali {
        /// Jalali month (`1..=12`).
        month: u8,
        /// Jalali day (`1..=31`).
        day: u8,
    },
    /// Fixed month and day in the Gregorian calendar.
    FixedGregorian {
        /// Gregorian month (`1..=12`).
        month: u8,
        /// Gregorian day (`1..=31`).
        day: u8,
    },
    /// Nth occurrence of a weekday in a Gregorian month (e.g., 4th Thursday of November).
    NthWeekdayGregorian {
        /// Gregorian month (`1..=12`).
        month: u8,
        /// Target weekday.
        weekday: RuleWeekday,
        /// 1-based occurrence index (`1..=5`).
        nth: u8,
    },
    /// Last occurrence of a weekday in a Gregorian month (e.g., last Monday of May).
    LastWeekdayGregorian {
        /// Gregorian month (`1..=12`).
        month: u8,
        /// Target weekday.
        weekday: RuleWeekday,
    },
    /// Algorithmically computed movable event.
    Computed {
        /// Which computed algorithm to apply.
        rule: ComputedRule,
    },
}

/// A single event definition loaded from a human-editable TOML file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CalendarEvent {
    /// English name of the event.
    pub name_en: String,
    /// Optional Persian script name (present for Jalali events).
    pub name_fa: Option<String>,
    /// Short, accurate description of the event.
    pub description: String,
    /// Category determining the palette color slot.
    pub category: EventCategory,
    /// Date resolution rule.
    pub rule: DateRule,
}

/// A resolved occurrence of an event on a specific calendar date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventOccurrence {
    /// Synchronized Gregorian and Jalali date of occurrence.
    pub date: DualDate,
    /// Event definition.
    pub event: CalendarEvent,
}

/// Result of loading event files, containing valid events and non-fatal warnings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EventLoadReport {
    /// Successfully loaded and validated events.
    pub events: Vec<CalendarEvent>,
    /// Friendly error messages for any malformed files or entries.
    pub warnings: Vec<String>,
}
