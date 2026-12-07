# Contract: View Switching, Year Navigation, & Quick-Jump Prompts

**Feature**: `005-year-view-quick-jump`

## Keyboard Shortcuts

### Global / Month View
- `y`: Switch to Year Overview (focused on the current primary month)
- `u`: Toggle 60-day Upcoming Events List
- `g`: Open "Go to Date" prompt
- `/`: Open "Go to Event" search prompt
- `Tab` / `m`: Toggle primary calendar mode (`Gregorian` <-> `Jalali`)
- `t`: Jump to Today
- `q` / `Esc`: Quit (or return to Month View from Year/Upcoming)

### Year Overview (`ViewMode::Year`)
- `←` / `h`, `→` / `l`: Move focused month `-1` / `+1` (wrapping across year boundary within supported range)
- `↑` / `k`, `↓` / `j`: Move focused month up/down by one grid row (`±column_count`, clamped/wrapped within `1..=12`)
- `[` / `]`: Previous / Next year (clamped to supported range)
- `Enter`: Open focused month in `ViewMode::Month` (selecting day 1, or today if today falls in that month)
- `y` / `Esc`: Return to `ViewMode::Month`

### Quick-Jump Prompts (`Go to Date` / `Go to Event`)
- Printable characters: Append to input buffer (clears prior error)
- `Backspace`: Delete last character
- `Tab` (Date prompt only): Toggle target calendar (`Gregorian` <-> `Jalali`)
- `Enter`: Submit and jump to resolved `DualDate` in `ViewMode::Month` (or display friendly `error` inside prompt)
- `Esc`: Cancel prompt without changing selection

## Go-to-Date Input Examples
- `2027-03-21` (with Gregorian active) → `2027-03-21` / `1 Farvardin 1406`
- `j:1406-01-01` → `1 Farvardin 1406` / `2027-03-21` (regardless of active mode)
- `g:2026-12-21` → `2026-12-21` / `30 Azar 1405`
- `1405-12-30` (Jalali) → Friendly error: `"Invalid Jalali date (1405 is not a leap year, or day out of range)"`
- `1850-01-01` → Friendly error: `"Date out of supported range (1900-01-01 to 2100-12-31)"`

## Go-to-Event Input Examples
- `nowruz` → Next occurrence of Nowruz on or after today
- `یلدا` → Next occurrence of Yalda Night (`شب یلدا`) on or after today
- `easter` → Next occurrence of movable Easter Sunday on or after today
- `nonexistent` → Friendly message: `"No upcoming event matching 'nonexistent'"`
