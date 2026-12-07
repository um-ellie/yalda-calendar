# Feature Specification: Compact and Full-Screen Display Modes

**Feature Branch**: `007-compact-fullscreen-modes`

**Created**: 2026-12-07

**Status**: Draft

**Input**: User description: "Add two first-class display modes to Yalda Calendar, a compact inline mode and a full-screen mode, and add very short, easy ways to launch them."

## Clarifications

### Session 2026-12-07

- Q: How should relative month offsets avoid conflicting with `-3`? → A: Remove negative shorthand like `-2`; support `+N`, `prev [N]`, and `next [N]` (`N` defaults to `1`). `-3` means only previous, current, and next month.
- Q: How should conflicting mode, layout, or primary-calendar flags behave? → A: Last flag on the command line wins (for `-c`/`-f`/`-i`, `-d`/`-m`/`-s`, and `-g`/`-j`), and document this in `--help`.
- Q: What happens when full-screen or inline interactive mode is invoked while stdout is not a TTY? → A: Never start interactive modes; automatically fall back to non-interactive compact output.
- Q: What is the exact precedence for determining compact output width? → A: `-w N`, then real terminal width when stdout is a TTY, then `COLUMNS` environment variable, then `80`.
- Q: How should combined month + year targets and calendar detection work? → A: Support `<month> <year>` (e.g., `ycal 3 2027`, `ycal azar 1405`); month names select their own calendar regardless of primary setting, bare `1`–`12` follow primary calendar, and 4-digit years are detected by range (`1279`–`1479` Jalali, `1900`–`2100` Gregorian).
- Q: What are the concrete minimum terminal dimensions (columns × rows) for full-screen breakpoints? → A: Small `40×16`, Medium `90×28`, Very Large `160×40`; below `40×16` triggers the too-small fallback offer.
- Q: How should unknown keys or invalid values in the settings file be handled? → A: Print one short warning to `stderr` naming the key and file, ignore only that entry, and continue with defaults without crashing.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Quick Compact Calendar in Shell Scrollback (`ycal` / `-c`) (Priority: P1)

As a terminal user, I want to run `ycal` (or `yalda-calendar -c`) to print a compact, colorful dual-calendar directly into my normal terminal output without clearing the screen or entering an alternate screen, so I can glance at today's date and month grid in a fraction of a second and keep it visible in my shell scrollback or startup banner.

**Why this priority**: Instant, scrollback-friendly calendar lookup with minimal keystrokes is the core value of the "Quick access first" principle and delivers immediate daily utility on its own.

**Independent Test**: Run `ycal` and `yalda-calendar -c` in a TTY and in a pipe, at terminal widths from 24 columns to 120+ columns, with and without `NO_COLOR`, and verify instantaneous output, no alternate-screen or clear-screen escape sequences, accurate today highlight, and readable alignment without wrapping.

**Acceptance Scenarios**:

