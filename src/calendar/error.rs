//! Error types for date construction, validation, and range checks.

use std::fmt;

/// Errors returned when constructing, validating, or converting dates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DateError {
    /// The date falls outside the supported range (`1900-01-01` through `2100-12-31` Gregorian).
    OutOfRange {
        /// Human-readable description of the out-of-range value.
        details: String,
    },
    /// The month number is not in `1..=12`.
    InvalidMonth {
        /// The invalid month number provided.
        month: u8,
    },
    /// The day number is not valid for the given year and month.
    InvalidDay {
        /// The year of the attempted date.
        year: i32,
        /// The month of the attempted date (`1..=12`).
        month: u8,
        /// The invalid day number provided.
        day: u8,
        /// The maximum valid day for that year and month.
        max_day: u8,
    },
}

impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfRange { details } => {
                write!(
                    f,
                    "date out of supported range (1900-2100 Gregorian): {details}"
                )
            }
            Self::InvalidMonth { month } => {
                write!(f, "invalid month {month}: expected 1..=12")
            }
            Self::InvalidDay {
                year,
                month,
                day,
                max_day,
            } => {
                write!(
                    f,
                    "invalid day {day} for {year:04}-{month:02}: expected 1..={max_day}"
                )
            }
        }
    }
}

impl std::error::Error for DateError {}
