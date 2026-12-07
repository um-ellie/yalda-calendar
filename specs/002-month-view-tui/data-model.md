# Data Model: Terminal Month View

**Feature**: `002-month-view-tui` | **Date**: 2026-12-07

## Entities & Value Objects

### 1. `CalendarMode`
- **Variants**:
  - `GregorianPrimary` *(default)* — Gregorian month grid with secondary Jalali day numbers.
  - `JalaliPrimary` — Jalali month grid (starting Saturday) with secondary Gregorian day numbers.
- **Transitions**: `toggle()` switches `GregorianPrimary ↔ JalaliPrimary`, preserving the viewed anchor month (e.g., midpoint or first day of the current viewed month mapped to the target calendar).

### 2. `OutOfMonthDisplay`
- **Variants**:
  - `Dimmed` *(default)* — Render leading/trailing adjacent-month cells dimmed.
  - `Hidden` — Render leading/trailing adjacent-month cells blank.

### 3. `ViewSettings`
- **Fields**:
  - `gregorian_week_start: WeekStart` — `Sunday` *(default)* or `Monday` (clamped if `Saturday` is passed for Gregorian).
  - `gregorian_weekends: Vec<Weekday>` — Default `[Saturday, Sunday]`.
  - `jalali_weekends: Vec<Weekday>` — Default `[Friday]`.
  - `out_of_month: OutOfMonthDisplay` — Default `Dimmed`.
  - `digit_style: DigitStyle` — Default `Latin`.

### 4. `DayCell`
- **Fields**:
  - `dual: Option<DualDate>` — `None` only if an adjacent-month cell falls outside `1900-01-01..=2100-12-31`.
  - `in_current_month: bool` — `true` for days of the focused month, `false` for leading/trailing days.
  - `is_today: bool` — `true` if `dual` matches today's local date.
  - `is_weekend: bool` — `true` if `dual.weekday` is in the active mode's configured weekend list.

### 5. `MonthHeader`
- **Fields**:
  - `primary_title: String` — e.g. `"December 2026"` or `"آذر ۱۴۰۵ (Azar 1405)"`.
  - `secondary_overlap: String` — Overlapping month(s) and year(s) in the secondary calendar, e.g. `"Azar - Dey 1405 (آذر - دی)"` or `"Nov - Dec 2026"`.

### 6. `MonthGrid`
- **Fields**:
  - `mode: CalendarMode`
  - `header: MonthHeader`
  - `weekdays: [Weekday; 7]` — Column headers ordered by active `WeekStart`.
  - `weeks: Vec<[DayCell; 7]>` — 4 to 6 rows covering the active month.

### 7. `AppState`
- **Fields**:
  - `mode: CalendarMode`
  - `focus_gregorian: (i32, u8)` — Active `(year, month)` when in `GregorianPrimary` (`1900..=2100`, `1..=12`).
  - `focus_jalali: (i32, u8)` — Active `(year, month)` when in `JalaliPrimary` (clamped to `1278-10..=1479-10`).
  - `today: DualDate` — Today's local date.
  - `settings: ViewSettings`
  - `should_quit: bool`
