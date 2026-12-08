# Implementation Plan: Audit Security & Correctness Fixes

**Branch**: `015-audit-security-fixes` | **Date**: 2026-12-09 | **Spec**: [spec.md](spec.md)  
**Input**: Feature specification from `specs/015-audit-security-fixes/spec.md`

## Summary

Resolve all 17 findings from the 2026-12-09 Security & Correctness Audit Report (`INS-01`..`04`, `APP-01`..`09`, `CI-01`..`02`, `REPO-01`..`02`) across four areas:
1. **POSIX Installer (`install.sh` & `tests/installer/suite.sh`)**: Disable globbing (`set -f`) and validate manifest/rollback paths against allowed directories (`INS-01`), enforce HTTPS + TLS 1.2+ unconditionally (`INS-02`), harden shell path validation for `'`, `*`, `?`, `[`, `]`, `:` (`INS-03`), and stage manifests atomically with `--setup-path` traps and no CWD `./man` fallback (`INS-04`).
2. **Rust Application (`src/` & `tests/`)**: Extract shared `sanitize_terminal_text` (including Unicode bidi overrides) and apply to all settings/event warnings and banner rendering (`APP-01`, `APP-09`), add `SIGTERM`/`SIGHUP` handling via `signal-hook` (`APP-02`), handle `BrokenPipe` cleanly on stdout (`APP-03`), support `1278-10..=1278-12` boundary months consistently (`APP-04`), bound file reads to 1 MiB and prevent dangling-symlink overwrites (`APP-05`), deduplicate settings load and check `stdin.is_terminal()` before raw mode (`APP-06`, `APP-07`), refresh `today` across midnight (`APP-08`), and add `[profile.release]` hardening + deterministic property tests (`APP-09`).
3. **CI/CD Release Workflow (`.github/workflows/release.yml`)**: Stage releases as `--draft`, run `smoke-test` before publishing, undraft after `smoke-test` passes (`CI-01`), pin `rust-toolchain.toml`, produce deterministic tarballs, and include `install.sh` in `SHA256SUMS` and provenance attestation (`CI-02`).
4. **Repository Hygiene (`SECURITY.md`, `specs/`)**: Add `SECURITY.md` (`REPO-02`) and replace machine-specific `file:///home/ellie/...` links in `specs/` with repo-relative links (`REPO-01`).

## Technical Context

**Language/Version**: Rust (stable toolchain, 2021 edition) + POSIX `sh` (`install.sh`) + GitHub Actions YAML (`.github/workflows/release.yml`)  
**Primary Dependencies**: `chrono`, `crossterm`, `ratatui`, `serde`, `toml`, `unicode-width`, plus `signal-hook = "0.3"` (already present in `Cargo.lock`)  
**Storage**: Local TOML config/event files under `$XDG_CONFIG_HOME/yalda-calendar/`, installer manifest TSV under `$XDG_DATA_HOME/yalda-calendar/`  
**Testing**: `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `shellcheck`, `tests/installer/suite.sh`  
**Target Platform**: Linux (primary) and macOS / Unix-like terminals  
**Project Type**: Single Rust binary crate (`yalda-calendar` + `ycal` alias) with POSIX installer  
**Performance Goals**: Cold startup under 100 ms; zero-latency month navigation  
**Constraints**: Zero `unsafe` in `src/`, 100% offline runtime, no new uncached dependencies, Constitution v1.3.0 compliance  
**Scale/Scope**: 17 audit findings across ~15 source/test/CI/doc files

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Language and Platform**: Rust 2021 edition, `yalda-calendar` / `ycal`, zero `dual-cal` references, 100% offline. **PASS**
- **II. Date Correctness**: `1278-10..=1278-12` (`1900-01-01` = `1278-10-11`) aligns with the 1900–2100 Gregorian window; all 4 anchor dates and 73,414-day round-trip remain exact. **PASS**
- **III. Content Policy**: No Islamic religious events or lunar Hijri added. **PASS**
- **IV–V. Visual Quality & Persian Text**: Sanitization preserves valid UTF-8 Persian/English text while stripping control characters, ANSI/OSC escapes, and bidi overrides (`U+202A..=U+202E`, `U+2066..=U+2069`). **PASS**
- **VI. Code Quality**: Zero `unsafe` in `src/` (using `signal-hook` safe API already in `Cargo.lock`), zero compiler/clippy warnings, `rustfmt` clean. **PASS**
- **VIII. Simplicity and Growth**: Minimal dependencies (`signal-hook` already in `Cargo.lock`; deterministic property tests in-tree without adding `proptest`). **PASS**
- **X. Documentation and Repository Hygiene**: `README.md`, `.gitignore`, `CHANGELOG.md` / `SECURITY.md` checked and reported at completion. **PASS**
- **XI. Respect for the User**: Installer enforces HTTPS, safe uninstall/rollback, atomic manifest, and consent/dry-run rules. **PASS**

## Project Structure

### Documentation (this feature)

```text
specs/015-audit-security-fixes/
├── plan.md              # This file
├── research.md          # Phase 0 research & decisions
├── data-model.md        # Phase 1 entities & validation rules
├── quickstart.md        # Phase 1 validation guide
├── contracts/           # Phase 1 interface contracts
│   └── audit-fixes-contracts.md
└── tasks.md             # Phase 2 output (/speckit-tasks)
```

### Source Code (repository root)

```text
Cargo.toml               # Add signal-hook = "0.3" and [profile.release] hardening
rust-toolchain.toml      # Pin stable toolchain channel (CI-02)
SECURITY.md              # Security policy & private reporting (REPO-02)
install.sh               # INS-01, INS-02, INS-03, INS-04 fixes
.github/workflows/release.yml  # CI-01, CI-02 draft-then-publish & reproducibility
src/
├── lib.rs               # APP-01, APP-03, APP-06, APP-07
├── calendar/format.rs   # APP-04 boundary 1278-10..=1278-12
├── events/loader.rs     # APP-01, APP-05, APP-09 shared sanitizer & bounded reads
├── theme/settings.rs    # APP-01, APP-05 bounded reads & sanitized warnings
├── cli/mod.rs           # APP-03, APP-06
└── tui/
    ├── mod.rs           # APP-02, APP-03, APP-07, APP-08
    ├── inline.rs        # APP-02, APP-03, APP-04, APP-06, APP-07, APP-08
    └── render.rs        # APP-01 sanitized warning banner
tests/
├── cli_oneshot.rs       # APP-03 broken-pipe test, APP-04 boundary test
├── events_test.rs       # APP-01, APP-05, APP-09 tests
├── round_trip.rs        # Date invariants
├── tui_snapshot.rs      # Snapshot tests
└── installer/suite.sh   # INS-01, INS-02, INS-03, INS-04 regression tests
specs/001-*..014-*/      # REPO-01 relative link cleanup
```

**Structure Decision**: Existing single-crate Rust workspace + POSIX `install.sh` + GitHub Actions workflow. No new crates or sub-packages needed.

## Complexity Tracking

No constitution violations. All changes use existing dependencies or `signal-hook` already present in `Cargo.lock`.
