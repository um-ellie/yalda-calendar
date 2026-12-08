---

description: "Task list for Security Hardening & Bug Fixes"
---

# Tasks: Security Hardening & Bug Fixes

**Input**: Design documents from `/specs/014-security-bug-fixes/`  
**Prerequisites**: [plan.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/014-security-bug-fixes/plan.md), [spec.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/014-security-bug-fixes/spec.md), [research.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/014-security-bug-fixes/research.md), [data-model.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/014-security-bug-fixes/data-model.md), [contracts/security-and-bug-remediation.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/014-security-bug-fixes/contracts/security-and-bug-remediation.md)

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (`US1`, `US2`, `US3`)
- Include exact file paths in descriptions

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Verify baseline test, lint, and installer test suites before applying fixes.

- [X] T001 Verify clean baseline build and tests via `cargo test --locked` and `cargo clippy --all-targets -- -D warnings` at repository root
- [X] T002 [P] Verify installer lint and test harness baseline in `tests/installer/run_tests.sh`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core arithmetic and path-handling safety shared across modules.

- [X] T003 [P] Use overflow-safe `i64` arithmetic in `clamp_gregorian_month` and `clamp_jalali_month` in `src/calendar/grid.rs`
- [X] T004 [P] Normalize whitespace-only `XDG_CONFIG_HOME` consistently in `default_events_dir` in `src/events/loader.rs` (matching `ThemeSettings::default_path` in `src/theme/settings.rs`)

**Checkpoint**: Foundation ready — user story fixes can now proceed in parallel.

---

## Phase 3: User Story 1 - Safe & Hardened Installation and Path Configuration (Priority: P1) 🎯 MVP

**Goal**: Harden `install.sh` against version tag traversal, shell `PATH` injection, non-HTTP(S) URL schemes, predictable temp files, and same-second backup collisions.

**Independent Test**: Run `install.sh --dry-run` with malformed `--version`, unsafe `XDG_BIN_HOME`, and `YC_BASE_URL=file://...`, plus `tests/installer/run_tests.sh`, confirming clean rejection and passing container tests.

### Implementation for User Story 1

- [X] T005 [US1] Validate `--version` and resolved `YC_TAG` against `data-model.md` (`Release Tag (YC_VERSION / YC_TAG)`) in `install.sh` before any network request or file operation
- [X] T006 [US1] Reject `YC_BIN_DIR` values containing unsafe characters per `data-model.md` (`Target Binary Directory (YC_BIN_DIR)`) before writing shell startup blocks in `yc_append_shell_block` and `yc_format_path_block` in `install.sh`
- [X] T007 [US1] Restrict `YC_BASE_URL` in `yc_require_https_url` to `http://` or `https://` schemes (rejecting `file://` and other schemes) in `install.sh`
- [X] T008 [US1] Replace predictable `YC_TMP_DST="${YC_DST}.tmp.$$"` with `mktemp` staging in `yc_atomic_install_file` and prevent same-second backup collisions in `yc_append_shell_block` in `install.sh`
- [X] T009 [US1] Add regression test cases for malformed `--version`, unsafe `XDG_BIN_HOME`, and `file://` `YC_BASE_URL` in `tests/installer/suite.sh`

**Checkpoint**: User Story 1 is hardened and independently testable via `tests/installer/run_tests.sh`.

---

## Phase 4: User Story 2 - Crash-Free Configuration & Safe Terminal Output (Priority: P1)

**Goal**: Prevent UTF-8 slice panics in hex color parsing and strip terminal control/escape sequences from loaded event text.

**Independent Test**: Unit-test `parse_color` with 6-byte non-ASCII strings and `parse_toml_into_report` with ANSI escape sequences, confirming friendly errors/warnings and sanitized output.

### Implementation for User Story 2

- [X] T010 [P] [US2] Require `hex.len() == 6 && hex.is_ascii()` before slicing per `data-model.md` (`ThemeColor Hex Input`) in `parse_color` in `src/theme/color.rs`
- [X] T011 [P] [US2] Sanitize terminal control characters (`\x1b`, C0/C1, newlines/tabs) in `CalendarEvent.name_en`, `CalendarEvent.name_fa`, and `CalendarEvent.description` per `data-model.md` (`CalendarEvent`) during loading in `src/events/loader.rs`
- [X] T012 [P] [US2] Support `inline` / `compact_interactive` for `AppSettings.default_mode` per `data-model.md` (`AppSettings.default_mode`) in `src/theme/settings.rs`
- [X] T013 [US2] Add unit tests for multi-byte UTF-8 hex color rejection in `src/theme/color.rs` and control-character sanitization in `tests/events_test.rs`

