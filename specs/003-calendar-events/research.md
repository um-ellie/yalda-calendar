# Research: Cultural & Holiday Calendar Events

**Feature**: `003-calendar-events` | **Date**: 2026-12-07

## 1. Plain Human-Editable Data Format

- **Decision**: Use TOML (`serde` + `toml`) for `jalali.toml` and `gregorian.toml`, shipped in `data/events/` and seeded to `$XDG_CONFIG_HOME/yalda-calendar/events/` (or `~/.config/yalda-calendar/events/`).
- **Rationale**: TOML is human-friendly, supports `#` comments, and `toml::from_str` provides exact line/column error messages when a user makes an edit mistake.

## 2. Movable Event Algorithms

- **Easter Sunday**: Anonymous Gregorian algorithm (Meeus/Jones/Butcher), exact O(1) arithmetic for all Gregorian years `1900–2100` (e.g., `2026-04-05`).
- **Chaharshanbe Suri**: Computed by taking `1 Farvardin` of the target Jalali year and stepping backward from `nowruz_jdn - 1` to the immediately preceding `Weekday::Tuesday` (e.g., `2026-03-17` for `1405` Nowruz).
- **Astronomical Solstices & Equinoxes**: Jean Meeus (*Astronomical Algorithms*, Ch. 27) polynomial + 24-term periodic series for JDE of March Equinox, June Solstice, September Equinox, and December Solstice, converted to UTC Gregorian date. No year lookup tables needed.
