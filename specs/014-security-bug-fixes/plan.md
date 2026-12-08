# Implementation Plan: Security Hardening & Bug Fixes

**Branch**: `014-security-bug-fixes` | **Date**: 2026-12-09 | **Spec**: [spec.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/014-security-bug-fixes/spec.md)  
**Input**: Feature specification from `/specs/014-security-bug-fixes/spec.md`

## Summary

Remediate all security vulnerabilities and functional bugs identified in the full-project audit:
1. **Installer Hardening (`install.sh`)**: Strict semver validation for `--version` / `YC_TAG`, safe path validation for `YC_BIN_DIR` before shell RC edits, strict HTTP/HTTPS scheme check on `YC_BASE_URL`, `mktemp`-based staging in `YC_BIN_DIR`, and collision-free shell backup filenames.
2. **Rust Crash & Injection Fixes**: ASCII guard in `parse_color` to prevent UTF-8 slice panics, control-character sanitization in `events::loader`, and overflow-safe `i64` arithmetic in month clamping.
3. **Calendar & TUI Correctness Fixes**: Multi-year `upcoming_events` range calculation, year-straddling `render_app` event lookup (e.g., Jalali Dey), boundary Jalali `1278-10` / `1479` handling in compact & inline modes, `AppSettings` support in `CliCommand::Month` and `compact_interactive` in `settings.toml`, and consistent whitespace `XDG_CONFIG_HOME` handling.

## Technical Context

**Language/Version**: Rust (2021 edition, stable toolchain) + POSIX `sh` (`install.sh`)  
**Primary Dependencies**: `chrono`, `crossterm`, `ratatui`, `serde`, `toml`, `unicode-width` (no new dependencies)  
**Storage**: Local TOML files under `$XDG_CONFIG_HOME/yalda-calendar/` (`settings.toml`, `events/*.toml`)  
**Testing**: `cargo test --locked`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `tests/installer/run_tests.sh`  
**Target Platform**: Linux (primary) and Unix-like terminals  
**Project Type**: CLI + TUI binary (`yalda-calendar` / `ycal`) and per-user POSIX `sh` installer  
**Performance Goals**: Cold startup < 100 ms; eliminate 201-year event scan in `ycal month`  
**Constraints**: Zero `unsafe` code, zero new crate dependencies, 100% offline, Constitution Sections I–XI compliance  
**Scale/Scope**: Targeted fixes across 8 Rust source files and `install.sh`, plus regression tests

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Language and Platform**: Rust 2021, offline, no GUI/network in app. PASS.
- **II. Date Correctness**: Fixes boundary Jalali `1278-10` / `1479` and year-straddling event markers. PASS.
- **III. Content Policy**: No religious content added; event sanitization preserves cultural/secular content. PASS.
- **IV–V. Visual Quality & Persian Text**: Sanitization preserves Persian Unicode (`name_fa`) while stripping ASCII control/escape sequences. PASS.
- **VI. Code Quality**: Zero `unsafe`, zero Clippy warnings, `rustfmt` clean, unit & integration tests added. PASS.
- **VII–IX. Language, Simplicity, Quick Access**: Zero new dependencies; `ycal month` now respects `settings.toml` per deterministic precedence. PASS.
- **X. Documentation & Repository Hygiene**: `README.md` and `.gitignore` will be checked at completion; no user-facing CLI flags changed. PASS.
- **XI. Respect for the User**: Enhances installer safety (strict tag validation, safe `PATH` quoting/validation, atomic staging, non-colliding backups). PASS.

## Project Structure

### Documentation (this feature)

```text
specs/014-security-bug-fixes/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── security-and-bug-remediation.md
└── checklists/
    └── requirements.md
```

### Source Code (files to modify)

```text
install.sh                   # Tag validation, PATH injection guard, mktemp staging, backup suffix, URL scheme check
src/theme/color.rs           # ASCII check before slicing hex color strings
src/theme/settings.rs        # Support compact_interactive in default_mode
src/events/loader.rs         # Sanitize control/ANSI chars in events; trim XDG_CONFIG_HOME consistently
src/events/mod.rs            # Fix upcoming_events max_year for >365 day ranges
src/calendar/grid.rs         # Overflow-safe i64 arithmetic in clamp_*_month
src/cli/mod.rs               # Load AppSettings in Month; scope events lookup to grid years; surface warnings
src/cli/compact.rs           # Handle boundary Jalali 1278-10 and 1479 in year/dual/events
src/tui/render.rs            # Load events for all Gregorian years present in ctx.grid
src/tui/inline.rs            # Handle boundary Jalali 1278-10 toggle; honor target_tokens; install panic hook
```

## Complexity Tracking

No constitution violations or exceptions required.
