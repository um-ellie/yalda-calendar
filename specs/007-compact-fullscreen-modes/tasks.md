---

description: "Actionable, dependency-ordered task list for Compact and Full-Screen Display Modes"
---

# Tasks: Compact and Full-Screen Display Modes

**Input**: Design documents from `/specs/007-compact-fullscreen-modes/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/cli-and-settings.md`, `quickstart.md`

**Organization**: Tasks are grouped by user story so each story can be implemented and tested independently.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (`US1`, `US2`, `US3`, `US4`)
- Exact file paths are included in every task description.

---

## Phase 1: Setup (Dual Binary & Entry Structure)

**Purpose**: Expose both `yalda-calendar` and `ycal` executables from the same crate and shared entry point.

- [X] T001 Add `[[bin]]` targets for `yalda-calendar` and `ycal` in `Cargo.toml`
- [X] T002 [P] Create shared application entry point `run_app()` accepting invoked program name in `src/lib.rs`
- [X] T003 [P] Create `ycal` binary entry point calling `yalda_calendar::run_app()` in `src/bin/ycal.rs` and update `src/main.rs` to delegate to `yalda_calendar::run_app()`

---

## Phase 2: Foundational (Settings, Precedence & Shorthand Date Core)

**Purpose**: Core types, fault-tolerant `settings.toml` loader, and pure-calendar shorthand date target resolution required by all stories.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [X] T004 Extend `src/theme/settings.rs` with `AppSettings` (`data-model.md` `AppSettings.default_mode`, `AppSettings.layout`, `AppSettings.primary_calendar`, `AppSettings.week_start`, `AppSettings.show_events`, `AppSettings.persian_digits`, `AppSettings.theme`, `AppSettings.theme_overrides`) using per-key `toml::Table` parsing that warns once to `stderr` naming key and file on unknown/invalid entries without crashing
- [X] T005 [P] Define `DisplayMode`, `CompactLayout`, and `CompactOptions` (`data-model.md` `DisplayMode`, `CompactLayout`, `CompactOptions`) in `src/cli/args.rs`
- [X] T006 [P] Implement `DateTarget` (`data-model.md` `DateTarget.Current`, `DateTarget.Month`, `DateTarget.Year`, `DateTarget.RelativeMonths`) and pure shorthand parser (`1`–`12`, `1279`–`1479`, `1900`–`2100`, EN/FA month names full/abbreviated, `<month> <year>`, `next [N]`, `prev [N]`, `+N`, rejecting `-2`) in `src/calendar/format.rs` and export from `src/calendar/mod.rs`
- [X] T007 Add unit tests for `AppSettings` fault tolerance (unknown keys, invalid values, missing file) in `src/theme/settings.rs` and `DateTarget` shorthand parsing in `src/calendar/format.rs`

**Checkpoint**: Foundation ready — user story implementation can now begin.

---

## Phase 3: User Story 1 - Quick Compact Calendar in Shell Scrollback (`ycal` / `-c`) (Priority: P1) 🎯 MVP

**Goal**: Render a fast (`< 30 ms`), scrollback-friendly compact calendar supporting `dual`, `merged`, and `single` layouts with automatic width selection, `NO_COLOR`/pipe compliance, Persian RTL display-width alignment, and optional `-t`, `-e`, `-3`, `-y` views.

**Independent Test**: Run `ycal` / `yalda-calendar -c` at widths `24`..`120+` (and `-d`/`-m`/`-s`, `-g`/`-j`, `-t`, `-e`, `-3`, `-y`) in both TTY and piped/`NO_COLOR` modes; verify zero alternate-screen/clear-screen sequences, zero ANSI codes when piped, and exact snapshot alignment.

### Implementation for User Story 1

