# Data Model: Compact and Full-Screen Display Modes

**Feature**: `007-compact-fullscreen-modes`  
**Date**: 2026-12-07

## Core Types & Entities

### 1. `DisplayMode`
Represents the resolved execution mode for the invocation:
- `Compact`: Non-interactive, scrollback-friendly stdout rendering; exits immediately.
- `FullScreen`: Rich interactive TUI using the alternate screen and restoring on exit.
- `CompactInteractive`: Inline interactive mode (~10–12 lines in normal terminal flow), falling back to `Compact` when stdout is not a TTY or inline cursor control is unavailable.

### 2. `CompactLayout`
Represents the compact calendar grid arrangement:
- `Auto`: Chosen dynamically from resolved output width (`Dual` if `width >= 48`, `Merged` if `width >= 36`, else `Single`).
- `Dual`: Two side-by-side month grids (Gregorian and Jalali), each aligned to its own week start.
- `Merged`: Single grid where each day cell displays both Gregorian and Jalali day numbers.
- `Single`: Single primary calendar grid in the smallest footprint (readable down to 24 columns).

### 3. `PrimaryCalendar` (maps to existing `CalendarMode`)
- `GregorianPrimary` (`-g` / `"gregorian"`): Gregorian leads titles, `dual` left-hand grid, `single` grid, and bare `1`–`12` month numbers.
- `JalaliPrimary` (`-j` / `"jalali"`): Jalali leads titles, `dual` left-hand grid, `single` grid, and bare `1`–`12` month numbers.

### 4. `AppSettings` (unified `settings.toml`)
Loaded from `$XDG_CONFIG_HOME/yalda-calendar/settings.toml` (or `$HOME/.config/yalda-calendar/settings.toml`):
- `default_mode: Option<DisplayMode>` (`"compact"` or `"full"`; overrides binary-name default)
- `layout: Option<CompactLayout>` (`"auto"`, `"dual"`, `"merged"`, `"single"`)
- `primary_calendar: Option<CalendarMode>` (`"gregorian"`, `"jalali"`)
- `week_start: Option<Weekday>` (e.g., `"monday"`, `"saturday"`, `"sunday"`, ...)
- `show_events: Option<bool>` (default `false`)
- `persian_digits: Option<bool>` (default `false`)
- `theme: Option<String>` (existing theme name, default `"pastel-bloom"`)
- `theme_overrides: BTreeMap<String, String>` (existing per-role overrides)

**Validation & Fault Tolerance**:
- Unknown top-level keys emit one short warning to `stderr` naming the key and file path and are ignored.
- Invalid values for any key emit one short warning to `stderr` naming the key and file path and fall back to that key's default; valid sibling keys remain preserved.

### 5. `DateTarget`
Parsed shorthand or explicit target for compact/month/year commands:
- `Current`: Today's month (or current year if `-y` is set).
- `Month { calendar: CalendarMode, year: i32, month: u8 }`: Specific month (e.g. `ycal 3 2027`, `ycal azar 1405`, `ycal 12`).
- `Year { calendar: CalendarMode, year: i32 }`: Specific year (e.g. `ycal 2027`, `ycal 1405`), implies whole-year view when appropriate or 12 months of that year.
- `RelativeMonths(i32)`: Relative offset from current month (`next [N]` → `+N`, `prev [N]` → `-N`, `+N` → `+N`; `N` defaults to `1`).

### 6. `CompactOptions`
Resolved options after applying `CLI flags > AppSettings > Built-in defaults`:
- `layout: CompactLayout`
- `primary_calendar: CalendarMode`
- `week_start_override: Option<Weekday>`
- `persian_digits: bool`
- `show_events: bool` (`-e` or `settings.show_events`)
- `show_today_line: bool` (`-t`)
- `three_months: bool` (`-3`)
- `whole_year: bool` (`-y`)
- `width_override: Option<u16>` (`-w N`)
- `target: DateTarget`

### 7. `FullScreenBreakpoint`
Computed from `(terminal_width, terminal_height)`:
- `TooSmall`: `width < 40 || height < 16`
- `Small`: `40..90` width or `16..28` height (when `>= 40×16`)
- `Medium`: `>= 90×28` and `< 160×40`
- `VeryLarge`: `>= 160×40`
