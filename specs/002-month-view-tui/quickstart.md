# Quickstart Validation: Terminal Month View

**Feature**: `002-month-view-tui` | **Date**: 2026-12-07

## Validation Commands

1. **Format & lint**:
   ```bash
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   ```
2. **Headless unit + snapshot test suite**:
   ```bash
   cargo test
   ```
   Verifies:
   - Month grid generation for both `GregorianPrimary` and `JalaliPrimary` modes, overlapping month headers, boundary clamping (`1900-01`, `2100-12`), and custom weekend settings.
   - `TestBackend` snapshot-style rendering tests: aligned 7-column borders with Persian month names, today highlight, dimmed vs. hidden out-of-month days, `NO_COLOR` mode, and `"Terminal too small"` fallback below `52×18`.
3. **Interactive terminal smoke test**:
   ```bash
   cargo run
   ```
   Verify current month renders cleanly, navigate with arrows and `h`/`j`/`k`/`l`, toggle mode with `Tab`/`m`, jump to today with `t`, resize terminal below `52×18` and back, and exit cleanly with `q`, `Esc`, or `Ctrl+C`.
