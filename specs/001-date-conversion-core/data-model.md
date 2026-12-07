# Data Model: Dual-Calendar Date Conversion Core

**Feature**: `001-date-conversion-core` | **Date**: 2026-12-07

## Entities & Value Objects

### 1. `GregorianDate`
- **Fields**:
  - `year: i32` — Gregorian year, valid range `1900..=2100`.
  - `month: u8` — Month of year, valid range `1..=12`.
  - `day: u8` — Day of month, valid range `1..=days_in_gregorian_month(year, month)`.
- **Validation Rules**:
  - Rejects `year < 1900 || year > 2100` with `DateError::OutOfRange`.
  - Rejects `month < 1 || month > 12` with `DateError::InvalidMonth`.
  - Rejects `day < 1 || day > month_length` with `DateError::InvalidDay`.
- **Leap Year Rule**:
  - `(year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)`.

### 2. `JalaliDate`
- **Fields**:
  - `year: i32` — Solar Hijri year, valid within the span corresponding to `1900-01-01..=2100-12-31` (`1278-10-11` through `1479-10-10`).
  - `month: u8` — Month of year, valid range `1..=12`.
  - `day: u8` — Day of month, valid range `1..=days_in_jalali_month(year, month)`.
- **Validation Rules**:
  - Rejects `month < 1 || month > 12` with `DateError::InvalidMonth`.
  - Rejects `day < 1 || day > month_length` with `DateError::InvalidDay`.
  - Rejects dates whose Gregorian equivalent falls outside `1900-01-01..=2100-12-31` with `DateError::OutOfRange`.
- **Leap Year Rule**:
  - 33-year cycle: `year.rem_euclid(33)` in `{1, 5, 9, 13, 17, 22, 26, 30}` (documented for `1278..=1479`).
- **Month Lengths**:
  - Months `1..=6` (Farvardin–Shahrivar): `31` days.
  - Months `7..=11` (Mehr–Bahman): `30` days.
  - Month `12` (Esfand): `30` days if leap year, `29` days otherwise.

### 3. `LocalizedName`
- **Fields**:
  - `en: &'static str` — English name / transliteration.
  - `fa: &'static str` — Persian script name.
- **Used For**:
  - All 12 Jalali months (`Farvardin` / `فروردین` through `Esfand` / `اسفند`).
  - All 7 weekdays (`Saturday` / `شنبه` through `Friday` / `جمعه`).

### 4. `Weekday` & `WeekStart`
- **`Weekday` enum**: `Saturday`, `Sunday`, `Monday`, `Tuesday`, `Wednesday`, `Thursday`, `Friday`.
- **`WeekStart` enum**:
  - `Saturday` (fixed convention for Jalali calendar)
  - `Sunday` (Gregorian option)
  - `Monday` (Gregorian option)
- **Operations**:
  - Compute `Weekday` from any `GregorianDate` or `JalaliDate` via `JDN`.
  - Produce the ordered 7-element `[Weekday; 7]` sequence for a given `WeekStart`.

### 5. `DigitStyle`
- **`DigitStyle` enum**:
  - `Latin` *(default)* — `'0'..='9'`
  - `Persian` — `'۰'..='۹'` (`U+06F0..=U+06F9`)

### 6. `DateError`
- **Variants**:
  - `OutOfRange { ... }` — Date falls outside `1900-01-01..=2100-12-31` (or equivalent Jalali bounds).
  - `InvalidMonth { month: u8 }` — Month not in `1..=12`.
  - `InvalidDay { year: i32, month: u8, day: u8, max_day: u8 }` — Day not in `1..=max_day`.

## Relationships

- `GregorianDate` ↔ `JDN (i32)` ↔ `JalaliDate`: Exact 1-to-1 bijection across all 73,414 days in `1900-01-01..=2100-12-31`.
- `DualDate { gregorian: GregorianDate, jalali: JalaliDate, weekday: Weekday }`: Returned by `today()` and conversion helpers so callers have both representations together.
