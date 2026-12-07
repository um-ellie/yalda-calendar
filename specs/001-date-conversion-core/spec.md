# Feature Specification: Dual-Calendar Date Conversion Core

**Feature Branch**: `001-date-conversion-core`

**Created**: 2026-12-07

**Status**: Draft

**Input**: User description: "Build the date-conversion core of Yalda Calendar, with no user interface yet."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Bidirectional Date Conversion (Priority: P1)

As a person who lives with both the Gregorian and the Jalali calendars, I want any date within the supported range (1900–2100 Gregorian and its corresponding Jalali span of approximately 1279–1479) to convert accurately in both directions, so that I never have to convert dates in my head or rely on an external website.

**Why this priority**: Accurate bidirectional conversion is the foundational capability of Yalda Calendar; every other calendar feature depends on it.

**Independent Test**: Can be fully tested headlessly without any terminal by converting known anchor dates in both directions and verifying lossless round-trip conversion for every day across the entire 1900–2100 Gregorian range.

**Acceptance Scenarios**:

1. **Given** the Gregorian date `2025-03-21`, **When** converted to Jalali, **Then** the result is `1 Farvardin 1404` (`1404-01-01`).
2. **Given** the Gregorian date `2026-03-21`, **When** converted to Jalali, **Then** the result is `1 Farvardin 1405` (`1405-01-01`).
3. **Given** the Jalali date `30 Esfand 1403` (`1403-12-30`), **When** converted to Gregorian, **Then** the result is `2025-03-20`.
4. **Given** the Gregorian date `2026-12-07`, **When** converted to Jalali, **Then** the result is `16 Azar 1405` (`1405-09-16`).
5. **Given** any valid Gregorian date from `1900-01-01` through `2100-12-31`, **When** converted to Jalali and then converted back to Gregorian, **Then** the resulting Gregorian date is identical to the original date.

---

### User Story 2 - Calendar Metadata, Month Lengths, Weekdays, and Validation (Priority: P1)

As a user of both calendars, I want the system to know the exact length of every Gregorian and Jalali month (including leap years in both systems), identify the weekday of any date, and reject invalid or out-of-range dates with clear errors, so that impossible dates never produce silent wrong results.

**Why this priority**: Month lengths, leap-year rules, weekday calculation, and strict input validation are inseparable from reliable date math and prevent silent miscalculations.

**Independent Test**: Can be tested headlessly by querying month lengths for leap and non-leap years, checking weekdays on known dates, and submitting invalid dates (such as `31 Mehr`, `30 Esfand 1404`, or `29 Feb 2025`) to confirm clear error responses.

**Acceptance Scenarios**:

1. **Given** Jalali year `1403` (a leap year), **When** querying the length of Esfand, **Then** the length is `30` days; **Given** Jalali year `1404` (a common year), **When** querying the length of Esfand, **Then** the length is `29` days.
2. **Given** Gregorian leap years (e.g., `2024`, `2000`) and non-leap years (e.g., `1900`, `2025`, `2100`), **When** querying the length of February, **Then** the length is `29` for leap years and `28` for non-leap years.
3. **Given** an invalid date such as `31 Mehr 1404`, `30 Esfand 1404`, `30 Bahman` vs `31 Tir`, or `2025-02-29`, **When** constructing or converting the date, **Then** the operation fails with a clear, descriptive error rather than wrapping or approximating.
4. **Given** any valid date in either calendar, **When** querying its weekday, **Then** the exact day of the week is returned (e.g., `2026-12-07` / `16 Azar 1405` is Monday).

---

### User Story 3 - Localized Names, Week-Start Settings, Today, and Digit Formatting (Priority: P2)

As a bilingual user, I want English and Persian names for Jalali months and weekdays, configurable week-start rules (Saturday for Jalali; Sunday or Monday for Gregorian), "today" in both calendars from the system's local date, and optional Persian digit formatting with Latin digits as the default, so that dates can be presented naturally in either convention.

**Why this priority**: Once conversion and validation are exact, localization metadata, week-start preferences, local "today" lookup, and digit formatting make the date core ready for any display layer.

**Independent Test**: Can be tested headlessly by retrieving English/Persian month and weekday names, ordering weekdays under Saturday/Sunday/Monday start settings, formatting numbers in Latin (default) and Persian digits, and resolving "today" against the system local date.

**Acceptance Scenarios**:

1. **Given** any Jalali month (1–12) or weekday (Saturday–Friday), **When** requesting its display names, **Then** both its English transliterated name and its Persian script name are provided side by side.
2. **Given** the week-start setting, **When** ordering a 7-day week for the Jalali calendar, **Then** the week starts on Saturday; **When** ordering a 7-day week for the Gregorian calendar, **Then** the week starts on either Sunday or Monday according to the setting.
3. **Given** the number `1405`, **When** formatted with default settings, **Then** it renders with Latin digits (`1405`); **When** Persian digit formatting is enabled, **Then** it renders with Persian digits (`۱۴۰۵`).
4. **Given** the system's local clock date, **When** requesting "today", **Then** the corresponding Gregorian date and Jalali date are both returned accurately.

