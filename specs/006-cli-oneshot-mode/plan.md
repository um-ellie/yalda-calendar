# Implementation Plan: Non-Interactive CLI One-Shot Mode

**Branch**: `006-cli-oneshot-mode` | **Date**: 2026-12-07 | **Spec**: [spec.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/006-cli-oneshot-mode/spec.md)

**Input**: Feature specification from `/specs/006-cli-oneshot-mode/spec.md`

## Summary

Add a non-interactive CLI mode to the `yalda-calendar` binary (`src/cli/`) supporting `today`, `convert`, `events`, `month`, `--json`, `--help`, and `--version` without requiring a TTY, while launching the interactive TUI when invoked with no arguments. Piped output emits zero ANSI escape codes; TTY output uses styles derived from the central `ResolvedTheme`.

## Technical Context

**Language/Version**: Rust (2021 edition, stable toolchain)  
**Primary Dependencies**: Existing workspace crates (`chrono`, `crossterm`, `ratatui`, `serde`, `toml`, `unicode-width`) — zero new crates added  
**Storage**: Reads existing `EventStore` and `ThemeSettings`  
**Testing**: `cargo test` (unit tests for `cli::args`, `cli::json`, `cli::commands`, plus integration tests spawning `yalda-calendar` binary without a TTY to verify exit codes, piped output, and JSON validity)  
**Target Platform**: Linux (primary) and macOS / Unix-like terminals  
**Project Type**: Native CLI + TUI binary (`yalda-calendar`)  
**Performance Goals**: Cold startup < 100 ms  
**Constraints**: Zero `unsafe` code, zero compiler/`clippy` warnings, zero hard-coded colors outside `src/theme/`, zero ANSI codes when piped  
**Scale/Scope**: 4 one-shot subcommands + JSON output + `--help`/`--version`

## Constitution Check

- **I. Language and Platform**: Rust 2021, single `yalda-calendar` binary, 100% offline. **PASS**
- **II. Date Correctness**: Uses `GregorianDate`, `JalaliDate`, `MonthGrid`, and `today()` directly. **PASS**
- **III. Content Policy**: Uses existing `EventStore`. **PASS**
- **IV. Visual Quality**: TTY CLI colors resolved from `ResolvedTheme`; `NO_COLOR` and piped non-TTY emit zero ANSI codes. **PASS**
- **V. Persian Text Handling**: Uses `unicode-width` alignment for static month grid. **PASS**
- **VI. Code Quality**: Safe Rust, doc comments, `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, unit + CLI process integration tests. **PASS**
- **VII. Project Language**: English CLI messages/docs; structured `LocalizedName` pairs. **PASS**
- **VIII. Simplicity and Growth**: Zero new dependencies. **PASS**

## Project Structure

```text
src/
├── cli/
│   ├── mod.rs           # Subcommand execution, TTY color helper, static month formatter
│   ├── args.rs          # Zero-dependency CLI argument parser + help/version text
│   └── json.rs          # Escaped JSON serializers for today, convert, events, month
├── lib.rs               # Expose `pub mod cli;`
└── main.rs              # Dispatch CLI args or launch TUI when empty; return ExitCode
tests/
└── cli_oneshot.rs       # End-to-end binary tests (piped, JSON, convert, events, month, exit codes)
```

## Complexity Tracking

No constitutional violations or complexity exceptions.
