# Contract: TOML Event Data Format & TUI Controls

**Feature**: `003-calendar-events` | **Date**: 2026-12-07

## Event TOML File Schema

Files live in `$XDG_CONFIG_HOME/yalda-calendar/events/` (default `~/.config/yalda-calendar/events/`) as `jalali.toml` and `gregorian.toml`.

```toml
[[events]]
name_en = "Nowruz (Day 1)"
name_fa = "نوروز"
description = "Persian New Year, celebrating the arrival of spring at the vernal equinox."
category = "iranian_festival"
rule = { type = "fixed_jalali", month = 1, day = 1 }
```

Supported `rule.type` values:
- `fixed_jalali`: `month` (`1..=12`), `day` (`1..=31`)
- `fixed_gregorian`: `month` (`1..=12`), `day` (`1..=31`)
- `nth_weekday_gregorian`: `month` (`1..=12`), `weekday` (`"sunday"`..`"saturday"`), `nth` (`1..=5`)
- `last_weekday_gregorian`: `month` (`1..=12`), `weekday` (`"sunday"`..`"saturday"`)
- `computed`: `rule` (`"easter_sunday"`, `"chaharshanbe_suri"`, `"march_equinox"`, `"june_solstice"`, `"september_equinox"`, `"december_solstice"`)

## TUI Controls (Extended)

| Key(s) | Action |
|---|---|
| `←` / `h`, `→` / `l` | Move day cursor backward / forward by 1 day (crosses month boundaries) |
| `↑` / `k`, `↓` / `j` | Move day cursor backward / forward by 1 week (7 days) |
| `[` / `PgUp`, `]` / `PgDn` | Previous / next month |
| `{`, `}` | Previous / next year |
| `t` | Jump cursor to today |
| `Tab` / `m` | Toggle `GregorianPrimary` ↔ `JalaliPrimary` |
| `u` | Toggle 60-day Upcoming Events list view |
| `q`, `Esc`, `Ctrl+C` | Quit and restore terminal |
