# Quickstart Validation: Dual-Calendar Date Conversion Core

**Feature**: `001-date-conversion-core` | **Date**: 2026-12-07

## Prerequisites

- Rust stable toolchain (`rustc` / `cargo`, 2021 edition or newer)
- `clippy` and `rustfmt` components installed

## Validation Commands

Run all checks from the repository root without a terminal UI:

1. **Format check**:
   ```bash
   cargo fmt --check
   ```
   Expected: exits `0` with no formatting diffs.

2. **Linter check (zero warnings)**:
   ```bash
   cargo clippy --all-targets -- -D warnings
   ```
   Expected: exits `0` with zero warnings.

3. **Full unit and integration test suite**:
   ```bash
   cargo test
   ```
   Expected: all tests pass in under 1 second, including:
   - Constitutional anchor tests (`1 Farvardin 1404` = `2025-03-21`, `1 Farvardin 1405` = `2026-03-21`, `30 Esfand 1403` = `2025-03-20`, `16 Azar 1405` = `2026-12-07`).
   - Exhaustive 73,414-day round-trip test (`1900-01-01` through `2100-12-31`).
   - Leap-year & month-length tests for both calendars.
   - Invalid/out-of-range date rejection tests.
   - Weekday, week-start ordering, bilingual name, `today()`, and Latin/Persian digit formatting tests.
