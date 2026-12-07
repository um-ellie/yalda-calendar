# Data Model: Cultural & Holiday Calendar Events

**Feature**: `003-calendar-events` | **Date**: 2026-12-07

## Entities & Value Objects

### 1. `EventCategory`
- **Variants**:
  - `IranianFestival` (`"iranian_festival"`) — Ancient and cultural Iranian festivals.
  - `GregorianHoliday` (`"gregorian_holiday"`) — Standard Gregorian/US holidays and observances.
  - `SeasonMarker` (`"season_marker"`) — Jalali season starts and astronomical equinoxes/solstices.

### 2. `ComputedRule`
- **Variants**:
  - `EasterSunday` (`"easter_sunday"`)
  - `ChaharshanbeSuri` (`"chaharshanbe_suri"`)
  - `MarchEquinox` (`"march_equinox"`)
  - `JuneSolstice` (`"june_solstice"`)
  - `SeptemberEquinox` (`"september_equinox"`)
  - `DecemberSolstice` (`"december_solstice"`)

### 3. `DateRule`
- **Variants**:
  - `FixedJalali { month: u8, day: u8 }`
  - `FixedGregorian { month: u8, day: u8 }`
  - `NthWeekdayGregorian { month: u8, weekday: Weekday, nth: u8 }` (`nth` in `1..=5`)
  - `LastWeekdayGregorian { month: u8, weekday: Weekday }`
  - `Computed { rule: ComputedRule }`

### 4. `CalendarEvent`
- **Fields**:
  - `name_en: String` — Non-empty English name.
  - `name_fa: Option<String>` — Persian script name (required/present for Jalali events).
  - `description: String` — Non-empty short description.
  - `category: EventCategory`
  - `rule: DateRule`

### 5. `EventOccurrence`
- **Fields**:
  - `date: DualDate`
  - `event: CalendarEvent`

### 6. `EventLoadReport`
- **Fields**:
  - `events: Vec<CalendarEvent>` — Valid events successfully loaded.
  - `warnings: Vec<String>` — Friendly, non-fatal error messages for any malformed file or entry.
