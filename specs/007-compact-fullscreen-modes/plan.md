# Implementation Plan: Compact and Full-Screen Display Modes

**Branch**: `007-compact-fullscreen-modes` | **Date**: 2026-12-07 | **Spec**: [spec.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/007-compact-fullscreen-modes/spec.md)

**Input**: Feature specification from `/specs/007-compact-fullscreen-modes/spec.md`

## Summary

Add two first-class display modes to `yalda-calendar`—a fast, scrollback-friendly non-interactive compact mode (`ycal` / `-c`) and a responsive full-screen interactive mode (`yalda-calendar` / `-f`) with concrete terminal breakpoints—plus a lower-priority compact inline interactive mode (`-i`), short executable alias `ycal`, combinable single-letter flags, shorthand date/period parsing, reorganized `--help`, and unified fault-tolerant `settings.toml` configuration. Both modes share the pure `calendar` date core, `events` store, and `theme` palette/color degradation.

## Technical Context

**Language/Version**: Rust (stable toolchain, 2021 edition)  
**Primary Dependencies**: `chrono`, `crossterm` (0.28), `ratatui` (0.29), `serde`, `toml` (0.8), `unicode-width` (0.2) — no new external crates required  
**Storage**: Local read-only TOML configuration (`~/.config/yalda-calendar/settings.toml`) and existing event data files  
**Testing**: `cargo test` (unit + snapshot tests across widths 24..160+, Gregorian/Jalali primary, straddling months, CLI parsing, settings fault tolerance)  
**Target Platform**: Linux (primary) and Unix-like systems (macOS), terminal-only, 100% offline  
**Project Type**: Single Rust crate (`yalda-calendar`) providing two binary targets (`yalda-calendar` and `ycal`)  
**Performance Goals**: Compact mode `< 30 ms` end-to-end; cold startup `< 100 ms`; instantaneous month navigation  
**Constraints**: Zero ANSI codes when piped or `NO_COLOR` set; zero alternate-screen/clear-screen in compact mode; display-width alignment for RTL Persian text; strict `flags > settings > defaults` precedence  
**Scale/Scope**: Extends existing `cli`, `theme/settings`, `tui`, and `calendar` modules while keeping all existing commands (`today`, `convert`, `events`, `month`, `--json`, `--help`, `--version`) backward-compatible

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Language and Platform**: PASS — Pure Rust (2021 edition), crate name `yalda-calendar`, adds `ycal` alias binary pointing to the same program, terminal-only, 100% offline, zero new runtime dependencies.
- **II. Date Correctness**: PASS — Reuses `crate::calendar` pure conversion and grid logic identically across compact, inline interactive, and full-screen modes.
- **III. Content Policy**: PASS — No new events or religious occasions added; reuses existing `EventStore`.
- **IV. Visual Quality**: PASS — Uses central `ResolvedTheme` and `ColorCapability` (truecolor → 256 → 16 → monochrome, `NO_COLOR`, zero ANSI when piped).
- **V. Persian Text Handling**: PASS — Uses `unicode-width` (`UnicodeWidthStr`) for all compact grid/title alignment, Latin digits default, `persian_digits` setting supported.
- **VI. Code Quality**: PASS — Pure `calendar` module remains free of TUI dependencies; zero `unsafe`; `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test` enforced.
- **VII. Project Language**: PASS — English identifiers, comments, help text, and structured EN/FA data.
- **VIII. Simplicity and Growth**: PASS — Zero new crate dependencies; sub-30ms compact rendering.
- **IX. Quick Access First**: PASS — Directly implements `ycal` alias, single-letter combinable flags, short subcommands (`t`, `e`, `m`, `f`), scrollback-friendly compact mode, responsive full-screen mode, and `flags > settings > defaults` precedence.

*Post-Design Re-Check*: PASS — All Phase 1 artifacts (`research.md`, `data-model.md`, `contracts/cli-and-settings.md`, `quickstart.md`) adhere to all nine principles with zero violations.

## Project Structure

### Documentation (this feature)

```text
specs/007-compact-fullscreen-modes/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
└── contracts/
    └── cli-and-settings.md
```

### Source Code (repository root)

```text
Cargo.toml                  # Add [[bin]] targets for yalda-calendar and ycal
src/
├── lib.rs                  # Export shared app entry point & modules
├── main.rs                 # yalda-calendar binary entry point
├── bin/
│   └── ycal.rs             # ycal binary entry point (invokes shared entry point)
├── calendar/               # Pure date/grid logic (add shorthand target helpers if needed; zero TUI deps)
├── theme/
│   └── settings.rs         # Unified fault-tolerant AppSettings (default_mode, layout, primary_calendar, week_start, show_events, persian_digits, theme)
├── cli/
│   ├── args.rs             # Combinable flags, last-flag-wins, short aliases, shorthand targets, reorganized --help
│   ├── mod.rs              # Dispatch, TTY fallback, width resolution, existing commands
│   └── compact.rs          # Compact renderer (dual, merged, single, -3, -y, -t, -e) + snapshot tests
└── tui/
    ├── mod.rs              # Full-screen lifecycle + too-small compact fallback handling
    ├── render.rs           # Responsive breakpoints (VeryLarge 160x40, Medium 90x28, Small 40x16, TooSmall)
    ├── state.rs            # View switching & breakpoint state
    └── inline.rs           # Compact interactive mode (-i / --inline) with scrollback cleanup & fallback
```

**Structure Decision**: Keep the single-crate layout (`src/`) and extend existing modules cleanly, adding `src/bin/ycal.rs`, `src/cli/compact.rs`, and `src/tui/inline.rs`.

## Complexity Tracking

No constitution violations; no complexity exceptions required.
