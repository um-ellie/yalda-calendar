# Tasks: Non-Interactive CLI One-Shot Mode

**Input**: Design documents from `/specs/006-cli-oneshot-mode/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/cli.md`, `quickstart.md`

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., `US1`, `US2`, `US3`)
- Include exact file paths in descriptions

---

## Phase 1: Setup & Foundational Infrastructure

**Purpose**: Create `src/cli/` module skeleton, argument parser, and `main.rs` dispatch.

- [X] T001 Create `src/cli/mod.rs`, `src/cli/args.rs`, and `src/cli/json.rs`, and expose `pub mod cli;` in `src/lib.rs`
- [X] T002 Implement `OutputFormat` and `CliCommand` (per `data-model.md`) plus argument parsing for `today`, `convert`, `events`, `month`, `--help`/`-h`, `--version`/`-V`, and `--json` (per `contracts/cli.md`) in `src/cli/args.rs`
- [X] T003 Wire `src/main.rs` to parse `std::env::args()`, launch `tui::run()` when `CliCommand::Interactive`, or execute one-shot CLI commands and return `ExitCode` (`0` on success, `1` on error)

**Checkpoint**: Foundation ready — zero-arg launches TUI; CLI parsing compiles cleanly.

---

## Phase 2: User Story 1 - Quick Date & Conversion Commands (`today` and `convert`) (Priority: P1) 🎯 MVP

**Goal**: Implement `yalda-calendar today` and `yalda-calendar convert <date>` with TTY-aware theme coloring, zero ANSI escape codes when piped, explicit calendar disambiguation, and friendly error exit codes.

**Independent Test**: Run `today` and `convert` unit tests and binary integration tests (piped non-TTY) verifying exact conversions, zero `\x1b[` codes when piped, and non-zero exit codes on ambiguous or invalid dates.

### Implementation for User Story 1

- [X] T004 [US1] Implement `CliColorizer` (using `std::io::IsTerminal` + `ResolvedTheme` ANSI SGR emission, emitting zero ANSI codes when non-TTY or `Monochrome`) in `src/cli/mod.rs`
- [X] T005 [US1] Implement `run_today` (single pretty dual-calendar line) and `run_convert` (explicit `--gregorian`/`-g`, `--jalali`/`-j`, or `g:`/`j:` prefix) in `src/cli/mod.rs`
- [X] T006 [P] [US1] Add unit tests for `args.rs` (`today`, `convert` disambiguation/errors) and `tests/cli_oneshot.rs` tests for `today` and `convert` piped output and exit codes

**Checkpoint**: User Story 1 is complete and independently testable.

---

## Phase 3: User Story 2 - Non-Interactive Events & Static Month Grid (`events` and `month`) (Priority: P2)

**Goal**: Implement `yalda-calendar events [--from DATE] [--days N]` and `yalda-calendar month [YYYY-MM]` without requiring a TTY.

**Independent Test**: Run `events` and `month` integration tests without a TTY for both Gregorian and Jalali calendars, verifying chronological events, static rounded-border month alignment, and zero ANSI codes when piped.

### Implementation for User Story 2

- [X] T007 [US2] Implement `run_events` (chronological mixed-calendar listing for `[from, from + days]`, defaulting to `today` and `30` days) in `src/cli/mod.rs`
- [X] T008 [US2] Implement `run_month` (static dual-calendar month grid with rounded Unicode borders and event markers, defaulting to current month) in `src/cli/mod.rs`
- [X] T009 [P] [US2] Add unit and integration tests for `events` and `month` (Gregorian and Jalali, empty ranges, invalid `--from`/`--days`) in `tests/cli_oneshot.rs`

**Checkpoint**: User Stories 1 and 2 both work independently.

---

## Phase 4: User Story 3 - Machine-Readable Output, Help, & Version (`--json`, `--help`, `--version`) (Priority: P3)

**Goal**: Implement `--json` output across `today`, `convert`, `events`, and `month`, plus `--help` and `--version`.

**Independent Test**: Run `--json` on all four data commands plus `--help` and `--version` in `tests/cli_oneshot.rs`, verifying valid JSON structure, zero ANSI codes, and exit code `0`.

### Implementation for User Story 3

- [X] T010 [P] [US3] Implement escaped JSON serializers (`today_json`, `convert_json`, `events_json`, `month_json` per `contracts/cli.md`) in `src/cli/json.rs`
- [X] T011 [US3] Wire `--json` formatting into `run_today`, `run_convert`, `run_events`, and `run_month`, and implement `print_help` / `print_version` in `src/cli/mod.rs`
- [X] T012 [P] [US3] Add unit tests in `src/cli/json.rs` and binary integration tests for `--json`, `--help`, and `--version` in `tests/cli_oneshot.rs`

**Checkpoint**: All three user stories are independently functional.

---

## Phase 5: Polish & Cross-Cutting Concerns

**Purpose**: Final verification of theme compliance, formatting, clippy, and all tests.

- [X] T013 Audit `src/cli/` and `src/tui/` for zero hard-coded `Color::*` literals outside `src/theme/`
- [X] T014 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` per `quickstart.md`
