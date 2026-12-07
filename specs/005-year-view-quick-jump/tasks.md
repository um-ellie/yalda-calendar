# Tasks: Year Overview & Quick Date Jumping

**Input**: Design documents from `/specs/005-year-view-quick-jump/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/navigation-and-jump.md`, `quickstart.md`

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., `US1`, `US2`, `US3`)
- Include exact file paths in descriptions

---

## Phase 1: Foundational (Shared Calendar, Event, & State Models)

**Purpose**: Pure `YearGrid`, `EventStore` multi-year range lookup, and `ViewMode` / `JumpPrompt` state types needed across user stories.

**⚠️ CRITICAL**: Complete before user story UI work.

- [X] T001 Implement `YearGrid` (`YearGrid.mode`, `YearGrid.year`, `YearGrid.months` per `data-model.md`) with `build_gregorian` and `build_jalali` in `src/calendar/grid.rs` and re-export in `src/calendar/mod.rs`
- [X] T002 [P] Add `EventStore::events_in_gregorian_year_range(start_year, end_year)` in `src/events/mod.rs` so Jalali year views can look up events across overlapping Gregorian years
- [X] T003 Replace `show_upcoming: bool` with `ViewMode` (`Month`, `Year`, `Upcoming` per `data-model.md`) in `src/tui/state.rs`, updating `src/tui/render.rs`, `src/tui/mod.rs`, and `tests/tui_snapshot.rs`

**Checkpoint**: Foundation ready — `YearGrid` and `ViewMode` compile and all existing tests pass.

---

## Phase 2: User Story 1 - Year Overview Grid & Responsive Drill-Down (Priority: P1) 🎯 MVP

**Goal**: Render a responsive 12-month compact mini-month grid for the active Gregorian or Jalali year with today highlighted, event days subtly marked, keyboard navigation across months/years, `Enter` drill-down to Month View, and updated footer shortcuts.

**Independent Test**: Toggle into Year Overview (`y`) in both Gregorian and Jalali modes, navigate months/years, press `Enter` to open the focused month in Month View, and verify `TestBackend` snapshots at wide (`100x34`), standard (`80x24`), narrow (`50x30`), and undersized (`36x12`) dimensions.

### Implementation for User Story 1

- [X] T004 [US1] Add year-view focus state (`year_focus_month`), `toggle_year_view`, `move_year_month`, `open_focused_month`, and `y`/`Enter`/`Esc` key handling (per `contracts/navigation-and-jump.md`) in `src/tui/state.rs`
- [X] T005 [US1] Implement responsive `render_year_view` (4/3/2 columns by width, auto-scroll to focused month row, rounded borders, today highlight, subtle event markers, and undersized fallback) and update `render_footer` shortcuts in `src/tui/render.rs`
- [X] T006 [US1] Wire `ViewMode::Year` and `YearGrid` into `RenderContext` and the draw loop in `src/tui/mod.rs`
- [X] T007 [P] [US1] Add unit tests for `YearGrid` consistency with `MonthGrid` in `src/calendar/grid.rs`, year navigation in `src/tui/state.rs`, and responsive `TestBackend` snapshots in `tests/tui_snapshot.rs`

**Checkpoint**: User Story 1 is complete and independently testable — Year Overview works end-to-end.

---

## Phase 3: User Story 2 - Go to Date Prompt for Either Calendar (Priority: P2)

**Goal**: Provide an interactive `g` "Go to Date" prompt accepting Gregorian or Jalali dates (`YYYY-MM-DD`, optional `g:`/`j:` prefix, `Tab` calendar toggle), jumping across `1900–2100` in both directions and displaying friendly errors on invalid input.

**Independent Test**: Open the prompt with `g`, test `2027-03-21`, `j:1406-01-01`, `1403-12-30`, boundary dates `1900-01-01`/`2100-12-31`, and invalid inputs (`1405-12-30`, `2026-02-29`, `1850-01-01`) via unit and `TestBackend` tests.

### Implementation for User Story 2

- [X] T008 [P] [US2] Implement `parse_jump_date(input, default_mode)` (`DateJumpTarget` per `data-model.md`) supporting `YYYY-MM-DD`, `YYYY/MM/DD`, `g:`/`j:` prefixes, and friendly error messages in `src/calendar/grid.rs` and re-export in `src/calendar/mod.rs`
- [X] T009 [US2] Add `JumpPrompt` (`JumpPrompt.kind`, `JumpPrompt.input`, `JumpPrompt.error` per `data-model.md`) with `Date` mode, `g` open shortcut, `Tab` calendar toggle, `Enter` submit, and `Esc` cancel in `src/tui/state.rs`
- [X] T010 [US2] Implement themed `render_jump_prompt` modal overlay in `src/tui/render.rs` and pass `jump_prompt` from `src/tui/mod.rs`
- [X] T011 [P] [US2] Add unit tests for `parse_jump_date` (bidirectional, leap years, bounds, invalid inputs) in `src/calendar/grid.rs` and prompt state/render tests in `src/tui/state.rs` and `tests/tui_snapshot.rs`

**Checkpoint**: User Stories 1 and 2 both work independently.

---

## Phase 4: User Story 3 - Go to Event Search (Priority: P3)

**Goal**: Provide an interactive `/` "Go to Event" search prompt matching partial English (case-insensitive) or Persian event names and jumping to the earliest occurrence on or after today, including movable events.

**Independent Test**: Search `"nowruz"`, `"yalda"`, `"یلدا"`, `"easter"`, `"thanksgiving"`, and `"nonexistent"` via unit and `TestBackend` tests and verify exact next-occurrence landing dates.

### Implementation for User Story 3

- [X] T012 [P] [US3] Implement `EventStore::find_next_occurrence(from: DualDate, query: &str)` in `src/events/mod.rs`
- [X] T013 [US3] Add `JumpPromptKind::Event`, `/` open shortcut, and event-search submission/error handling in `src/tui/state.rs` and `render_jump_prompt` support in `src/tui/render.rs`
- [X] T014 [P] [US3] Add unit tests for `find_next_occurrence` (English, Persian, movable events, year wrap-around, today match, no match) in `src/events/mod.rs` and `src/tui/state.rs`

**Checkpoint**: All three user stories are independently functional.

---

## Phase 5: Polish & Cross-Cutting Concerns

**Purpose**: Audit theme compliance, formatting, clippy, and full test suite.

- [X] T015 Audit `src/tui/` for zero `Color::*` literals outside `src/theme/`
- [X] T016 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` per `quickstart.md`

---

## Dependencies & Execution Order

- **Phase 1 (Foundational)**: `T001`–`T003` — blocks all user stories.
- **Phase 2 (US1 - P1 MVP)**: `T004`–`T007` — depends on Phase 1.
- **Phase 3 (US2 - P2)**: `T008`–`T011` — depends on Phase 1 (`T003`); `T008` can run in parallel with Phase 2.
- **Phase 4 (US3 - P3)**: `T012`–`T014` — depends on Phase 1 (`T003`) and `JumpPrompt` (`T009`/`T010`).
- **Phase 5 (Polish)**: `T015`–`T016` — depends on Phases 2, 3, and 4.
