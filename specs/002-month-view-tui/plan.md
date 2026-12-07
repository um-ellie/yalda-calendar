# Implementation Plan: Terminal Month View

**Branch**: `002-month-view-tui` | **Date**: 2026-12-07 | **Spec**: [spec.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/002-month-view-tui/spec.md)

**Input**: Feature specification from `/specs/002-month-view-tui/spec.md`

## Summary

Build the interactive terminal month view for **Yalda Calendar** (`yalda-calendar`) on top of the pure `calendar` library module. Pure month-grid layout calculation (6-week × 7-day cell matrix, overlapping month/year header metadata, clamping within `1900–2100` Gregorian, weekend/today/adjacent-month flags) lives in `src/calendar/grid.rs`, while terminal lifecycle (`TerminalGuard` + panic hook), key-event handling, and `ratatui` rendering (with `TestBackend` snapshot-style tests) live in `src/tui/`.

## Technical Context

**Language/Version**: Rust (stable toolchain, 2021 edition; `rustc 1.100.1`)

**Primary Dependencies**:
- `chrono` (existing, `clock` + `std` features)
- `ratatui` (TUI layout/widgets + `TestBackend` for headless rendering tests)
- `crossterm` (terminal raw mode, alternate screen, keyboard/resize events)
- `unicode-width` (explicit terminal display-width measurement for Persian header text)

**Storage**: N/A (in-memory `ViewSettings` with sensible defaults; config file persistence is out of scope for this feature)

**Testing**: `cargo test` (unit tests for month grid math & navigation clamping, headless `ratatui::backend::TestBackend` snapshot-style rendering tests for both modes, Persian headers, small-terminal fallback, hidden vs. dimmed adjacent days, and `NO_COLOR`), plus `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.

**Target Platform**: Linux (primary) and Unix-like systems (macOS) in any standard terminal emulator.

**Project Type**: Rust library + binary crate (`yalda-calendar`).

**Performance Goals**: Cold startup < 100 ms; instant (< 1 ms) month-to-month navigation and redraws.

**Constraints**: 100% offline, zero `unsafe` code, zero compiler/clippy warnings, terminal always restored on exit (including `q`, `Esc`, `Ctrl+C`, errors, or panics), display-width alignment for Persian strings, no events/holidays/year-view/custom-theme yet.

**Scale/Scope**: All months in `1900-01` through `2100-12` Gregorian (`1278-10` through `1479-10` Jalali) in both `GregorianPrimary` and `JalaliPrimary` modes.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Language and Platform**: Rust stable, `yalda-calendar`, no `dual-cal`, terminal-only, offline, single binary. -> **PASS**
- **II. Date Correctness**: Uses the verified `calendar` core; clamps cleanly at `1900-01-01..=2100-12-31`. -> **PASS**
- **III. Content Policy**: No Islamic occasions, no lunar Hijri, no events/holidays in this feature. -> **PASS**
- **IV. Visual Quality**: Plain functional palette respecting `NO_COLOR` (full pastel theme deferred per spec scope), Unicode box drawing with rounded corners, readable on dark/light backgrounds. -> **PASS**
- **V. Persian Text Handling**: Display-width-based alignment (`unicode-width`), Latin digits default with Persian digits optional, RTL text confined to bounded header cells. -> **PASS**
- **VI. Code Quality**: Zero `unsafe`, zero compiler/clippy warnings, `rustfmt`, pure `calendar` logic separated from `tui` layer, snapshot-style rendering tests via `TestBackend`. -> **PASS**
- **VII. Project Language**: English code/docs/tests; structured English + Persian month/weekday pairs. -> **PASS**
- **VIII. Simplicity and Growth**: Minimal, well-maintained crates (`ratatui`, `crossterm`, `unicode-width`); clean separation for future theme and event layers. -> **PASS**

## Project Structure

### Documentation (this feature)

```text
specs/002-month-view-tui/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output
│   └── month-view-tui.md
└── tasks.md             # Phase 2 output (/speckit-tasks)
```

### Source Code (repository root)

```text
Cargo.toml
src/
├── lib.rs               # Exposes `calendar` and `tui` modules
├── main.rs              # Launches TUI event loop with TerminalGuard
├── calendar/
│   ├── mod.rs           # Re-exports `grid` types
│   ├── error.rs
│   ├── format.rs
│   ├── gregorian.rs
│   ├── jalali.rs
│   ├── weekday.rs
│   └── grid.rs          # Pure MonthGrid, DayCell, CalendarMode, ViewSettings, navigation
└── tui/
    ├── mod.rs           # Event loop, key handling, TerminalGuard (RAII + panic hook)
    ├── state.rs         # AppState (mode, focused year/month, settings, quit flag)
    └── render.rs        # Ratatui rendering, plain functional palette (NO_COLOR), small-terminal guard
tests/
├── round_trip.rs
└── tui_snapshot.rs      # Headless TestBackend snapshot tests (modes, resize, alignment, NO_COLOR)
```

**Structure Decision**: Pure calendar grid construction and navigation math reside in `src/calendar/grid.rs` (zero TUI dependencies), while `src/tui/` handles only terminal lifecycle, key dispatch, and `ratatui` rendering.

## Complexity Tracking

No Constitution Check violations. No complexity waivers needed.
