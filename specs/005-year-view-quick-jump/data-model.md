# Data Model: Year Overview & Quick Date Jumping

**Feature**: `005-year-view-quick-jump`  
**Date**: 2026-12-07

## Entities

### 1. `YearGrid` (`src/calendar/grid.rs`)
Pure, terminal-independent 12-month overview structure.

| Field | Type | Constraints / Description |
|-------|------|---------------------------|
| `mode` | `CalendarMode` | Active primary calendar (`GregorianPrimary` or `JalaliPrimary`) |
| `year` | `i32` | Primary year (`1900..=2100` for Gregorian; `1278..=1479` for Jalali) |
| `months` | `Vec<MonthGrid>` | Exactly 12 `MonthGrid` entries (`month 1..=12`), built via `MonthGrid::build_gregorian` / `MonthGrid::build_jalali` |

### 2. `ViewMode` (`src/tui/state.rs`)
Top-level active screen state replacing `show_upcoming: bool`.

| Variant | Description |
|---------|-------------|
| `Month` | Default month grid + selected-day detail panel |
| `Year` | 12-month compact mini-month grid overview |
| `Upcoming` | 60-day chronological upcoming events list |

### 3. `JumpPrompt` (`src/tui/state.rs`)
Interactive overlay prompt state when active (`Option<JumpPrompt>`).

| Field | Type | Constraints / Description |
|-------|------|---------------------------|
| `kind` | `JumpPromptKind` | `Date { target_calendar: CalendarMode }` or `Event` |
| `input` | `String` | Current user-entered text buffer |
| `error` | `Option<String>` | Friendly validation or "no match" message shown inside the prompt |

### 4. `DateJumpTarget` (parsed from user input)
Validated output of parsing a "Go to Date" string.

| Rule | Description |
|------|-------------|
| Format | Optional `g:` / `j:` prefix (case-insensitive) followed by `YYYY-MM-DD` or `YYYY/MM/DD` |
| Calendar | Explicit prefix overrides prompt `target_calendar`; otherwise uses `target_calendar` |
| Range & Validity | Validated via `GregorianDate::new` or `JalaliDate::new` + `1900-01-01..=2100-12-31` bounds check; returns `DualDate` or friendly `String` error |
