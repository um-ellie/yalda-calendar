# Implementation Plan: Concise CLI Help & Man Pages

**Branch**: `012-cli-help-manpages` | **Date**: 2026-12-08 | **Spec**: [spec.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/012-cli-help-manpages/spec.md)

**Input**: Feature specification from `specs/012-cli-help-manpages/spec.md`

## Summary

Redesign the hand-written CLI help in `src/cli/args.rs` and `src/cli/mod.rs` (zero new dependencies) to provide:
1. A ~20-line (<= 22 lines) short help (`-h`) matching the `ripgrep`/`fd`/`bat` style.
2. A grouped long help (`--help` / `help`) organized under `Mode`, `Layout`, `Calendar`, `Range`, and `Other` with clear definitions of `dual`, `merged`, and `single` layouts.
3. Dedicated `--help` (and `-h`) output for each subcommand (`events`, `month`, `convert`, `today`, `full`, and their aliases `e`, `m`, `t`, `f`).
4. Hand-written Unix manual pages `man/ycal.1` and `man/yalda-calendar.1` (`.so man1/ycal.1` redirect), packaged in release archives and installed to `${XDG_DATA_HOME:-$HOME/.local/share}/man/man1` by `install.sh` (with `/usr/local/share/man/man1` documented for system-wide/package installs).

## Technical Context

**Language/Version**: Rust (stable, 2021 edition) + POSIX `sh` (`install.sh`) + `troff -man` (`man/ycal.1`, `man/yalda-calendar.1`)
**Primary Dependencies**: Existing `Cargo.toml` only (`chrono`, `crossterm`, `ratatui`, `serde`, `toml`, `unicode-width`) — zero new dependencies
**Storage**: Local files (`man/ycal.1`, `man/yalda-calendar.1`, installer manifest `install-manifest.tsv`)
**Testing**: `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `tests/installer/run_tests.sh`, `man -l`, `mandoc -Tlint` (if available)
**Target Platform**: Linux (primary) and Unix-like systems (macOS)
**Project Type**: CLI & TUI binary (`yalda-calendar` and `ycal`)
**Performance Goals**: Cold startup remains under 100 ms (no extra dependencies or runtime parsing overhead)
**Constraints**: Zero behavior, flag, alias, or exit-code changes; all text in English; rootless per-user installer (`install.sh`)
**Scale/Scope**: 2 binaries (`ycal`, `yalda-calendar`), 5 subcommands + top-level compact/TUI flags, 2 man pages

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Language and Platform**: PASS — Pure Rust + POSIX sh + standard Unix man pages; offline, zero `dual-cal` references, `yalda-calendar` / `ycal` naming preserved.
- **III. Content Policy**: PASS — No prohibited content in help text, examples, or man pages.
- **VI. Code Quality**: PASS — Idiomatic Rust, zero `unsafe`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, unit & integration tests updated for help output without changing behavior.
- **VII. Project Language**: PASS — All help text, man pages, and code comments in English.
- **VIII. Simplicity and Growth**: PASS — Zero new dependencies; clean `HelpTopic` enum in `src/cli/args.rs`.
- **X. Documentation and Repository Hygiene**: PASS — `README.md` will be updated in sync with the new `-h`/`--help` behavior and man page installation; `.gitignore` checked.
- **XI. Respect for the User in Everything We Ship**: PASS — `install.sh` remains strictly rootless, shows man page destinations in its plan and `--dry-run` output, records man pages in `install-manifest.tsv` for clean `--uninstall`, and verifies `man ycal` / `man yalda-calendar` without modifying unrelated system files.

## Project Structure

### Documentation (this feature)

```text
specs/012-cli-help-manpages/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/
│   └── cli-help-contract.md
└── tasks.md             # Phase 2 output (/speckit-tasks)
```

### Source Code (repository root)

```text
src/
├── cli/
│   ├── args.rs          # HelpTopic / SubcommandHelp, short_help_text(), long_help_text(), subcommand_help_text()
│   └── mod.rs           # Dispatch CliCommand::Help(topic)
man/
├── ycal.1               # Hand-written complete man page
└── yalda-calendar.1     # .so man1/ycal.1 redirect
install.sh               # Install/uninstall man pages to ~/.local/share/man/man1 & verify
.github/workflows/
└── release.yml          # Include man/ycal.1 and man/yalda-calendar.1 in release tarballs
tests/
├── cli_oneshot.rs       # Integration tests for -h, --help, subcommand --help
└── installer/           # Installer tests covering man page install/uninstall/dry-run
README.md                # Updated CLI help & man page documentation
```

**Structure Decision**: Single Rust crate with existing `src/cli/` module, a new `man/` directory at repository root for the two hand-written man pages, and updates to `install.sh`, `.github/workflows/release.yml`, `tests/`, and `README.md`.

## Complexity Tracking

No Constitution violations. No complexity exceptions required.