- [X] T008 [US1] Implement output width resolution (`-w N` > real TTY width > `COLUMNS` > `80`) and `CompactLayout::Auto` width thresholds (`dual >= 48`, `merged >= 36`, `single >= 24`) in `src/cli/compact.rs`
- [X] T009 [US1] Implement `single` compact grid renderer (readable down to 24 columns, accurate straddling-month title, today highlight, weekend tint, `unicode-width` RTL alignment, Latin/Persian digits) in `src/cli/compact.rs`
- [X] T010 [US1] Implement `merged` compact grid renderer (Gregorian + Jalali day numbers per cell, straddling-month title, today highlight, `unicode-width` alignment) in `src/cli/compact.rs`
- [X] T011 [US1] Implement `dual` compact grid renderer (side-by-side Gregorian and Jalali grids with independent week starts and primary-calendar ordering) in `src/cli/compact.rs`
- [X] T012 [US1] Add optional compact extras (`-t` one-line today summary above grid, `-e` month events below grid, `-3` three-month responsive layout, `-y` whole-year responsive layout) sharing `EventStore` and `ResolvedTheme` in `src/cli/compact.rs`
- [X] T013 [US1] Add automated snapshot and width-invariant tests in `src/cli/compact.rs` covering widths `24`, `36`, `48`, `80`, `120` across `dual`/`merged`/`single`, Gregorian-primary & Jalali-primary, straddling months, `NO_COLOR`/piped output, and Persian digits

**Checkpoint**: Compact mode (`src/cli/compact.rs`) is independently functional and snapshot-tested.

---

## Phase 4: User Story 2 - Quick Launch Aliases, Combinable Flags, and Reorganized Help (Priority: P1)

**Goal**: Wire `ycal` / `yalda-calendar` mode dispatch, combinable flags, last-flag-wins precedence, short subcommand aliases, non-TTY fallback, and single-screen `--help`.

**Independent Test**: Invoke `ycal` and `yalda-calendar` with no args, combined flags (`-3e`, `-jy`), conflicting flags (`-c -f`, `-d -s`, `-g -j`), short aliases (`t`, `e`, `m`, `f`), existing commands (`today`, `convert`, `events`, `month`, `--json`, `--help`, `--version`), and piped stdout.

### Implementation for User Story 2

- [X] T014 [US2] Extend `parse_args` in `src/cli/args.rs` to support combinable single-letter flags (`-c`/`-f`/`-i`, `-d`/`-m`/`-s`, `-g`/`-j`, `-3`, `-y`, `-e`, `-t`, `-w N`/`-wN`) with last-flag-wins precedence, short subcommand aliases (`t`, `e`, `m`, `f`), shorthand `DateTarget` tokens, and full backward compatibility for `today`, `convert`, `events`, `month`, `--json`, `--help`, `--version`
- [X] T015 [US2] Reorganize `help_text()` in `src/cli/args.rs` to lead with a concise Quick Start section, document last-flag-wins precedence, list `convert` last, and keep `ycal --help` within 24 lines
- [X] T016 [US2] Implement mode/settings/flag precedence resolution (`flags > AppSettings > binary-name default`) and non-TTY automatic fallback (`FullScreen`/`CompactInteractive` → `Compact` when stdout is not a TTY) in `src/cli/mod.rs` and `src/lib.rs`
- [X] T017 [US2] Add CLI parser, precedence, non-TTY fallback, and `--help` line-count (`<= 24` lines) tests in `src/cli/args.rs` and `src/cli/mod.rs`

**Checkpoint**: Both `ycal` and `yalda-calendar` binaries, all flags/aliases, settings precedence, and `--help` work end-to-end.

---

## Phase 5: User Story 3 - Responsive Full-Screen Mode with Breakpoints & View Switching (Priority: P2)

**Goal**: Make full-screen mode adapt cleanly across `VeryLarge` (`160×40`), `Medium` (`90×28`), and `Small` (`40×16`) breakpoints, support single-key view switching, and offer compact mode output when below `40×16`.

**Independent Test**: Render `FullScreenBreakpoint` at `160×40`, `90×28`, `40×16`, and `39×15` via `ratatui::backend::TestBackend` and verify layout components, single-key view switching (`Month`, `Year`, `Upcoming`), and compact-mode fallback offer.

### Implementation for User Story 3

