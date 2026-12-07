# Implementation Plan: Dual-Calendar Date Conversion Core

**Branch**: `001-date-conversion-core` | **Date**: 2026-12-07 | **Spec**: [spec.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/001-date-conversion-core/spec.md)

**Input**: Feature specification from `/specs/001-date-conversion-core/spec.md`

## Summary

Implement the pure, headless Rust date-conversion library core for **Yalda Calendar** (`yalda-calendar`). The module provides exact bidirectional Gregorian ↔ Jalali conversion across `1900-01-01` through `2100-12-31` Gregorian (approximately `1278-10-11` through `1479-10-10` Jalali), month-length and leap-year queries, weekday calculation, configurable week-start ordering (Saturday for Jalali; Sunday or Monday for Gregorian), English and Persian names for Jalali months and weekdays, local-clock "today" lookup, strict input/range validation, and Latin (default) vs. Persian digit formatting—all decoupled from any terminal UI or event data.

## Technical Context

**Language/Version**: Rust (stable toolchain, 2021 edition; verified on `rustc 1.100.1` / `cargo 1.100.1`)

**Primary Dependencies**: Minimal dependencies—`chrono` (with `clock` and `std` features, no default bloat) for safe local system date lookup (`today`) without `unsafe` FFI; all calendar conversion, validation, and formatting logic implemented in pure Rust with zero runtime or network dependencies.

**Storage**: N/A (pure in-memory date computation; no persistence in this feature)

**Testing**: `cargo test` (unit tests for anchors, leap years, month lengths, weekdays, digit formatting, error cases, and an exhaustive 73,414-day round-trip test over `1900-01-01..=2100-12-31`), plus `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.

**Target Platform**: Linux (primary) and Unix-like systems (macOS); headless library module usable without a terminal.

**Project Type**: Rust library + binary crate (`yalda-calendar`), with date logic isolated in a pure library module (`src/calendar/`).

**Performance Goals**: Exhaustive 73,414-day round-trip test completes in < 1 second; single-date conversions and month queries execute in sub-microsecond O(1) time; cold startup < 100 ms.

**Constraints**: 100% offline, zero `unsafe` code, zero compiler/clippy warnings, zero `dual-cal` references, no Islamic/lunar Hijri content, no UI or event/holiday logic in this feature.

**Scale/Scope**: Exact coverage of 201 Gregorian years (`1900-01-01` to `2100-12-31`, 73,414 days) and corresponding Jalali dates.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Language and Platform**: Rust stable (2021+ edition), crate/binary named `yalda-calendar`, no `dual-cal`, offline, no GUI/web/network, single binary. -> **PASS**
- **II. Date Correctness**: Exact Gregorian ↔ Jalali for 1900–2100, Esfand 29/30 leap-year rules, all 4 constitutional anchors tested, exhaustive round-trip tested, range bounds documented in code and docs, invalid/out-of-range dates rejected with explicit errors. -> **PASS**
- **III. Content Policy**: No Islamic religious occasions or lunar Hijri calendar anywhere in code, tests, fixtures, or docs. Out-of-scope events/holidays omitted cleanly. -> **PASS**
- **IV. Visual Quality**: Out of scope for this spec; no visual output included. -> **PASS**
- **V. Persian Text Handling**: Persian month/weekday names and optional Persian digits (`۰`–`۹`) with Latin digits (`0`–`9`) as default. -> **PASS**
- **VI. Code Quality**: Idiomatic Rust, zero `unsafe`, zero compiler/clippy warnings, `rustfmt`, pure library module decoupled from TUI, doc comments on public items, thorough unit tests. -> **PASS**
- **VII. Project Language**: All code, comments, identifiers, tests, and docs in English; user-facing Persian strings paired with English names in structured data. -> **PASS**
- **VIII. Simplicity and Growth**: Minimal dependencies, clean module boundaries open for future TUI and event layers. -> **PASS**

## Project Structure

### Documentation (this feature)

```text
specs/001-date-conversion-core/
├── plan.md              # This file (/speckit-plan command output)
├── research.md          # Phase 0 output (/speckit-plan command)
├── data-model.md        # Phase 1 output (/speckit-plan command)
├── quickstart.md        # Phase 1 output (/speckit-plan command)
├── contracts/           # Phase 1 output (/speckit-plan command)
│   └── date-core-api.md # Public Rust library module contract
└── tasks.md             # Phase 2 output (/speckit-tasks command - NOT created by /speckit-plan)
```

### Source Code (repository root)

```text
Cargo.toml
src/
├── lib.rs               # Exposes pure `calendar` library module
├── main.rs              # Minimal placeholder entry point for `yalda-calendar` binary
└── calendar/
    ├── mod.rs           # Public exports, `today()` helper, range constants
    ├── error.rs         # `DateError` enum for validation & range errors
    ├── gregorian.rs     # `GregorianDate`, leap-year & month-length rules, JDN math
    ├── jalali.rs        # `JalaliDate`, leap-year & month-length rules, JDN math, names
    ├── weekday.rs       # `Weekday`, `WeekStart`, English/Persian names, week ordering
    └── format.rs        # `DigitStyle` (Latin default, Persian optional) & digit formatting
tests/
└── round_trip.rs        # Integration tests: 73,414-day round-trip, anchors, boundaries
```

**Structure Decision**: Single Rust crate (`yalda-calendar`) with a `lib.rs` exposing `calendar` as a pure, terminal-independent library module, and `main.rs` as the binary entry point. This satisfies Constitution Principle VI (pure library module decoupled from TUI) while keeping the repository simple and ready for future TUI and event modules.

## Complexity Tracking

No Constitution Check violations. No complexity waivers needed.
