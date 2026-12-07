# Feature Specification: Non-Interactive CLI One-Shot Mode

**Feature Branch**: `006-cli-oneshot-mode`

**Created**: 2026-12-07

**Status**: Draft

**Input**: User description: "Add a non-interactive command-line mode to Yalda Calendar so it can be used in scripts and prompts."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Quick Date & Conversion Commands (`today` and `convert`) (Priority: P1)

As a terminal user or script author, I want to run `yalda-calendar today` or `yalda-calendar convert <date>` without opening the full interactive interface, so I can inspect today's dual date or convert any Gregorian/Jalali date directly in my shell, prompt, or script.

**Why this priority**: Checking today's date and converting dates between calendars are the most frequent one-shot terminal tasks and form the foundation for piped/scripted CLI usage.

**Independent Test**: Run `yalda-calendar today` and `yalda-calendar convert` in both a TTY and a non-TTY pipe, with human-readable text and JSON output, and verify exact date conversions, zero ANSI escape codes when piped, and exit code 0 on success / non-zero on invalid input.

**Acceptance Scenarios**:

1. **Given** a terminal or non-TTY pipe, **When** the user runs `yalda-calendar today`, **Then** it prints today's date in both Gregorian and Jalali calendars on a single pretty line (colored on a TTY unless `NO_COLOR` is set, plain text with zero escape codes when piped) and exits with code 0.
2. **Given** an explicit source calendar and date (e.g., `yalda-calendar convert --jalali 1405-09-16` or `yalda-calendar convert --gregorian 2026-12-07`), **When** the command runs, **Then** it prints the exact converted dual date matching the date-conversion core and exits with code 0.
3. **Given** an invalid date, ambiguous/missing calendar specification, or out-of-range date, **When** `yalda-calendar convert` runs, **Then** it prints a short, friendly English error message to standard error and exits with a non-zero status code.

---

### User Story 2 - Non-Interactive Events & Static Month Grid (`events` and `month`) (Priority: P2)

As a terminal user, I want to run `yalda-calendar events [--from DATE] [--days N]` and `yalda-calendar month [YYYY-MM]` from the command line so I can list upcoming events or print a static month calendar in scripts or terminal output without a TTY.

**Why this priority**: Scripting event reminders and printing static dual-calendar month views extend the one-shot CLI to planning and reporting workflows.

**Independent Test**: Run `yalda-calendar events --from 2026-12-07 --days 30` and `yalda-calendar month 2026-12` (plus Jalali month equivalent) with and without a TTY, and verify chronological mixed-calendar events, accurate static month alignment, and zero ANSI escape codes when piped.

**Acceptance Scenarios**:

1. **Given** `--from DATE` (defaulting to today) and `--days N` (defaulting to a sensible window such as 30 days), **When** the user runs `yalda-calendar events`, **Then** all matching events from both calendars are listed in ascending chronological order and the command exits with code 0.
2. **Given** an optional month argument (Gregorian `YYYY-MM` or explicit Jalali equivalent), **When** the user runs `yalda-calendar month`, **Then** a static, non-interactive dual-calendar month grid is printed cleanly to standard output without entering raw mode or requiring a TTY.
3. **Given** no arguments are passed (`yalda-calendar`), **When** the executable runs, **Then** it launches the full interactive terminal interface as before.

---

### User Story 3 - Machine-Readable Output, Help, & Version (`--json`, `--help`, `--version`) (Priority: P3)

As a script or prompt integrator, I want a plain machine-readable JSON output option on data commands plus standard `--help` and `--version` flags, so I can parse Yalda Calendar output reliably in automated pipelines.

**Why this priority**: Machine-readable output and standard CLI discovery flags make the tool genuinely scriptable and self-documenting.

**Independent Test**: Run `yalda-calendar today --json`, `yalda-calendar convert ... --json`, `yalda-calendar events ... --json`, `yalda-calendar month ... --json`, `yalda-calendar --help`, and `yalda-calendar --version`, verifying valid JSON payloads, zero ANSI codes, and exit code 0.

