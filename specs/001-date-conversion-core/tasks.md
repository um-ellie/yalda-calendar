# Tasks: Dual-Calendar Date Conversion Core

**Input**: Design documents from `/specs/001-date-conversion-core/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: Included where explicitly required by the specification's acceptance criteria (constitutional anchors, 73,414-day exhaustive round-trip, leap years, invalid date rejection, and headless execution).

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Initialize the `yalda-calendar` Rust crate and module skeleton

- [X] T001 Create `Cargo.toml` for crate `yalda-calendar` (edition 2021, binary `yalda-calendar`, minimal `chrono` dependency with `default-features = false, features = ["clock", "std"]`) in `Cargo.toml`
- [X] T002 [P] Create library root exposing `pub mod calendar;` in `src/lib.rs`
- [X] T003 [P] Create minimal binary placeholder entry point in `src/main.rs`
- [X] T004 [P] Create `src/calendar/mod.rs` with submodule declarations and range constants (`MIN_GREGORIAN_YEAR = 1900`, `MAX_GREGORIAN_YEAR = 2100`)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Shared error types and localized naming types required by all user stories

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [X] T005 Implement `DateError` enum (`OutOfRange`, `InvalidMonth`, `InvalidDay` per `data-model.md` `DateError`) with `Display` and `std::error::Error` in `src/calendar/error.rs`
- [X] T006 [P] Define `LocalizedName { pub en: &'static str, pub fa: &'static str }` (per `data-model.md` `LocalizedName.en`, `LocalizedName.fa`) in `src/calendar/mod.rs`

**Checkpoint**: Foundation ready — user story implementation can now begin.

---

## Phase 3: User Story 1 - Bidirectional Date Conversion (Priority: P1) 🎯 MVP

**Goal**: Exact, lossless Gregorian ↔ Jalali conversion for `1900-01-01` through `2100-12-31`

**Independent Test**: Run `cargo test` headlessly to verify all 4 constitutional anchor dates convert in both directions and all 73,414 days in `1900-01-01..=2100-12-31` pass lossless round-trip conversion.

### Implementation for User Story 1

- [X] T007 [P] [US1] Implement `GregorianDate` (`GregorianDate::new`, getters, `GregorianDate.year`, `GregorianDate.month`, `GregorianDate.day` constraints per `data-model.md`, and JDN `to_jdn`/`from_jdn` arithmetic) in `src/calendar/gregorian.rs`
- [X] T008 [P] [US1] Implement `JalaliDate` (`JalaliDate::new`, getters, `JalaliDate.year`, `JalaliDate.month`, `JalaliDate.day` constraints per `data-model.md`, 33-year leap-year cycle, and JDN `to_jdn`/`from_jdn` arithmetic anchored to `1 Farvardin 1404 = 2025-03-21`) in `src/calendar/jalali.rs`
- [X] T009 [US1] Implement `GregorianDate::to_jalali(&self)` and `JalaliDate::to_gregorian(&self)` enforcing `1900-01-01..=2100-12-31` bounds in `src/calendar/gregorian.rs` and `src/calendar/jalali.rs`
- [X] T010 [US1] Add integration tests for all 4 constitutional anchor dates (`1 Farvardin 1404`, `1 Farvardin 1405`, `30 Esfand 1403`, `16 Azar 1405`), boundary dates (`1900-01-01`, `2100-12-31`), and exhaustive 73,414-day round-trip conversion in `tests/round_trip.rs`

**Checkpoint**: User Story 1 is independently functional and passes all anchor and round-trip tests.

---

## Phase 4: User Story 2 - Calendar Metadata, Month Lengths, Weekdays, and Validation (Priority: P1)

**Goal**: Exact leap-year and month-length queries, weekday calculation, and strict rejection of invalid or out-of-range dates

**Independent Test**: Run unit tests in `src/calendar/` verifying leap years (1403 vs 1404 vs 1408; 1900 vs 2000 vs 2024 vs 2100), month lengths, weekdays, and `DateError` responses for invalid inputs.

### Implementation for User Story 2

- [X] T011 [P] [US2] Implement `GregorianDate::is_leap_year`, `GregorianDate::days_in_month`, and `GregorianDate::month_name` in `src/calendar/gregorian.rs`
- [X] T012 [P] [US2] Implement `JalaliDate::is_leap_year` and `JalaliDate::days_in_month` in `src/calendar/jalali.rs`
- [X] T013 [P] [US2] Implement `Weekday` enum (`Saturday`..`Friday` per `data-model.md` `Weekday`) and JDN-to-`Weekday` calculation in `src/calendar/weekday.rs`
- [X] T014 [US2] Expose `GregorianDate::weekday(&self)` and `JalaliDate::weekday(&self)` in `src/calendar/gregorian.rs` and `src/calendar/jalali.rs`
- [X] T015 [US2] Add unit tests covering leap years, month lengths, weekday accuracy (`2026-12-07` = Monday), and invalid/out-of-range date rejections (`31 Mehr`, `30 Esfand 1404`, `2025-02-29`, `1899-12-31`, `2101-01-01`) in `src/calendar/gregorian.rs`, `src/calendar/jalali.rs`, and `src/calendar/weekday.rs`

**Checkpoint**: User Stories 1 and 2 both pass all conversion, metadata, weekday, and validation tests.

---

## Phase 5: User Story 3 - Localized Names, Week-Start Settings, Today, and Digit Formatting (Priority: P2)

**Goal**: English and Persian names for Jalali months and weekdays, configurable week-start ordering, local-clock "today" in both calendars, and Latin (default) vs. Persian digit formatting

**Independent Test**: Run unit tests verifying all 12 Jalali month names, all 7 weekday names, Saturday/Sunday/Monday week-start orderings, `today()` consistency, and Latin/Persian digit formatting (`1405` vs `۱۴۰۵`).

### Implementation for User Story 3

- [X] T016 [P] [US3] Add static English/Persian table for all 12 Jalali months and `JalaliDate::month_name(month: u8)` in `src/calendar/jalali.rs`
- [X] T017 [P] [US3] Add static English/Persian table for all 7 weekdays, `Weekday::name(&self)`, and `WeekStart` (`Saturday`, `Sunday`, `Monday` per `data-model.md` `WeekStart`) with `jalali_default()` and `weekdays(&self)` in `src/calendar/weekday.rs`
- [X] T018 [P] [US3] Implement `DigitStyle` (`Latin` default, `Persian` per `data-model.md` `DigitStyle`) with `format_digits` and `format_number` in `src/calendar/format.rs`
- [X] T019 [US3] Implement `DualDate` and `today() -> Result<DualDate, DateError>` using `chrono::Local::now().date_naive()`, and re-export all public contract types in `src/calendar/mod.rs`
- [X] T020 [US3] Add unit tests for Jalali month names, weekday names, `WeekStart` orderings, `DigitStyle` formatting (`1405` → `1405` / `۱۴۰۵`), and `today()` in `src/calendar/jalali.rs`, `src/calendar/weekday.rs`, `src/calendar/format.rs`, and `src/calendar/mod.rs`

**Checkpoint**: All 3 user stories are independently functional and tested.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Documentation, linting, formatting, constitutional compliance audit, and quickstart validation

- [X] T021 [P] Add doc comments to all public items and document the `1900–2100` Gregorian range limits and 33-year Jalali rule in `src/calendar/*.rs`
- [X] T022 Verify constitutional compliance: zero `unsafe`, zero `dual-cal` occurrences, zero Islamic/lunar Hijri content across all files
- [X] T023 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` per `specs/001-date-conversion-core/quickstart.md`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies — starts immediately.
- **Foundational (Phase 2)**: Depends on Setup (Phase 1) — blocks all user stories.
- **User Story 1 (Phase 3 - P1)**: Depends on Foundational (Phase 2).
- **User Story 2 (Phase 4 - P1)**: Depends on Foundational (Phase 2) and builds on `GregorianDate`/`JalaliDate` from US1.
- **User Story 3 (Phase 5 - P2)**: Depends on Foundational (Phase 2) and `GregorianDate`/`JalaliDate`/`Weekday` from US1 & US2 (`format.rs` can be built in parallel).
- **Polish (Phase 6)**: Depends on all user stories completing.

### Parallel Opportunities

- `T002`, `T003`, `T004` can run in parallel after `T001`.
- `T007` (`gregorian.rs`) and `T008` (`jalali.rs`) can run in parallel.
- `T011`, `T012`, `T013` can run in parallel.
- `T016`, `T017`, `T018` can run in parallel.

### Implementation Strategy

1. Complete Phase 1 + Phase 2 (`Cargo.toml`, `src/lib.rs`, `src/calendar/error.rs`).
2. Complete Phase 3 (US1 MVP) and verify `cargo test --test round_trip`.
3. Complete Phase 4 (US2) and Phase 5 (US3) incrementally.
4. Complete Phase 6 (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`).
