# Research: Non-Interactive CLI One-Shot Mode

**Feature**: `006-cli-oneshot-mode`  
**Date**: 2026-12-07

## 1. Zero-Dependency Argument Parsing & JSON Output

- **Decision**: Implement a focused, dependency-free CLI argument parser (`src/cli/args.rs`) and JSON formatter (`src/cli/json.rs`).
- **Rationale**: Keeps the dependency tree minimal (Constitution VIII) and cold startup fast (<100 ms) while supporting exact subcommand ergonomics (`today`, `convert`, `events`, `month`), flags (`--json`, `--help`/`-h`, `--version`/`-V`, `--gregorian`/`-g`, `--jalali`/`-j`, `--from`, `--days`), and concise friendly English error messages.
- **Alternatives Considered**:
  - Adding `clap` and `serde_json`: Rejected to avoid ~40+ transitive crates for 4 small subcommands and 4 JSON schemas.

## 2. TTY-Aware Colorization via Central Theme

- **Decision**: Detect whether stdout is a terminal using `std::io::IsTerminal::is_terminal(&std::io::stdout())`. When both `is_tty == true`, `format == OutputFormat::Text`, and `ColorCapability::detect_from_env() != ColorCapability::Monochrome`, emit ANSI escape sequences derived directly from `ResolvedTheme` (`src/theme/`); when piped or `--json` or `NO_COLOR`, emit zero ANSI escape codes.
- **Rationale**: Guarantees piped output never contains escape codes while TTY output shares the exact same central theme colors as the interactive TUI (zero hard-coded colors).

## 3. Explicit Calendar Disambiguation for `convert` & `month`

- **Decision**:
  - `yalda-calendar convert` requires an explicit calendar via `--gregorian`/`-g`, `--jalali`/`-j`, or `g:`/`j:` prefix (e.g., `yalda-calendar convert --jalali 1405-09-16` or `yalda-calendar convert j:1405-09-16`). Bare `2026-12-07` without flag or prefix is rejected with a friendly disambiguation hint.
  - `yalda-calendar month` accepts optional `[YYYY-MM]` with `--gregorian`/`-g` (default) or `--jalali`/`-j` (or `g:`/`j:` prefix), defaulting to the current month when omitted.
- **Rationale**: Eliminates all ambiguity between Gregorian and Jalali dates.

## 4. Non-Interactive Static Month Grid

- **Decision**: Reuse `MonthGrid::build_gregorian` / `MonthGrid::build_jalali` and `EventStore::events_in_gregorian_year` to format a clean, rounded-border static month table to stdout without entering crossterm raw mode or alternate screen.
- **Rationale**: Works identically with or without a TTY and guarantees 100% date/weekday consistency with the TUI.