- [X] T018 [P] [US3] Define `FullScreenBreakpoint` (`data-model.md` `FullScreenBreakpoint`: `TooSmall`, `Small >= 40×16`, `Medium >= 90×28`, `VeryLarge >= 160×40`) and single-key view switching state in `src/tui/state.rs`
- [X] T019 [US3] Implement responsive layouts for `VeryLarge` (multi-month + events + upcoming), `Medium` (month + day details), `Small` (month + footer), and `TooSmall` (prompt offering compact mode output on `c`/`Enter` or quit on `q`/`Esc`) in `src/tui/render.rs`
- [X] T020 [US3] Wire `AppSettings` defaults (`primary_calendar`, `week_start`, `persian_digits`, theme) and the `TooSmall` compact-output fallback action in `src/tui/mod.rs`
- [X] T021 [US3] Add `TestBackend` snapshot/unit tests for all 4 `FullScreenBreakpoint` tiers and single-key view switching in `src/tui/render.rs`

**Checkpoint**: Full-screen mode is responsive across all terminal sizes with graceful compact fallback.

---

## Phase 6: User Story 4 - Compact Interactive Mode (`-i` / `--inline`) (Priority: P3)

**Goal**: Provide an inline interactive calendar occupying ~10–12 lines in normal terminal flow (no alternate screen) with navigation keys (`Arrows`, `h/j/k/l`, `n`/`p`, `t`, `q`/`Esc`), clean scrollback exit, and fallback to non-interactive compact mode.

**Independent Test**: Run `ycal -i` in an interactive TTY to verify inline navigation and clean scrollback exit; run in non-TTY / piped stdout to verify automatic fallback to non-interactive compact output.

### Implementation for User Story 4

- [X] T022 [US4] Implement inline interactive event loop and RAII raw-mode guard (using `crossterm` cursor-up + clear-from-cursor-down, zero `EnterAlternateScreen`) supporting `Arrows`, `h/j/k/l`, `n`/`p`, `t`, and `q`/`Esc` in `src/tui/inline.rs`
- [X] T023 [US4] Export `inline` module from `src/tui/mod.rs` and connect `DisplayMode::CompactInteractive` dispatch (with automatic fallback to `Compact` when stdout is not a TTY or inline terminal setup fails) in `src/lib.rs`
- [X] T024 [US4] Add unit tests for inline key-state transitions and non-TTY fallback behavior in `src/tui/inline.rs`

**Checkpoint**: All 4 user stories are independently implemented and tested.

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Final verification across formatting, linting, tests, and quickstart validation.

- [X] T025 Run `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` and fix any warnings
- [X] T026 Run full `cargo test` suite and verify all unit, snapshot, and CLI tests pass
- [X] T027 Execute `specs/007-compact-fullscreen-modes/quickstart.md` validation commands (including `ycal` execution timing `< 30 ms` and `ycal --help | wc -l <= 24`)

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: No dependencies — start immediately.
- **Phase 2 (Foundational)**: Depends on Phase 1 — blocks all user stories.
- **Phase 3 (US1 - Compact Mode)** & **Phase 4 (US2 - Quick Launch)**: Depend on Phase 2. US2 integrates with US1's `src/cli/compact.rs` in `T016`, while `T014`–`T015` can proceed in parallel with `T008`–`T012`.
- **Phase 5 (US3 - Responsive Full-Screen)**: Depends on Phase 2 and US1 (`T009`–`T011` for the `TooSmall` compact-output fallback).
- **Phase 6 (US4 - Compact Interactive)**: Depends on Phase 2 and US1 (`src/cli/compact.rs`).
- **Phase 7 (Polish)**: Depends on all desired stories being complete.

### Parallel Opportunities

- `T002` and `T003` can run in parallel after `T001`.
- `T005` and `T006` can run in parallel with `T004`.
- `T014`–`T015` (US2 parser & help) can run in parallel with `T008`–`T012` (US1 compact renderer).
- `T018` (US3 state) can start in parallel with US1/US2 once Phase 2 completes.

---

## Implementation Strategy

### MVP First (User Story 1 + User Story 2)

1. Complete Phase 1 (Setup) + Phase 2 (Foundational).
2. Complete Phase 3 (US1: Compact Mode) and Phase 4 (US2: `ycal` alias, flags, `--help`).
3. **STOP and VALIDATE**: Both `ycal` and `yalda-calendar` deliver the full P1 quick-access experience.
4. Add Phase 5 (US3: Responsive Full-Screen Breakpoints) and Phase 6 (US4: Compact Interactive `-i`).
5. Run Phase 7 (Polish & Quality Gates).