**Acceptance Scenarios**:

1. **Given** `--json` is passed to `today`, `convert`, `events`, or `month`, **When** the command succeeds, **Then** it writes valid, plain JSON to standard output with zero ANSI color codes and exits with code 0.
2. **Given** `--help` (`-h`) or `--version` (`-V`), **When** the user invokes `yalda-calendar`, **Then** concise English usage help or the application version (`yalda-calendar <version>`) is printed and the process exits with code 0.

---

### Edge Cases

- **No TTY / Piped output**: Every one-shot command (`today`, `convert`, `events`, `month`, `--help`, `--version`) MUST run cleanly when `stdout` is not a TTY and MUST emit zero ANSI escape sequences when piped or when `NO_COLOR` is set.
- **Ambiguous `convert` input**: `convert` MUST require an explicit calendar indicator (such as `--gregorian`/`--jalali` flags or `g:`/`j:` prefix) so there is never silent guesswork.
- **Invalid `--days` or `--from` values**: Negative/non-numeric `--days` or invalid `--from` dates MUST print a short, friendly English error message and exit non-zero.
- **Unknown subcommand or flag**: Unrecognized commands or flags MUST print a short, friendly English error message and exit non-zero.
- **Empty event window**: When no events fall in the requested `events` range, `yalda-calendar events` prints a friendly empty-state line (or `[]` in `--json` mode) and exits with code 0.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: All one-shot commands MUST be invoked through the `yalda-calendar` executable (`yalda-calendar today`, `yalda-calendar convert ...`, `yalda-calendar events ...`, `yalda-calendar month ...`).
- **FR-002**: Invoking `yalda-calendar` with zero arguments MUST launch the interactive TUI.
- **FR-003**: `yalda-calendar today` MUST print today's date in both Gregorian and Jalali calendars on a single pretty line, using theme colors only when stdout is a TTY (and `NO_COLOR` is unset) and plain text when piped.
- **FR-004**: `yalda-calendar convert <date>` MUST convert a date from one calendar to the other with an explicit source calendar (never ambiguous), matching the date-conversion core exactly.
- **FR-005**: `yalda-calendar events [--from DATE] [--days N]` MUST list events in the requested range in ascending chronological order from both calendars.
- **FR-006**: `yalda-calendar month [YYYY-MM or Jalali equivalent]` MUST print a static, non-interactive dual-calendar month grid without requiring a TTY.
- **FR-007**: All data commands (`today`, `convert`, `events`, `month`) MUST support a plain machine-readable `--json` output option.
- **FR-008**: `--help` (`-h`) and `--version` (`-V`) MUST be supported across the CLI and subcommands.
- **FR-009**: Every command MUST work without a TTY, emit zero ANSI color escape codes when stdout is piped, print short friendly English error messages on invalid input, and exit `0` on success and non-zero on invalid input.

### Key Entities *(include if feature involves data)*

- **CliCommand**: Parsed top-level command (`Interactive`, `Today`, `Convert`, `Events`, `Month`, `Help`, `Version`).
- **OutputFormat**: Plain vs. TTY-colored text vs. machine-readable JSON (`Text` or `Json`).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of one-shot commands (`today`, `convert`, `events`, `month`, `--help`, `--version`) succeed without a TTY and emit 0 ANSI escape codes when stdout is piped.
- **SC-002**: 100% of `convert` outputs match the pure date-conversion core across the `1900–2100` supported range, including leap-year boundaries.
- **SC-003**: All `--json` outputs parse as valid JSON, and all invalid-input invocations return a non-zero exit code with a concise English error message.

## Assumptions

- **Out of Scope**: Shell completions (bash/zsh/fish) and man pages are excluded from this specification.
- **Default `events` Window**: When `--from` is omitted, `today` is used; when `--days` is omitted, a 30-day window is used.
- **Default `month` Target**: When no month argument is supplied, the current month is printed.
