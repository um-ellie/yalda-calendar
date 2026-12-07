# Contract: `yalda_calendar::calendar` Public Library API

**Feature**: `001-date-conversion-core` | **Date**: 2026-12-07

This contract defines the public Rust library surface exposed by `yalda_calendar::calendar`. It is a pure, terminal-independent module with no UI or event-data dependencies.

## Range Constants

- `MIN_GREGORIAN_YEAR: i32 = 1900`
- `MAX_GREGORIAN_YEAR: i32 = 2100`
- `MIN_JALALI_DATE` corresponds to `1900-01-01` (`1278-10-11`).
- `MAX_JALALI_DATE` corresponds to `2100-12-31` (`1479-10-10`).

## Core Types

- `GregorianDate`
  - `GregorianDate::new(year: i32, month: u8, day: u8) -> Result<Self, DateError>`
  - `year(&self) -> i32`, `month(&self) -> u8`, `day(&self) -> u8`
  - `to_jalali(&self) -> JalaliDate`
  - `weekday(&self) -> Weekday`
  - `is_leap_year(year: i32) -> bool`
  - `days_in_month(year: i32, month: u8) -> Result<u8, DateError>`
  - `month_name(month: u8) -> Result<&'static str, DateError>`

- `JalaliDate`
  - `JalaliDate::new(year: i32, month: u8, day: u8) -> Result<Self, DateError>`
  - `year(&self) -> i32`, `month(&self) -> u8`, `day(&self) -> u8`
  - `to_gregorian(&self) -> GregorianDate`
  - `weekday(&self) -> Weekday`
  - `is_leap_year(year: i32) -> bool`
  - `days_in_month(year: i32, month: u8) -> Result<u8, DateError>`
  - `month_name(month: u8) -> Result<LocalizedName, DateError>`

- `DualDate`
  - `pub gregorian: GregorianDate`
  - `pub jalali: JalaliDate`
  - `pub weekday: Weekday`

- `today() -> Result<DualDate, DateError>`
  - Reads the system's local date and returns both `GregorianDate` and `JalaliDate` plus `Weekday`.

- `Weekday` & `WeekStart`
  - `Weekday::name(&self) -> LocalizedName`
  - `WeekStart::jalali_default() -> WeekStart` (returns `WeekStart::Saturday`)
  - `WeekStart::weekdays(&self) -> [Weekday; 7]`

- `DigitStyle` & Formatting
  - `DigitStyle::default()` -> `DigitStyle::Latin`
  - `format_digits(input: &str, style: DigitStyle) -> String`
  - `format_number(value: i32, style: DigitStyle) -> String`

- `DateError`
  - Implements `std::fmt::Display`, `std::error::Error`, `Debug`, `Clone`, `PartialEq`, `Eq`.