**Checkpoint**: User Story 2 is crash-free and safe against terminal escape injection.

---

## Phase 5: User Story 3 - Accurate Multi-Year Event Queries & Boundary Calendar Behavior (Priority: P2)

**Goal**: Fix multi-year `upcoming_events`, year-straddling TUI event markers, boundary Jalali `1278-10`/`1479` compact & inline behavior, and `ycal month` settings/performance.

**Independent Test**: Run unit and integration tests for >365-day `upcoming_events`, Dey 1405 TUI snapshot markers, boundary `1278-10`/`1479` compact/inline commands, and `ycal month` settings adherence.

### Implementation for User Story 3

- [X] T014 [P] [US3] Compute `max_year` from `end_jdn` (clamped to `MAX_JDN`) in `EventStore::upcoming_events` in `src/events/mod.rs`
- [X] T015 [P] [US3] Load events for the full range of Gregorian years present in `ctx.grid` inside `render_app` in `src/tui/render.rs`
- [X] T016 [P] [US3] Handle boundary Jalali years (`1278`, `1479`) and `1278-10` in `render_year_compact`, `matching_secondary_month`, and `append_month_events` in `src/cli/compact.rs`
- [X] T017 [P] [US3] Handle boundary Jalali `1278-10` in `InlineState::toggle_primary`, honor `opts.target_tokens`, and install panic hook in `src/tui/inline.rs`
- [X] T018 [P] [US3] Load `AppSettings` (`week_start`, `persian_digits`, `resolved_theme`), scope event lookup to grid years, and surface load warnings in `CliCommand::Month` in `src/cli/mod.rs`
- [X] T019 [US3] Add regression tests for >365-day `upcoming_events` in `src/events/mod.rs`, year-straddling Dey 1405 markers in `tests/tui_snapshot.rs`, and boundary `1278-10`/`1479` compact & inline behavior in `src/cli/compact.rs` and `src/tui/inline.rs`

**Checkpoint**: All user stories pass independently and preserve full date/event correctness.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final verification, formatting, linting, and Constitution Section X hygiene checks.

- [X] T020 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --locked` across the entire workspace
- [X] T021 Run `tests/installer/run_tests.sh` to validate all `install.sh` lint and container checks
- [X] T022 Verify Constitution Section X (`README.md`, `.gitignore`, `--help`/`--version` sync) and run `specs/014-security-bug-fixes/quickstart.md` validation scenarios

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: Starts immediately (`T001`, `T002`).
- **Foundational (Phase 2)**: Starts after Setup (`T003`, `T004` in parallel).
- **User Stories (Phases 3–5)**: Can run in parallel after Phase 2, or sequentially in priority order (`US1` → `US2` → `US3`).
- **Polish (Phase 6)**: Runs after all desired user stories are complete.

### Parallel Opportunities

- `T003` and `T004` modify different files (`src/calendar/grid.rs` vs `src/events/loader.rs`).
- `US1` (`install.sh`, `tests/installer/suite.sh`), `US2` (`src/theme/*`, `src/events/loader.rs`), and `US3` (`src/events/mod.rs`, `src/tui/*`, `src/cli/*`) touch mostly disjoint files; only `src/events/loader.rs` is shared between `T004` and `T011` (ordered by Phase 2 → Phase 4).
- Within `US3`, `T014`–`T018` all target separate files and can be implemented in parallel.

### Parallel Example: User Story 3

```text
Task: T014 [US3] src/events/mod.rs
Task: T015 [US3] src/tui/render.rs
Task: T016 [US3] src/cli/compact.rs
Task: T017 [US3] src/tui/inline.rs
Task: T018 [US3] src/cli/mod.rs
```

---

## Implementation Strategy

### MVP First (User Story 1 + User Story 2)

1. Complete Phase 1 (Setup) and Phase 2 (Foundational).
2. Complete Phase 3 (US1: Installer Hardening) and Phase 4 (US2: Crash-Free Config & Sanitization) — both are P1 security/crash fixes.
3. Validate with `cargo test --locked` and `tests/installer/run_tests.sh`.
4. Complete Phase 5 (US3: Calendar/TUI Correctness) and Phase 6 (Polish).
