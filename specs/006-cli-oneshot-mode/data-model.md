# Data Model: Non-Interactive CLI One-Shot Mode

**Feature**: `006-cli-oneshot-mode`  
**Date**: 2026-12-07

## Entities

### 1. `OutputFormat`
| Variant | Description |
|---------|-------------|
| `Text` | Human-readable text (TTY-colored via `ResolvedTheme` when stdout is a TTY and color is enabled; plain text when piped) |
| `Json` | Compact, valid JSON with zero ANSI escape codes |

### 2. `CliCommand`
| Variant | Fields | Description |
|---------|--------|-------------|
| `Interactive` | — | Default when invoked with no arguments; launches TUI |
| `Today` | `format: OutputFormat` | Prints today's dual date |
| `Convert` | `calendar: CalendarMode`, `date: String`, `format: OutputFormat` | Converts explicit Gregorian or Jalali date |
| `Events` | `from: Option<String>`, `days: u16`, `format: OutputFormat` | Lists events in `[from, from + days]` (default `from = today`, `days = 30`) |
| `Month` | `calendar: CalendarMode`, `month: Option<String>`, `format: OutputFormat` | Prints static month grid (default current month) |
| `Help` | `topic: Option<&'static str>` | Prints usage help and exits `0` |
| `Version` | — | Prints `yalda-calendar <version>` and exits `0` |
