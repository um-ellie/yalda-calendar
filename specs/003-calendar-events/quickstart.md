# Quickstart Validation: Cultural & Holiday Calendar Events

**Feature**: `003-calendar-events` | **Date**: 2026-12-07

## Validation Commands

1. **Format & lint**:
   ```bash
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   ```
2. **Full test suite**:
   ```bash
   cargo test
   ```
   Verifies:
   - All initial Jalali and Gregorian events resolve accurately across `1900–2100` (`Nowruz 1405` = `2026-03-21`, `Thanksgiving 2026` = `2026-11-26`, `Easter 2026` = `2026-04-05`, computed `Chaharshanbe Suri`, and Meeus equinoxes/solstices).
   - Editing or removing an event from a TOML file on disk updates the loaded events without recompiling, and malformed TOML returns friendly non-fatal errors.
   - Content-policy scan confirms zero Islamic religious occasions in shipped data and documentation.
   - `TestBackend` snapshot tests verify grid event markers, selected-day detail panel, and 60-day upcoming events list view.
