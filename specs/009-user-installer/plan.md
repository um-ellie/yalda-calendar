# Implementation Plan: Per-User Installer for Yalda Calendar

**Branch**: `009-user-installer` | **Date**: 2026-12-08 | **Spec**: [spec.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/009-user-installer/spec.md)

**Input**: Feature specification from `/specs/009-user-installer/spec.md`

## Summary

Implement a single POSIX `sh` per-user installer (`install.sh`) at the repository root, published as a GitHub Release asset alongside the release archives and `SHA256SUMS` via `.github/workflows/release.yml`, and documented in `README.md`. The installer enforces Principle XI ("Respect for the user in everything we ship"): pre-execution plan display, `/dev/tty` consent for shell edits, rootless XDG-compliant installation into `${XDG_BIN_HOME:-$HOME/.local/bin}`, `ycal` conflict detection, TLS 1.2+ download with SHA-256 verification, append-only `PATH` setup with timestamped backups and metadata/symlink/line-ending preservation, manifest tracking, full rollback on failure, `--dry-run`, `--status`, `--uninstall`, `--purge`, and automated container testing across Debian, Ubuntu, Fedora, and Arch with `bash`, `zsh`, and `fish`.

## Technical Context

**Language/Version**: POSIX `sh` (`#!/bin/sh`), compatible with `dash` and `bash`, validated by `shellcheck -s sh`  
**Primary Dependencies**: Standard POSIX/Linux userland (`uname`, `curl` or `wget`, `sha256sum` or `shasum`, `tar`, `gzip`, `mktemp`, `readlink`, `getent`/`awk`, `cp`, `mv`, `rm`, `cmp`)  
**Storage**: Tab-separated install manifest at `${XDG_DATA_HOME:-$HOME/.local/share}/yalda-calendar/install-manifest.tsv`; timestamped shell backups alongside target files  
**Testing**: `shellcheck -s sh`, `dash`/`bash` syntax & unit harness, and container test suite (`docker`/`podman`) across Debian, Ubuntu, Fedora, and Arch × `bash`, `zsh`, and `fish` (15 scenarios)  
**Target Platform**: Linux (`x86_64` and `aarch64` detection; `x86_64-unknown-linux-gnu` currently built by release workflow)  
**Project Type**: Per-user CLI installer script + CI release asset publishing + container test suite + documentation  
**Performance Goals**: Single-pass download and atomic install; zero unnecessary network calls  
**Constraints**: Rootless only (refuses UID 0), HTTPS TLS 1.2+ only, zero telemetry, 80-column plain-English output, `NO_COLOR` & TTY-aware color, all logic in functions with `main "$@"` on the final line  
**Scale/Scope**: Single self-contained `install.sh` script, `.github/workflows/release.yml` update, `tests/installer/` container test suite, and `README.md` documentation

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **Principle I (Language and Platform)**: PASS — `yalda-calendar` and `ycal` remain single offline Rust binaries for Linux; `install.sh` is the distribution installer asset (not a GUI/web server) and uses `yalda-calendar` consistently (zero `dual-cal` references).
- **Principle VII (Project Language)**: PASS — All script code, comments, messages, tests, and `README.md` documentation are written in English.
- **Principle X (Documentation & Repository Hygiene)**: PASS — Plan includes updating `README.md` (plain-language installer guide, how to inspect `install.sh` before running, and what-it-does/does-not-do table), checking `.gitignore` for any test artifacts, and reporting updates explicitly at completion.
- **Principle XI (Respect for the User in Everything We Ship)**: PASS — All 6 rules (Transparency, Consent, Minimal Footprint & Least Privilege, Privacy, Reversibility & Safety, Honest & Inspectable) are directly designed into `install.sh`, `data-model.md`, and `contracts/cli-contract.md`.
- **Development Workflow & Quality Gates**: PASS — Existing Rust `cargo fmt --check`, `cargo clippy`, and `cargo test` remain untouched and passing; installer adds `shellcheck -s sh`, `dash`/`bash` checks, and the container test suite.

*Post-Design Re-Check*: All Phase 1 artifacts (`research.md`, `data-model.md`, `contracts/cli-contract.md`, `quickstart.md`) satisfy all gates with zero violations.

## Project Structure

### Documentation (this feature)

```text
specs/009-user-installer/
├── plan.md              # This file (/speckit-plan command output)
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/
│   └── cli-contract.md  # Phase 1 output
└── tasks.md             # Phase 2 output (/speckit-tasks command)
```

### Source Code (repository root)

```text
install.sh                          # Per-user POSIX sh installer (published as release asset)
.github/workflows/release.yml       # Updated to upload install.sh as a GitHub Release asset
README.md                           # Updated with plain-language installer docs, inspection guide, and does/does-not table
tests/
└── installer/
    ├── run_tests.sh                # Orchestrates shellcheck, dash/bash checks, and container matrix
    ├── suite.sh                    # Runs all 15 test scenarios inside a container
    └── containers/
        ├── Containerfile.debian
        ├── Containerfile.ubuntu
        ├── Containerfile.fedora
        └── Containerfile.arch
```

**Structure Decision**: Keep `install.sh` at the repository root so it is immediately inspectable and directly referenceable by `.github/workflows/release.yml`, with container test fixtures isolated under `tests/installer/`.

## Complexity Tracking

No constitution violations; no complexity exceptions required.
