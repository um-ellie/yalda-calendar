# Tasks: Terminal Month View

**Input**: Design documents from `/specs/002-month-view-tui/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: Included for pure grid math, navigation/clamping, and headless `ratatui::backend::TestBackend` snapshot-style rendering tests per spec and Constitution Principle VI.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Add TUI dependencies and module structure

- [X] T001 Add `ratatui`, `crossterm`, and `unicode-width` dependencies to `Cargo.toml`
- [X] T002 [P] Expose `pub mod tui;` in `src/lib.rs`
- [X] T003 [P] Create `src/tui/mod.rs`, `src/tui/state.rs`, and `src/tui/render.rs` module files

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Pure calendar grid types and view settings required by all user stories

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [X] T004 Implement `CalendarMode`, `OutOfMonthDisplay`, `ViewSettings` (`ViewSettings.gregorian_week_start`, `ViewSettings.gregorian_weekends`, `ViewSettings.jalali_weekends`, `ViewSettings.out_of_month`, `ViewSettings.digit_style` per `data-model.md`), `DayCell`, `MonthHeader`, and `MonthGrid` in `src/calendar/grid.rs`
- [X] T005 Re-export `grid` types from `src/calendar/mod.rs`

**Checkpoint**: Foundation ready — user story implementation can now begin.

---

## Phase 3: User Story 1 - Dual-Calendar Month Grid Display (Priority: P1) 🎯 MVP

**Goal**: Render a 7-column × up-to-6-row month grid showing both Gregorian and Jalali day numbers, overlapping header, today highlight, weekend distinction, and dimmed/hidden out-of-month days

**Independent Test**: Render known months into `ratatui::backend::TestBackend` and verify aligned borders, Persian header width, today highlight, weekend styling, and dimmed vs. hidden adjacent-month cells.

### Implementation for User Story 1

- [X] T006 [US1] Implement `MonthGrid::build_gregorian` and `MonthGrid::build_jalali` (7-column week rows, overlapping secondary month/year header with Persian month names, today & configurable weekend flags, boundary-safe adjacent cells) in `src/calendar/grid.rs`
- [X] T007 [US1] Implement `FunctionalPalette` (respecting `NO_COLOR`, dark/light legibility) and `render_month_view` (rounded-border header, display-width-aligned Persian text via `unicode-width`, 7-column weekday row, up-to-6-row dual-date cell grid) in `src/tui/render.rs`
- [X] T008 [US1] Add unit tests for `MonthGrid` (overlapping headers, 4/5/6-row months, custom weekend settings, boundary months `1900-01` and `2100-12`) in `src/calendar/grid.rs`
- [X] T009 [US1] Add `TestBackend` snapshot-style rendering tests for Gregorian-primary grid, today highlight, dimmed vs. hidden out-of-month days, Persian header alignment, and `NO_COLOR` in `tests/tui_snapshot.rs`

**Checkpoint**: User Story 1 renders a complete, aligned dual-calendar month grid in `TestBackend`.

---

## Phase 4: User Story 2 - Interactive Navigation and Mode Switching (Priority: P1)

**Goal**: Interactive event loop with arrow + vim (`h`/`j`/`k`/`l`) navigation, jump to today (`t`), one-key mode switching (`Tab`/`m`), keybinding footer, and clean exit (`q`/`Esc`/`Ctrl+C`)

**Independent Test**: Dispatch key events to `AppState` and verify month/year navigation, `1900–2100` clamping, `GregorianPrimary ↔ JalaliPrimary` toggling, footer rendering, and terminal restoration.

### Implementation for User Story 2

- [X] T010 [US2] Implement `AppState` (`AppState.mode`, `AppState.focus_gregorian`, `AppState.focus_jalali`, `AppState.today`, `AppState.settings`, `AppState.should_quit` per `data-model.md`) with `prev_month`, `next_month`, `prev_year`, `next_year`, `jump_today`, `toggle_mode`, and `handle_key` in `src/tui/state.rs`
- [X] T011 [US2] Render the concise keybinding footer (`←/h →/l Month  ↑/k ↓/j Year  t Today  Tab/m Mode  q/Esc Quit` per `contracts/month-view-tui.md`) in `src/tui/render.rs`
- [X] T012 [US2] Implement `TerminalGuard` (RAII raw mode + alternate screen + cursor restore + panic hook) and `run()` event loop in `src/tui/mod.rs`, and invoke it from `src/main.rs`
- [X] T013 [US2] Add unit tests for `AppState` navigation, `1900-01`/`2100-12` clamping, `toggle_mode`, `jump_today`, and quit keys (`q`, `Esc`, `Ctrl+C`) in `src/tui/state.rs`
- [X] T014 [US2] Add `TestBackend` snapshot test for `JalaliPrimary` mode (Saturday-first week, Jalali primary / Gregorian secondary, overlapping Gregorian header) and footer in `tests/tui_snapshot.rs`

**Checkpoint**: User Stories 1 and 2 are both independently functional and tested.

---

## Phase 5: User Story 3 - Terminal Resize & Graceful Small-Terminal Handling (Priority: P2)

**Goal**: Adapt cleanly to terminal resizes and show a friendly "Terminal too small" message below `52×18` without breaking borders or leaving the terminal in raw mode

**Independent Test**: Render into `TestBackend` at large (`100×35`), minimum (`52×18`), and undersized (`40×12`, `51×18`, `52×17`) dimensions and verify clean layout or friendly fallback message.

### Implementation for User Story 3

- [X] T015 [US3] Implement `MIN_WIDTH = 52` and `MIN_HEIGHT = 18` size guard in `src/tui/render.rs` displaying centered `"Terminal too small (min 52x18)"` when undersized
- [X] T016 [US3] Handle `Event::Resize` redraws cleanly in `src/tui/mod.rs`
- [X] T017 [US3] Add `TestBackend` snapshot tests for minimum (`52×18`) and undersized (`40×12`, `51×18`, `52×17`) terminals in `tests/tui_snapshot.rs`

**Checkpoint**: All 3 user stories are independently functional and tested.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Documentation, linting, formatting, constitutional audit, and quickstart validation

- [X] T018 [P] Add doc comments to all public items in `src/calendar/grid.rs` and `src/tui/*.rs`
- [X] T019 Verify zero `unsafe`, zero `dual-cal`, and zero Islamic/lunar Hijri or out-of-scope event content
- [X] T020 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` per `specs/002-month-view-tui/quickstart.md`

---

## Dependencies & Execution Order

- **Phase 1 (Setup)** → **Phase 2 (Foundational)** → **Phase 3 (US1, MVP)** → **Phase 4 (US2)** → **Phase 5 (US3)** → **Phase 6 (Polish)**.
- `T002` and `T003` can run in parallel after `T001`.
- `T008` and `T009` can run in parallel after `T007`.
- `T013` and `T014` can run in parallel after `T011`.
