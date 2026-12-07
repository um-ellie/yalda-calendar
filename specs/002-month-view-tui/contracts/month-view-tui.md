# Contract: Month View TUI & Keybindings

**Feature**: `002-month-view-tui` | **Date**: 2026-12-07

## Minimum Terminal Dimensions

- **Minimum Width**: `52` columns
- **Minimum Height**: `18` rows
- Below `52×18`, the renderer MUST display a centered `"Terminal too small (min 52x18)"` message and MUST NOT render a broken grid.

## Keybindings

| Key(s) | Action |
|---|---|
| `←` or `h` | Previous month (clamped to `1900-01` / `1278-10`) |
| `→` or `l` | Next month (clamped to `2100-12` / `1479-10`) |
| `↑` or `k` | Previous year (clamped to supported range) |
| `↓` or `j` | Next year (clamped to supported range) |
| `t` | Jump to today's local month |
| `Tab` or `m` | Toggle `GregorianPrimary` ↔ `JalaliPrimary` |
| `q`, `Esc`, `Ctrl+C` | Quit and restore terminal |

## Layout Regions

1. **Header**: Rounded-border box showing `primary_title` and `secondary_overlap` (with Persian month names aligned by terminal display width).
2. **Weekday Row**: 7 equal-width columns ordered by `WeekStart` (`Sunday`/`Monday` for Gregorian-primary; `Saturday` for Jalali-primary).
3. **Month Grid**: Up to 6 week rows × 7 day cells; each cell shows primary day number prominently and secondary day number alongside/below it, with today highlighted, weekends distinguished, and out-of-month days dimmed (or blank when `OutOfMonthDisplay::Hidden`).
4. **Footer**: Concise single-line keybinding legend (`←/h →/l Month  ↑/k ↓/j Year  t Today  Tab/m Mode  q/Esc Quit`).
