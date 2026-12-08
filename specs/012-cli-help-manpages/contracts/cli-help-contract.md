# Contract: CLI Help Text & Man Pages

**Feature**: `012-cli-help-manpages` | **Date**: 2026-12-08

## 1. Short Help (`-h`) Contract

Triggered by `ycal -h`, `yalda-calendar -h`, or `-h` alongside top-level options.
Must be <= 22 lines (target ~20 lines), plain English, exiting with code `0`.

Required structure:
1. One-line description: `Yalda Calendar - Dual Gregorian & Jalali terminal calendar`
2. Usage (two lines: options form and command form):
   ```text
   Usage: ycal [OPTIONS] [TARGET]
          ycal <COMMAND> [ARGS]
   ```
3. Commands with aliases:
   - `today, t`
   - `events, e`
   - `month, m`
   - `full, f`
   - `convert`
4. Most common options only (`-j`, `-g`, `-3`, `-y`, `-e`, `-f`, `--json`, `-h`, `-V`)
5. Two short examples (e.g., `ycal -3e`, `ycal azar 1405`)
6. Final line: `See 'man ycal' for more.`

## 2. Long Help (`--help` / `help`) Contract

Triggered by `ycal --help`, `yalda-calendar --help`, `ycal help`, or `--help` alongside top-level options. Exits with code `0`.

Required option groups (all supported flags included, one-line explanation each):
- **Mode**:
  - `-c, --compact` — Non-interactive scrollback calendar (default for `ycal`)
  - `-f, --full` — Full-screen interactive TUI (default for `yalda-calendar`)
  - `-i, --inline` — Compact inline interactive mode
- **Layout**:
  - `-d, --dual` — Dual layout: side-by-side Gregorian and Jalali month grids
  - `-m, --merged` — Merged layout: single grid with secondary calendar dates inside each cell
  - `-s, --single` — Single layout: primary calendar grid only
- **Calendar**:
  - `-g, --gregorian` — Use Gregorian as the primary calendar
  - `-j, --jalali` — Use Jalali (Persian) as the primary calendar
- **Range**:
  - `-3` — Show three months (previous, current, and next)
  - `-y, --year` — Show the full 12-month year view
- **Other**:
  - `-e, --events` — Show cultural and civic events below the calendar
  - `-t, --today` — Print a one-line today summary above the calendar
  - `-w, --width <N>` — Force output width in columns
  - `--json` — Output JSON (supported by `today`, `events`, `month`, `convert`)
  - `-h, --help` — Show short (`-h`) or full (`--help`) help
  - `-V, --version` — Print version information

Also includes **Commands** (with aliases) and **Examples**, plus `See 'man ycal' for more.`.

## 3. Subcommand `--help` (and `-h`) Contract

Each subcommand (and its alias) prints its own focused help and exits `0`:
- `events` / `e`: Description, `Usage: ycal events [--from <DATE>] [--days <N>] [--json]`, options `--from <DATE>`, `--days <N>`, `--json`, `-h, --help`.
- `month` / `m`: Description, `Usage: ycal month [-g|-j] [<TARGET>] [--json]`, options `-g, --gregorian`, `-j, --jalali`, `--json`, `-h, --help`.
- `convert`: Description, `Usage: ycal convert (-g|-j) <DATE> [--json]` (notes `g:`/`j:` prefix), options `-g, --gregorian`, `-j, --jalali`, `--json`, `-h, --help`.
- `today` / `t`: Description, `Usage: ycal today [--json]`, options `--json`, `-h, --help`.
- `full` / `f`: Description, `Usage: ycal full`, options `-h, --help`.

## 4. Man Pages Contract (`man/ycal.1`, `man/yalda-calendar.1`)

- `man/yalda-calendar.1` contains `.so man1/ycal.1`.
- `man/ycal.1` renders cleanly with `man -l man/ycal.1` and `mandoc -Tlint man/ycal.1` (zero warnings/errors).
- Covers: `NAME`, `SYNOPSIS`, `DESCRIPTION` (`ycal` compact default vs. `yalda-calendar` full-screen default), `COMMANDS` (with aliases), `OPTIONS` (all groups + `dual`/`merged`/`single` + "last conflicting flag wins" rule), `DATE TARGETS`, `EXAMPLES`, `EXIT STATUS` (`0` success, `1` error), `FILES`, `SEE ALSO`.
