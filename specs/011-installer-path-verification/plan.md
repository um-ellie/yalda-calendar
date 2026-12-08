# Implementation Plan: Installer PATH Verification & Consent Flow

**Branch**: `011-installer-path-verification` | **Date**: 2026-12-08 | **Spec**: [spec.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/011-installer-path-verification/spec.md)

**Input**: Feature specification from `/specs/011-installer-path-verification/spec.md`

## Summary

Upgrade `install.sh` to accurately detect controlling terminal availability by opening `/dev/tty` for both reading and writing, check whether the installed binary is already resolved in a fresh interactive/login shell session before proposing any edits, verify any edited shell startup file via marker uniqueness, shell no-execute syntax checking (`bash -n`, `zsh -n`, `fish --no-execute`, `sh -n`), and post-edit fresh-session re-verification with automatic backup rollback on failure, add `--setup-path` for standalone PATH setup from an existing manifest, and ensure all final guidance, `--help`, and `README.md` provide honest, copy-paste-ready commands.

## Technical Context

**Language/Version**: POSIX `sh` (`set -eu`, compatible with `dash` and `bash`)  
**Primary Dependencies**: Standard POSIX utilities (`awk`, `sed`, `grep`, `cp`, `mv`, `mktemp`, `date`, `timeout` with POSIX fallback), target shells (`bash`, `zsh`, `fish`, `sh`)  
**Storage**: Tab-separated install manifest (`${XDG_STATE_HOME:-$HOME/.local/state}/yalda-calendar/install-manifest.tsv`) and timestamped shell startup file backups  
**Testing**: `shellcheck -s sh`, `dash -n`, `bash -n`, local `tests/installer/suite.sh` (`dash` and `bash`), and container matrix via `tests/installer/run_tests.sh` (`debian`, `ubuntu`, `fedora`, `arch` across `bash`, `zsh`, `fish`, plus `python3` `pty` pseudo-terminal tests)  
**Target Platform**: Linux (`bash`, `zsh`, `fish`, `sh`); Windows and macOS are out of scope for this spec  
**Project Type**: CLI / POSIX shell installer & test suite  
**Performance Goals**: Fresh-session shell checks bounded by ~10-second timeout; `--setup-path` executes with zero network requests  
**Constraints**: Zero `root`/`sudo` usage, zero telemetry, zero false PATH success claims, `NO_COLOR`/XDG/`ZDOTDIR` compliance, `shellcheck -s sh` clean  
**Scale/Scope**: Single-file installer (`install.sh`), installer test suite (`tests/installer/suite.sh`, `tests/installer/run_tests.sh`, `tests/installer/containers/*`), and `README.md`

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **Section I (Language & Platform)**: Binary name `yalda-calendar` (no `dual-cal` references anywhere). Linux primary target. PASS.
- **Section III (Content Policy)**: No religious content added. PASS.
- **Section VII (Project Language)**: All code, comments, messages, tests, and docs in English. PASS.
- **Section X (Documentation & Repository Hygiene)**:
  - `README.md` will be updated in the same change to document `--setup-path`, `curl -fsSL <url> | sh -s -- <options>`, and the download-first `sh install.sh <options>` workflow.
  - `.gitignore` checked for any new temporary/test artifacts.
  - `--help` text in `install.sh` synchronized with `README.md`.
  - Completion report will explicitly list updated documentation files. PASS.
- **Section XI (Respect for the User in Everything We Ship)**:
  - **Transparency**: `--dry-run` and installation plan show exact files, lines, and pre/post checks.
  - **Consent**: `/dev/tty` read/write probe enforces explicit consent when a terminal is present, or requires `--yes`; otherwise skips shell edits and explains why in one plain sentence.
  - **Minimal Footprint**: Pre-edit fresh-session check prevents unnecessary edits; PATH is always appended, never prepended; refuses `root`.
  - **Privacy**: Zero telemetry; `--setup-path` makes zero network calls.
  - **Reversibility & Safety**: Backups preserve permissions/symlinks/line endings; syntax check failure triggers automatic rollback and prevents manifest recording; `--uninstall` continues to cleanly revert recorded edits.
  - **Honest & Inspectable**: Never claims PATH success without `verified` outcome; `README.md` documents how to inspect before running. PASS.

## Project Structure

### Documentation (this feature)

```text
specs/011-installer-path-verification/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/
│   └── installer-cli.md # Phase 1 output
└── tasks.md             # Phase 2 output (/speckit-tasks)
```

### Source Code (repository root)

```text
install.sh                                  # Installer script (PATH check, TTY consent, verify/rollback, --setup-path, guidance)
README.md                                   # Updated installer usage, piped/download-first forms, --setup-path
tests/
└── installer/
    ├── suite.sh                            # Local & container test cases (all 9 acceptance scenarios)
    ├── run_tests.sh                        # Test runner (shellcheck, dash/bash, container matrix)
    └── containers/
        ├── Containerfile.arch
        ├── Containerfile.debian
        ├── Containerfile.fedora
        └── Containerfile.ubuntu
```

**Structure Decision**: Reuse the existing single-script `install.sh` and `tests/installer/` harness established in `009-user-installer`, adding modular helper functions in `install.sh` and expanding `tests/installer/suite.sh` and container definitions (e.g., ensuring `python3` or `script` is available for PTY testing if needed).

## Complexity Tracking

No constitution violations or exceptions required.