1. **Given** a user runs `ycal` with no arguments (and `default_mode` is unset), **When** the command executes, **Then** it prints today's month in compact mode directly to standard output without entering the alternate screen or clearing the terminal, highlights today in both calendars, and exits immediately with status 0.
2. **Given** various terminal widths (or `-w N`), **When** compact mode renders, **Then** it automatically selects `dual` (side-by-side Gregorian and Jalali grids, each with its own week start) when wide enough, `merged` (single grid showing both Gregorian and Jalali day numbers in each cell) at medium widths, and `single` (one calendar in the smallest footprint) on narrow terminals down to 24 columns—never wrapping or breaking box/grid alignment.
3. **Given** a user passes layout or primary-calendar flags (`-d`, `-m`, `-s`, `-g`, `-j`), **When** compact mode renders, **Then** the forced layout and primary calendar override the automatic width choice and user settings.
4. **Given** stdout is piped to another command or `NO_COLOR` is set, **When** compact mode renders, **Then** output contains zero ANSI color escape codes while preserving clean alignment and readability.
5. **Given** a user requests extras (`-e` for this month's events, `-t` for a one-line today summary, `-3` for previous/current/next months, `-y` for a whole-year view), **When** compact mode runs, **Then** those optional sections render cleanly using the shared theme, event data, and date logic.
6. **Given** a user specifies a target date or period using shorthand (`12`, `2027`, `3 2027`, `azar 1405`, `آذر`, `far`, `next`, `next 2`, `prev`, `prev 3`, `+1`, `+2`), **When** compact mode runs, **Then** it displays the requested month or year without requiring verbose subcommands or full ISO dates, with month names selecting their own calendar regardless of the primary calendar setting.
7. **Given** stdout is not a TTY (e.g., piped) or `-w N` is omitted, **When** compact mode determines output width, **Then** it resolves width in exact order: `-w N`, real terminal width (when stdout is a TTY), `COLUMNS` environment variable, or `80`.

---

### User Story 2 - Quick Launch Aliases, Combinable Flags, and Reorganized Help (Priority: P1)

As a terminal user, I want a short executable alias (`ycal`), single-letter combinable flags, short subcommand aliases, and a concise quick-start help screen, so every common calendar action takes only a few keystrokes while all existing commands continue to work unchanged.

**Why this priority**: Ergonomic launch shortcuts and deterministic precedence (flags > settings > defaults) are essential for making both compact and full-screen modes effortless from day one.

**Independent Test**: Invoke `ycal` and `yalda-calendar` with no arguments, combined flags (`ycal -3e`, `ycal -jy`), short aliases (`t`, `e`, `m`, `f`), existing commands (`today`, `convert`, `events`, `month`, `--json`, `--help`, `--version`), and varying `default_mode` settings, verifying expected mode selection, precedence, and help layout.

**Acceptance Scenarios**:

1. **Given** default settings, **When** the user runs `ycal` with no arguments, **Then** compact mode runs; **When** the user runs `yalda-calendar` with no arguments, **Then** full-screen mode runs.
2. **Given** the user sets `default_mode` to `full` or `compact` in the settings file, **When** either `ycal` or `yalda-calendar` is run with no mode flag, **Then** the configured `default_mode` applies to both executables, while `-f`/`--full`, `-c`/`--compact`, or `-i`/`--inline` always overrides it.
3. **Given** combined short flags such as `ycal -3e` or `ycal -jy` or short subcommand aliases (`t` for `today`, `e` for `events`, `m` for `month`, `f` for `full`), **When** invoked, **Then** all flags and aliases are parsed and applied consistently.
4. **Given** the user runs `ycal --help` or `yalda-calendar --help`, **When** help is printed, **Then** it opens with a brief "Quick Start" section of the most useful short commands followed by the full command/flag list (with `convert` listed last and last-flag-wins precedence documented), and `ycal --help` fits comfortably on a single standard terminal screen.
5. **Given** existing commands (`today`, `convert`, `events`, `month`, `--json`, `--help`, `--version`), **When** invoked via `yalda-calendar` or `ycal`, **Then** they behave identically to their existing specification.
6. **Given** mutually exclusive flags are passed on the same command line (such as `-c -f`, `-d -s`, or `-g -j`), **When** parsed, **Then** the last flag on the command line wins.
7. **Given** the user's settings file contains an unknown key or an invalid value, **When** any command runs, **Then** a single short warning naming the key and file path is printed to `stderr`, only that invalid entry is ignored, and execution continues using defaults without crashing.

---

### User Story 3 - Responsive Full-Screen Mode with Breakpoints & View Switching (Priority: P2)

As a terminal user exploring dates and events interactively, I want full-screen mode (`yalda-calendar` or `ycal -f`) to adapt cleanly to my terminal size using responsive layout breakpoints, let me switch views with single keys, and offer compact output if my terminal is too small for full-screen rendering.

**Why this priority**: Full-screen mode already exists as the rich interactive experience; making it responsive across terminal sizes with single-key view switching and graceful small-terminal fallback ensures a seamless experience across any window size.

**Independent Test**: Launch full-screen mode at large, medium, small, and below-minimum terminal dimensions, verify the corresponding layout breakpoints and small-terminal fallback offer, and press single-key shortcuts to switch between month, year, and upcoming events views.

**Acceptance Scenarios**:

1. **Given** full-screen mode is launched on a very large terminal (at least `160×40`), **When** it renders, **Then** it displays multiple months alongside the events panel and upcoming events list.
2. **Given** full-screen mode is launched on a medium terminal (at least `90×28` and below `160×40`), **When** it renders, **Then** it displays one month alongside the day details panel; on a small terminal (at least `40×16` and below `90×28`), **Then** it displays a single month with a footer only.
3. **Given** the terminal is below `40×16` (too small for even the smallest full-screen layout), **When** full-screen mode starts or the terminal is resized below `40×16`, **Then** the application offers to display the compact mode output instead of showing only a dead-end error message.
4. **Given** the user is in full-screen mode, **When** they press the single-key view shortcuts for month, year, or upcoming events, **Then** the active view switches immediately without multi-key menus.
5. **Given** stdout is not a TTY when full-screen mode is requested (via `-f`, `yalda-calendar` default, or `default_mode = "full"`), **When** the command runs, **Then** full-screen mode does not start and the program automatically falls back to non-interactive compact mode output.

---

### User Story 4 - Compact Interactive Mode (`-i` / `--inline`) (Priority: P3)

As a terminal user who wants to browse a few months without leaving my shell context, I want an inline interactive mode (`ycal -i` or `yalda-calendar -i`) that runs in roughly 10 to 12 lines inside normal terminal flow, supports familiar navigation keys, and leaves a clean final compact calendar in scrollback when I quit.

**Why this priority**: Inline interactive browsing combines the quick scrollback context of compact mode with interactive navigation, while remaining lower priority than non-interactive compact mode and responsive full-screen mode.

**Independent Test**: Launch `ycal -i` in a standard interactive TTY, navigate months with arrow keys, `h/j/k/l`, `n/p`, and `t`, then quit with `q` or `Esc` and verify that the terminal scrollback retains a clean final compact calendar without alternate-screen artifacts; also test in an unsupported/non-interactive environment to verify graceful fallback to compact mode.

**Acceptance Scenarios**:

1. **Given** an interactive terminal supporting inline cursor control, **When** the user runs `ycal -i` or `yalda-calendar --inline`, **Then** it renders an interactive calendar occupying roughly 10 to 12 lines within the normal terminal flow without entering the alternate screen.
2. **Given** compact interactive mode is active, **When** the user presses arrow keys, `h/j/k/l`, `n`/`p` (next/previous month), or `t` (today), **Then** the inline calendar updates in place to reflect the new selection or month.
3. **Given** the user presses `q` or `Esc` in compact interactive mode, **When** the session ends, **Then** it leaves a clean final compact calendar in scrollback and returns the shell prompt cleanly below it.
4. **Given** inline interactive rendering cannot be performed reliably on the current terminal (or stdout is not an interactive TTY), **When** `-i`/`--inline` is invoked, **Then** it falls back gracefully to printing the non-interactive compact mode output.

---

### Edge Cases

- **Very narrow terminals (< 24 columns)**: If the terminal width (or `-w N`) is below the minimum readable width for `single` layout (~24 columns), the tool MUST still avoid panics or infinite loops and emit a clear, concise notice or minimal fallback without crashing.
- **Gregorian month straddling two Jalali months**: In `dual`, `merged`, and `single` compact layouts, the title line MUST accurately show both Jalali month names (e.g., `Azar–Dey 1405`) when the displayed Gregorian month spans two Jalali months (and vice versa when Jalali is primary).
- **Persian text alignment**: Persian month names, weekday headers, and optional Persian digits MUST be positioned using terminal display width so multi-byte RTL characters never shift column borders or misalign day grids.
- **Ambiguous shorthand date arguments**: Bare numbers `1`–`12` MUST resolve as month numbers in the primary calendar; 4-digit numbers MUST resolve by range (`1279`–`1479` Jalali, `1900`–`2100` Gregorian); month names (English or Persian) MUST select their own calendar regardless of the primary calendar setting; negative numbers like `-2` MUST NOT be treated as relative offsets (users use `prev [N]`, `next [N]`, or `+N` instead, while `-3` strictly means 3-month view); out-of-range or unrecognized tokens (including a mismatched month name and year like `azar 2026` if incompatible, or an out-of-range year) MUST produce a short, friendly error on `stderr` and exit non-zero.
- **Conflicting mode, layout, or calendar flags**: If multiple mutually exclusive flags are passed in a group (`-c`/`-f`/`-i`, `-d`/`-m`/`-s`, or `-g`/`-j`), the last flag on the command line MUST win, and this behavior MUST be documented in `--help`.
- **Non-TTY / Piped invocation of interactive modes**: When stdout is not a TTY, `-f`, `-i`, or `default_mode = "full"` MUST NEVER enter raw/alternate-screen mode and MUST automatically fall back to non-interactive compact output.
- **Invalid or unknown settings entries**: Unknown keys or invalid values in the settings file MUST emit one short warning to `stderr` naming the key and file, ignore only that entry, and fall back to defaults without crashing.
- **Combined flags with `-w N`**: Combined flags like `-3e` or `-jy` MUST parse cleanly; `-w` requires its numeric width argument and rejects non-numeric or zero/negative widths with a friendly error.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST provide two executables/command names pointing to the same program: `yalda-calendar` and `ycal`.
- **FR-002**: When invoked with no mode flag and no subcommand, `ycal` MUST default to compact mode and `yalda-calendar` MUST default to full-screen mode, unless overridden by the `default_mode` setting (`compact` or `full`).
- **FR-003**: System MUST enforce strict configuration precedence: command-line flags ALWAYS override user settings, and user settings ALWAYS override built-in defaults.
- **FR-004**: Compact mode (`-c` / `--compact`, or `ycal` default) MUST print directly to normal stdout without entering the alternate screen or clearing the terminal, and exit immediately.
- **FR-005**: Compact mode MUST share the exact same date-conversion logic, event data, central theme palette, Persian/Latin digit setting, and color degradation rules (truecolor, 256-color, 16-color, monochrome, `NO_COLOR`, and zero ANSI codes when stdout is piped) as full-screen mode.
- **FR-006**: Compact mode MUST support three layouts—`dual` (two side-by-side grids with respective week starts), `merged` (one grid with both Gregorian and Jalali day numbers per cell), and `single` (one calendar in minimal footprint)—automatically selected from the resolved output width (`-w N` > real TTY terminal width > `COLUMNS` environment variable > `80`), remaining readable down to 24 columns for `single`, and overridable via `-d`, `-m`, and `-s`.
- **FR-007**: Compact mode MUST display a title line with month names and years in both calendars (handling straddling months accurately) and highlight today in both calendars.
- **FR-008**: Compact mode MUST support optional extras, off by default: `-e` (this month's events below the grid), `-t` (one-line today summary above the grid), `-3` (previous, current, and next months), and `-y` (whole-year view).
- **FR-009**: Compact mode and month/year commands MUST accept shorthand target arguments: bare month numbers (`1`–`12` in primary calendar), bare 4-digit years (`1279`–`1479` Jalali, `1900`–`2100` Gregorian), English or Persian month names (full or abbreviated, selecting their own calendar regardless of primary setting), combined `<month> <year>` pairs (e.g., `3 2027`, `azar 1405`), `next [N]`, `prev [N]` (`N` defaults to `1`), and positive offsets (`+N`). Negative shorthands like `-2` MUST NOT be used as offsets.
- **FR-010**: Primary calendar MUST be selectable via `-g` (Gregorian) and `-j` (Jalali) flags and via user settings, with flags overriding settings.
- **FR-011**: System MUST support combinable single-letter flags (e.g., `-3e`, `-jy`), `-w N` to force output width, `-f`/`--full`, `-c`/`--compact`, `-i`/`--inline`, and short subcommand aliases `t` (`today`), `e` (`events`), `m` (`month`), and `f` (`full`). When mutually exclusive flags (`-c`/`-f`/`-i`, `-d`/`-m`/`-s`, `-g`/`-j`) appear on the same command line, the last flag MUST win.
- **FR-012**: All existing commands (`today`, `convert`, `events`, `month`, `--json`, `--help`, `--version`) MUST remain functional and backward-compatible.
- **FR-013**: `--help` output MUST be reorganized to start with a concise "Quick Start" section followed by the full command/flag reference (documenting last-flag-wins precedence, with `convert` listed last); `ycal --help` MUST fit on one standard terminal screen (≤ 24 lines).
- **FR-014**: Full-screen mode MUST adapt to terminal size using concrete breakpoints—Very Large (`>= 160×40`: multi-month + events + upcoming), Medium (`>= 90×28`: single month + day details), and Small (`>= 40×16`: single month + footer)—support single-key switching between month, year, and upcoming events views, and offer compact mode output when the terminal is below `40×16`.
- **FR-015**: Compact interactive mode (`-i` / `--inline`) MUST operate in ~10–12 lines within normal terminal flow using the same navigation keys (arrows, `h/j/k/l`, `n`/`p`, `t`, `q`/`Esc`), leave a clean final compact calendar in scrollback on exit, and fall back to non-interactive compact mode when inline interactive rendering is unsupported. Whenever stdout is not a TTY, neither full-screen nor inline interactive mode may start; both MUST automatically fall back to non-interactive compact output.
- **FR-016**: Settings file MUST support configurable defaults for `default_mode`, `layout`, `primary_calendar`, `week_start`, `show_events`, and `persian_digits`. If the settings file contains an unknown key or an invalid value, the application MUST print one short warning to `stderr` naming the key and the file, ignore only that entry, and continue with defaults without crashing.

### Key Entities *(include if feature involves data)*

- **DisplayMode**: The active execution mode (`Compact`, `FullScreen`, `CompactInteractive`).
- **CompactLayout**: The compact grid arrangement (`Auto`, `Dual`, `Merged`, `Single`).
- **PrimaryCalendar**: Which calendar leads titles, ordering, and shorthand number interpretation (`Gregorian`, `Jalali`).
- **UserSettings**: Persistent user preferences loaded from the configuration directory (`default_mode`, `layout`, `primary_calendar`, `week_start`, `show_events`, `persian_digits`), always subordinate to CLI flags.
- **DateTarget**: Parsed shorthand or explicit period target (`Today`, `Month(year, month)`, `Year(year)`, `RelativeOffset(n)`).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Compact mode executes and prints in under 30 milliseconds on a standard desktop/laptop machine.
- **SC-002**: Compact mode emits 0 alternate-screen or clear-screen sequences, and 0 ANSI color codes when piped or when `NO_COLOR` is set.
- **SC-003**: Across tested widths from 24 columns upward, 100% of compact snapshots (`dual`, `merged`, `single`, Gregorian-primary, Jalali-primary, and straddling-month cases) render with zero line wrapping and exact column alignment.
- **SC-004**: `ycal --help` fits within 24 lines so it is readable on a single standard terminal screen without scrolling.
- **SC-005**: The same date, events, and theme colors appear identically across compact mode, compact interactive mode, and full-screen mode.
- **SC-006**: 100% of existing CLI commands (`today`, `convert`, `events`, `month`, `--json`, `--help`, `--version`) and full-screen keybindings continue to pass all existing acceptance criteria.

## Assumptions

- **Out of Scope**: New calendar events, new color themes, personal user events, shell completion scripts, and man pages are excluded from this specification.
- **Executable Alias**: `ycal` and `yalda-calendar` are distributed/invoked as two command names for the same program (e.g., via symlink or dual binary target), inspecting the invoked program name to determine the default mode when `default_mode` is not set in settings.
- **Year vs. Month Shorthand**: Bare integers `1`–`12` are treated as month numbers in the primary calendar for the current year; 4-digit integers in `1279`–`1479` are treated as Jalali years and `1900`–`2100` as Gregorian years.
- **Standard Terminal Screen for Help**: "One screen" for `ycal --help` assumes a standard 80×24 terminal.
