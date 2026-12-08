# Usage & Settings Reference

**English** | [فارسی](usage.fa.md) · [Back to README](../README.md)

Yalda Calendar ships two binary entry points:
- `ycal` — defaults to **compact** non-interactive scrollback mode.
- `yalda-calendar` — defaults to **full-screen** interactive TUI mode.

## Quick Start

```sh
ycal                 # Compact calendar for this month
ycal -3              # 3-month compact view
ycal -y              # Whole-year compact view
ycal -e              # Compact calendar with this month's events
ycal -f              # Full-screen interactive TUI
ycal -i              # Compact inline interactive mode (~10-12 lines)
yalda-calendar       # Full-screen interactive TUI

ycal -j              # Jalali-primary compact calendar
ycal azar 1405       # Jump to Azar 1405
ycal 3 2027          # March 2027
ycal next 2          # Two months ahead (also: prev, prev 2, +1)
```

## Full CLI Reference

Run `ycal -h` for a 20-line summary, `ycal <command> --help` for subcommand options, `man ycal` (or `man yalda-calendar`) for the full Unix manual, or `ycal --help` for the grouped reference below:

```text
Yalda Calendar - Dual Gregorian & Jalali terminal calendar

Usage: ycal [OPTIONS] [TARGET]
       ycal <COMMAND> [ARGS]

Commands:
  today, t    Print today's date in both calendars
  events, e   List upcoming cultural and civic events
  month, m    Print a static dual-calendar month grid
  full, f     Launch full-screen interactive TUI
  convert     Convert a date between Gregorian and Jalali
  help        Print this help (or 'help <COMMAND>')

Mode:
  -c, --compact      Non-interactive scrollback calendar (default for ycal)
  -f, --full         Full-screen interactive TUI (default for yalda-calendar)
  -i, --inline       Compact inline interactive mode

Layout:
  -d, --dual         Dual layout: side-by-side Gregorian and Jalali grids
  -m, --merged       Merged layout: single grid with secondary dates in each cell
  -s, --single       Single layout: primary calendar grid only

Calendar:
  -g, --gregorian    Use Gregorian as the primary calendar
  -j, --jalali       Use Jalali (Persian) as the primary calendar

Range:
  -3                 Show three months (previous, current, and next)
  -y, --year         Show the full 12-month year view

Other:
  -e, --events       Show events below the calendar
  -t, --today        Print a one-line today summary above the calendar
  -w, --width <N>    Force output width in columns
      --json         Output JSON (supported by today, events, month, convert)
  -h, --help         Print short ('-h') or full ('--help') help
  -V, --version      Print version information

Examples:
  ycal -3e           3-month view with events
  ycal azar 1405     Jump to Azar 1405
  ycal events --days 14 --json
```

**Precedence & non-TTY behavior**: Command-line flags always override `settings.toml` (and when conflicting flags are passed, the last flag wins), and `settings.toml` always overrides built-in defaults. When `stdout` is not a terminal (for example, when piped), `-f`, `-i`, and `default_mode = "full"` fall back to non-interactive compact output with zero ANSI color codes.

## Display Modes

- **Compact Mode (`ycal` / `-c`)**: Prints a scrollback-friendly calendar to your terminal in milliseconds and exits. Supports `dual` (side-by-side), `merged` (single grid with secondary dates inside each cell), and `single` layouts that adapt to your terminal width.
- **Full-Screen Mode (`yalda-calendar` / `-f`)**: Responsive interactive TUI with Month, Year, and 60-day Upcoming Events views, quick date jump (`g`), and event search (`/`).
- **Inline Interactive Mode (`-i` / `--inline`)**: Browse months and years in ~10–12 lines of normal terminal scrollback without switching to an alternate screen.

**Date range limits**: Conversions are exact for Gregorian years `1900–2100` (`1279–1479` Jalali), including Jalali leap years.

## Interactive Keybindings

### Full-Screen Mode (`yalda-calendar` / `-f`)

| Key | Action |
| --- | --- |
| `h` / `Left`, `l` / `Right` | Move one day (Month view) or one month (Year view) |
| `k` / `Up`, `j` / `Down` | Move one week (Month view) or one row (Year view) |
| `[` / `PageUp`, `]` / `PageDown` | Previous / next month (Month view) or year (Year view) |
| `{`, `}` | Previous / next year |
| `Tab` or `m` | Toggle primary calendar (Gregorian / Jalali) |
| `t` | Jump to today |
| `1` | Switch to Month view |
| `2` or `y` | Toggle Year overview (`Enter` opens selected month) |
| `3` or `u` | Toggle 60-day Upcoming Events view |
| `g` | Open quick date jump prompt |
| `/` | Open event search prompt |
| `c` or `Enter` (when `< 40×16`) | Print compact mode output and exit |
| `q`, `Esc`, `Ctrl+c` | Quit (or return to Month view from sub-views) |

### Inline Interactive Mode (`-i` / `--inline`)

| Key | Action |
| --- | --- |
| `Left` / `h` / `p`, `Right` / `l` / `n` | Previous / next month |
| `Up` / `k`, `Down` / `j` | Previous / next year |
| `t` | Jump to today's month |
| `Tab` or `m` | Toggle primary calendar |
| `q`, `Esc`, `Ctrl+c` | Quit and leave a clean final calendar in scrollback |

## Settings Reference (`settings.toml`)

Stored at `${XDG_CONFIG_HOME:-$HOME/.config}/yalda-calendar/settings.toml`. Unknown keys or invalid values print a short warning to `stderr`, skip only that entry, and continue with defaults:

| Key | Allowed Values | Default |
| --- | --- | --- |
| `default_mode` | `"compact"`, `"full"` | By binary (`ycal` → `"compact"`, `yalda-calendar` → `"full"`) |
| `layout` | `"auto"`, `"dual"`, `"merged"`, `"single"` | `"auto"` |
| `primary_calendar` | `"gregorian"`, `"jalali"` | `"gregorian"` |
| `week_start` | `"sunday"`, `"monday"`, `"saturday"` | `"sunday"` (Jalali always starts Saturday) |
| `show_events` | `true`, `false` | `false` |
| `persian_digits` | `true`, `false` | `false` |
| `theme` | `"pastel-bloom"`, `"pastel-daylight"`, `"high-contrast"` | `"pastel-bloom"` |
| `[theme_overrides]` | `<role> = "#RRGGBB" \| "<ansi>" \| "reset"` | None |
