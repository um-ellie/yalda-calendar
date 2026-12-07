# Tasks: Cultural & Holiday Calendar Events

**Input**: Design documents from `/specs/003-calendar-events/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: Included for event rule accuracy across `1900–2100`, file removal without recompiling, malformed TOML error handling, content-policy scan, and `TestBackend` UI snapshots.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Add `serde` and `toml` dependencies, create `src/events/` and `data/events/` skeleton

- [X] T001 Add `serde` (`derive`) and `toml` dependencies to `Cargo.toml`
- [X] T002 [P] Expose `pub mod events;` in `src/lib.rs`
- [X] T003 [P] Create `src/events/mod.rs`, `src/events/model.rs`, `src/events/rules.rs`, and `src/events/loader.rs`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Event model types and TOML schema structures required by all user stories

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [X] T004 Implement `EventCategory`, `ComputedRule`, `DateRule`, `CalendarEvent` (`CalendarEvent.name_en`, `CalendarEvent.name_fa`, `CalendarEvent.description`, `CalendarEvent.category`, `CalendarEvent.rule` per `data-model.md`), `EventOccurrence`, and `EventLoadReport` in `src/events/model.rs`

**Checkpoint**: Foundation ready — user story implementation can now begin.

---

## Phase 3: User Story 1 - External Event Data Files & Rule Evaluation (Priority: P1) 🎯 MVP

**Goal**: Load human-editable TOML event files (`jalali.toml`, `gregorian.toml`), evaluate all fixed/nth-weekday/last-weekday/computed rules across `1900–2100`, report friendly errors on malformed entries, and enforce the strict content policy

**Independent Test**: Run `cargo test --test events_test` to verify all initial events across `1900–2100`, file removal without recompiling, friendly malformed-TOML error reporting, and zero Islamic religious content in shipped data/docs.

### Implementation for User Story 1

- [X] T005 [P] [US1] Create shipped Jalali events TOML (`Nowruz` days 1–4, `Sizdah Bedar`, `Tirgan`, `Mehregan`, `Sadeh`, `Yalda Night`, `Sepandarmazgan`, `Chaharshanbe Suri`, and 4 Jalali season starts) in `data/events/jalali.toml`
- [X] T006 [P] [US1] Create shipped Gregorian US events TOML (`New Year's Day`, `Martin Luther King Jr. Day`, `Valentine's Day`, `Presidents' Day`, `Easter Sunday`, `Mother's Day`, `Memorial Day`, `Juneteenth`, `Independence Day`, `Labor Day`, `Halloween`, `Veterans Day`, `Thanksgiving`, `Christmas Day`, `New Year's Eve`, and 4 astronomical equinoxes/solstices) in `data/events/gregorian.toml`
- [X] T007 [US1] Implement algorithmic rule evaluation (`FixedJalali`, `FixedGregorian`, `NthWeekdayGregorian`, `LastWeekdayGregorian`, Meeus `EasterSunday`, computed `ChaharshanbeSuri`, and Meeus Ch. 27 equinoxes/solstices) in `src/events/rules.rs`
- [X] T008 [US1] Implement TOML loading, validation (non-empty names/descriptions, valid month/day/nth), config-dir seeding (`~/.config/yalda-calendar/events/`), and friendly non-fatal `EventLoadReport` error messages in `src/events/loader.rs` and `src/events/mod.rs`
- [X] T009 [US1] Add integration tests for all initial events across `1900–2100` (`Nowruz 1405 = 2026-03-21`, `Thanksgiving 2026 = 2026-11-26`, `Easter 2026 = 2026-04-05`, `Chaharshanbe Suri`), dynamic file removal without recompiling, malformed TOML error handling, and automated content-policy scan across `data/` and `specs/` in `tests/events_test.rs`

**Checkpoint**: User Story 1 loads external event files cleanly, evaluates all rules dynamically, and passes all accuracy & content-policy tests.

---

## Phase 4: User Story 2 - Month Grid Event Markers & Selected-Day Details Panel (Priority: P1)

**Goal**: Show category-colored event markers in the month grid, support a day cursor (`←/→/↑/↓` or `h/j/k/l`), and display a detail panel for the selected day's events (English + Persian names and descriptions) plus any non-fatal data-file warning banner

**Independent Test**: Render month grid + detail panel via `TestBackend` and verify cursor movement, category-colored markers, English/Persian event details, and non-fatal load-warning display.

### Implementation for User Story 2

- [X] T010 [US2] Add `event_iranian`, `event_gregorian`, and `event_season` category color slots (with `NO_COLOR` fallbacks) to `FunctionalPalette` in `src/tui/render.rs`
- [X] T011 [US2] Extend `AppState` with `selected_day: DualDate`, `events: EventStore`, `load_warnings: Vec<String>`, day-by-day cursor navigation (`←/→/↑/↓` and `h/j/k/l`), month/year jumps (`[`/`]`/`PgUp`/`PgDn`, `{`/`}`), and `t` jump to today in `src/tui/state.rs`
- [X] T012 [US2] Render event markers on day cells, highlight the selected day cursor, render the selected-day event detail panel (with `unicode-width` alignment for Persian event names), and show non-fatal load warnings if present in `src/tui/render.rs`
- [X] T013 [US2] Wire `EventStore` loading into `src/tui/mod.rs`
- [X] T014 [US2] Add `TestBackend` snapshot tests for event markers, selected-day detail panel (including Persian festival names), and malformed-file warning banner in `tests/tui_snapshot.rs`

**Checkpoint**: User Stories 1 and 2 both work independently and pass all tests.

---

## Phase 5: User Story 3 - 60-Day Upcoming Events List View (Priority: P2)

**Goal**: Provide a unified 60-day upcoming events list view mixing both calendars in chronological order, toggled with `u`

**Independent Test**: Query 60-day upcoming events from a reference date, toggle `u` in `AppState`, and verify chronological mixed-calendar rendering in `TestBackend`.

### Implementation for User Story 3

- [X] T015 [US3] Implement `EventStore::upcoming_events(from: DualDate, days: u16) -> Vec<EventOccurrence>` mixing Jalali and Gregorian events in ascending date order in `src/events/mod.rs`
- [X] T016 [US3] Add `show_upcoming: bool` state and `u` toggle key (plus updated footer legend) in `src/tui/state.rs` and `src/tui/render.rs`
- [X] T017 [US3] Render the 60-day upcoming events list view showing Gregorian + Jalali dates, category color badge, and English/Persian event names in `src/tui/render.rs`
- [X] T018 [US3] Add unit and `TestBackend` snapshot tests for 60-day upcoming events chronological mixing and `u` view toggle in `tests/events_test.rs` and `tests/tui_snapshot.rs`

**Checkpoint**: All 3 user stories are independently functional and tested.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Documentation, linting, formatting, and quickstart validation

- [X] T019 [P] Add doc comments to all public items in `src/events/*.rs` and updated `src/tui/*.rs`
- [X] T020 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` per `specs/003-calendar-events/quickstart.md`