---

### Edge Cases

- **Jalali leap-year cycle boundaries**: Transitioning from `30 Esfand 1403` to `1 Farvardin 1404` (`2025-03-20` to `2025-03-21`), and from `29 Esfand 1404` to `1 Farvardin 1405` (`2026-03-20` to `2026-03-21`).
- **Gregorian century non-leap years**: `1900` and `2100` are NOT Gregorian leap years (February has 28 days), whereas `2000` IS a Gregorian leap year (February has 29 days).
- **Supported range boundaries**: Dates immediately at the start (`1900-01-01`) and end (`2100-12-31`) of the supported range convert cleanly; dates outside `1900–2100` Gregorian (and their equivalent Jalali bounds) are rejected with an explicit out-of-range error rather than approximated silently.
- **Invalid calendar components**: Month `0` or `13`, day `0`, day `31` in months 7–11 of Jalali, day `30` in Esfand of a non-leap year, or day `29` in February of a non-leap year all return clear validation errors.
- **Headless execution**: All capabilities operate without a terminal, TTY, or graphical environment.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST convert any valid Gregorian date in the range `1900-01-01` through `2100-12-31` to its exact Jalali date.
- **FR-002**: The system MUST convert any valid Jalali date corresponding to the supported Gregorian range (`1900-01-01` through `2100-12-31`) back to its exact Gregorian date.
- **FR-003**: The system MUST accurately determine leap years and month lengths for every month in both calendars:
  - Jalali months 1–6 (Farvardin through Shahrivar): 31 days.
  - Jalali months 7–11 (Mehr through Bahman): 30 days.
  - Jalali month 12 (Esfand): 30 days in a Jalali leap year, 29 days in a common year.
  - Gregorian months: standard lengths including 29 days in February during Gregorian leap years (divisible by 4, except centuries not divisible by 400).
- **FR-004**: The system MUST reject invalid dates (out-of-range month, out-of-range day for the given month/year) and dates outside the supported range with clear, descriptive errors instead of silently clamping or approximating.
- **FR-005**: The system MUST compute the exact weekday for any valid date in either calendar.
- **FR-006**: The system MUST provide both English and Persian names for all 12 Jalali months (Farvardin, Ordibehesht, Khordad, Tir, Mordad, Shahrivar, Mehr, Aban, Azar, Dey, Bahman, Esfand) and all 7 weekdays.
- **FR-007**: The system MUST support week-start ordering where the Jalali calendar week starts on Saturday, and the Gregorian calendar week can be configured to start on either Sunday or Monday.
- **FR-008**: The system MUST determine "today" in both Gregorian and Jalali calendars using the system's local date.
- **FR-009**: The system MUST support formatting numeric date values with Latin digits by default (`0`–`9`) and Persian digits (`۰`–`۹`) as an optional display setting.
- **FR-010**: The date-conversion core MUST operate completely independently of any terminal or user interface, and MUST NOT include any visual output, event data, or holiday data.

### Key Entities

- **Gregorian Date**: A calendar date defined by year (1900–2100), month (1–12), and day (1–month length).
- **Jalali Date**: A Solar Hijri calendar date defined by year, month (1–12), and day (1–month length), paired with its exact Gregorian equivalent.
- **Weekday & Week-Start Configuration**: The seven days of the week with English and Persian names, plus a week-start preference (Saturday fixed for Jalali; Sunday or Monday selectable for Gregorian).
- **Digit Format Preference**: A display option selecting Latin digits (default) or Persian digits for numeric rendering.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: All four constitutional anchor dates (`1 Farvardin 1404` = `2025-03-21`, `1 Farvardin 1405` = `2026-03-21`, `30 Esfand 1403` = `2025-03-20`, `16 Azar 1405` = `2026-12-07`) convert with 100% accuracy in both directions.
- **SC-002**: Exhaustive round-trip conversion (Gregorian → Jalali → Gregorian) succeeds with zero discrepancies across 100% of the 73,414 days in `1900-01-01` through `2100-12-31`.
- **SC-003**: All invalid date test cases (invalid month, invalid day for month, non-leap Esfand 30, non-leap Feb 29, out-of-range years) are rejected with explicit errors in 100% of cases.
- **SC-004**: The entire date-conversion test suite executes headlessly without a terminal attached and completes in under 1 second.

## Assumptions

- **A-001**: The supported date range is anchored to `1900-01-01` through `2100-12-31` Gregorian (approximately `1278-10-11` through `1479-10-10` Jalali); dates outside this span are explicitly out of scope and rejected rather than approximated.
- **A-002**: Gregorian month names (when needed by consumers) follow standard English naming; localized English/Persian naming is explicitly required for all 12 Jalali months and all 7 weekdays.
- **A-003**: Visual rendering (colors, box drawing, TUI layout), configuration file persistence, and calendar events/holidays are out of scope for this specification and will be addressed in subsequent features.
- **A-004**: The Jalali calendar arithmetic follows the official Iranian Solar Hijri calendar rules (vernal equinox-based / 2820-year or exact astronomical/reference-table alignment verified over 1900–2100).
