# Interface Contracts: CLI, Width Resolution, Breakpoints, and Settings

**Feature**: `007-compact-fullscreen-modes`  
**Date**: 2026-12-07

## 1. Executable & Mode Dispatch Contract

- Two binary names invoke the same program: `yalda-calendar` and `ycal`.
- Default mode when no mode flag (`-c`/`--compact`, `-f`/`--full`, `-i`/`--inline`) and no subcommand is given:
  1. If `settings.default_mode` is set (`"compact"` or `"full"`), use it for **both** binaries.
  2. Otherwise: `ycal` → `Compact`; `yalda-calendar` → `FullScreen`.
- Non-TTY safety rule: If `stdout` is not a TTY, `FullScreen` and `CompactInteractive` MUST NEVER start; both automatically fall back to `Compact` output.

## 2. Flag & Subcommand Contract

### Mode Flags (last flag wins)
- `-c`, `--compact`: Non-interactive compact mode.
- `-f`, `--full`: Full-screen interactive mode.
- `-i`, `--inline`: Compact inline interactive mode.

### Compact Layout Flags (last flag wins)
- `-d`: Force `dual` layout.
- `-m`: Force `merged` layout.
- `-s`: Force `single` layout.

### Primary Calendar Flags (last flag wins)
- `-g`: Gregorian primary.
- `-j`: Jalali primary.

### Compact Extras & Width
- `-3`: Show previous, current, and next month.
- `-y`: Show whole-year view.
- `-e`: Include this month's events below the grid.
- `-t`: Print one-line today summary above the grid.
- `-w <N>` / `-w<N>`: Force output width to `N` columns (`N >= 1`; invalid/zero returns exit code 1 with friendly stderr error).
- Single-letter flags may be combined (e.g., `-3e`, `-jy`, `-de`).

### Subcommands & Short Aliases
- `t` → `today` (`[--json]`)
- `e` → `events` (`[--from <DATE>] [--days <N>] [--json]`)
- `m` → `month` (`[-g|-j] [<TARGET>] [--json]`)
- `f` → `full` (launches full-screen mode)
- Existing commands preserved identically: `today`, `convert`, `events`, `month`, `--json`, `--help`/`-h`, `--version`/`-V`.

### Shorthand Target Grammar (Compact & `month`)
- `<month>`: `1`–`12` (primary calendar), or English/Persian month name (full or abbreviated; selects its own calendar regardless of primary setting).
- `<year>`: 4-digit year (`1279`–`1479` → Jalali, `1900`–`2100` → Gregorian).
- `<month> <year>`: e.g., `3 2027`, `azar 1405`, `آذر 1405`.
- `next [N]`, `prev [N]`, `+N`: relative month offset (`N >= 1`, default `1`). Negative `-2` is NOT an offset.

### `--help` Contract
- Starts with a **Quick Start** section showing the shortest common commands (`ycal`, `ycal -3e`, `ycal -j`, `ycal t`, `ycal -f`, etc.).
- Followed by full flag/subcommand reference, explicitly noting **last-flag-wins** for conflicting `-c`/`-f`/`-i`, `-d`/`-m`/`-s`, and `-g`/`-j` flags.
- `convert` is listed last.
- `ycal --help` fits within 24 lines (one standard 80×24 terminal screen).

## 3. Output Width Resolution Contract

Compact mode determines available width in exact order:
1. `-w N` flag if supplied.
2. Real terminal width (`crossterm::terminal::size`) if `stdout` is a TTY.
3. `COLUMNS` environment variable (parsed as positive integer).
4. Built-in default `80`.

## 4. Full-Screen Breakpoint Contract

| Breakpoint | Condition (`cols × rows`) | Layout |
|---|---|---|
| `TooSmall` | `cols < 40 \|\| rows < 16` | Offers compact mode output (`c`/`Enter`) or quit (`q`/`Esc`) |
| `Small` | `>= 40×16` and (`cols < 90 \|\| rows < 28`) | Single month grid + footer |
| `Medium` | `>= 90×28` and (`cols < 160 \|\| rows < 40`) | Single month grid + day details panel + footer |
| `VeryLarge` | `>= 160×40` | Multi-month grid + events panel + upcoming events list + footer |

## 5. `settings.toml` Contract

- Location: `$XDG_CONFIG_HOME/yalda-calendar/settings.toml` or `~/.config/yalda-calendar/settings.toml`.
- Keys: `default_mode`, `layout`, `primary_calendar`, `week_start`, `show_events`, `persian_digits`, `theme`, `theme_overrides`.
- On unknown key or invalid value: emit one short warning to `stderr` naming both the key and the file path, ignore only that entry, and continue with defaults.
