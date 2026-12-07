# Implementation Plan: Cultural & Holiday Calendar Events

**Branch**: `003-calendar-events` | **Date**: 2026-12-07 | **Spec**: [spec.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/003-calendar-events/spec.md)

**Input**: Feature specification from `/specs/003-calendar-events/spec.md`

## Summary

Add a data-driven event system to **Yalda Calendar** (`yalda-calendar`) covering ancient Iranian cultural festivals (Jalali), standard US holidays (Gregorian), and astronomical equinox/solstice markers. Events are stored in plain, human-editable TOML files (`data/events/jalali.toml` and `data/events/gregorian.toml`, seeded into `~/.config/yalda-calendar/events/`), evaluated algorithmically for `1900–2100`, marked in the month grid with category color slots, inspected in a selected-day detail panel, and browsed in a unified 60-day upcoming events list view.

## Technical Context

**Language/Version**: Rust (stable toolchain, 2021 edition; `rustc 1.100.1`)

**Primary Dependencies**:
- Existing: `chrono`, `ratatui`, `crossterm`, `unicode-width`
- Added: `serde` (with `derive`) and `toml` for human-editable TOML event files with line/column parse error reporting

**Storage**: Plain TOML files under `$XDG_CONFIG_HOME/yalda-calendar/events/` (or `~/.config/yalda-calendar/events/`), seeded from shipped `data/events/{jalali,gregorian}.toml` when missing.

**Testing**: `cargo test` covering:
- All initial events across `1900–2100` (including `Nowruz 1405 = 2026-03-21`, `Thanksgiving 2026 = 2026-11-26`, `Easter 2026 = 2026-04-05`, `Chaharshanbe Suri`)
- File-editing / removal without recompiling (temp dir tests) and friendly malformed-entry error handling
- Content-policy audit test scanning all shipped data files and documentation for prohibited Islamic religious terms
- `TestBackend` snapshot tests for grid event markers, selected-day detail panel, 60-day upcoming events view, and non-fatal error banner

**Target Platform**: Linux (primary) and Unix-like systems (macOS).

**Project Type**: Rust library + binary crate (`yalda-calendar`).

**Performance Goals**: Event loading and indexing < 5 ms; month lookup and 60-day upcoming query < 1 ms.

**Constraints**: Zero `unsafe`, zero compiler/clippy warnings, strict content policy (zero Islamic occasions/lunar Hijri), no hardcoded year lookup tables for movable events.

**Scale/Scope**: ~30 initial cultural/holiday/astronomical event definitions evaluated dynamically over `1900–2100`.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Language and Platform**: Rust stable, `yalda-calendar`, `~/.config/yalda-calendar/`, offline, single binary. -> **PASS**
- **II. Date Correctness**: All event rules resolve via the verified `calendar` core across `1900–2100`. -> **PASS**
- **III. Content Policy**: Strictly ancient/cultural Iranian festivals + standard US holidays + astronomical markers; zero Islamic religious occasions/lunar Hijri anywhere; external human-editable data files; automated content-policy scan test. -> **PASS**
- **IV. Visual Quality**: Category color slots in `FunctionalPalette`, `NO_COLOR` respected. -> **PASS**
- **V. Persian Text Handling**: Persian festival names paired with English names and aligned via `unicode-width`. -> **PASS**
- **VI. Code Quality**: Pure `events` module separated from `tui`, zero `unsafe`, zero warnings, unit + snapshot tests. -> **PASS**
- **VII. Project Language**: English code/docs/tests; structured English + Persian pairs for Jalali events. -> **PASS**
- **VIII. Simplicity and Growth**: Minimal `serde` + `toml` addition; clean extension point for future regions/themes. -> **PASS**

## Project Structure

### Documentation (this feature)

```text
specs/003-calendar-events/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── events-format.md
└── tasks.md
```

### Source Code (repository root)

```text
data/events/
├── jalali.toml          # Shipped default ancient Iranian festivals & season markers
└── gregorian.toml       # Shipped default US holidays & astronomical markers
src/
├── lib.rs               # Exposes `calendar`, `events`, and `tui`
├── main.rs
├── calendar/            # Existing pure date & grid core
├── events/
│   ├── mod.rs           # EventStore, loading/seeding from config dir, 60-day upcoming query
│   ├── model.rs         # EventCategory, DateRule, ComputedRule, CalendarEvent, EventOccurrence
│   ├── rules.rs         # Rule evaluator: Easter (Meeus), Chaharshanbe Suri, Meeus solstices/equinoxes
│   └── loader.rs        # TOML parsing, validation, friendly error formatting
└── tui/
    ├── mod.rs           # Event loop loading EventStore cleanly
    ├── state.rs         # Day cursor navigation, upcoming-events view toggle (`u`)
    └── render.rs        # Category color slots, grid markers, detail panel, 60-day upcoming view
tests/
├── round_trip.rs
├── tui_snapshot.rs
└── events_test.rs       # Rule verification (1900–2100), file removal, malformed TOML, content-policy scan
```

**Structure Decision**: Pure `src/events/` module (zero TUI dependencies) handles data loading, rule evaluation, and occurrence indexing; `src/tui/` consumes `EventStore` for markers, day details, and the 60-day upcoming view.

## Complexity Tracking

No Constitution Check violations. No complexity waivers needed.
