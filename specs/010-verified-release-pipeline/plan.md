# Implementation Plan: Verified Multi-Architecture Release Pipeline

**Branch**: `010-verified-release-pipeline` | **Date**: 2026-12-08 | **Spec**: [spec.md](file:///home/ellie/Documents/Projects/yalda-calendar/specs/010-verified-release-pipeline/spec.md)

**Input**: Feature specification from `/specs/010-verified-release-pipeline/spec.md`

## Summary

Upgrade `.github/workflows/release.yml` into a 4-stage gated pipeline (`validate` → `build` → `release` → `smoke-test`) that checks tag/Cargo.toml version consistency, runs Rust + `shellcheck` + installer container tests, compiles portable static `musl` binaries for `x86_64` and `aarch64` without `.deb` or root steps, generates `SHA256SUMS` and GitHub build provenance attestations, publishes archives + `SHA256SUMS` + `install.sh` with structured release notes, and verifies the live published release in a clean container smoke test. Also update `install.sh` to prefer `*-unknown-linux-musl` archives (with `*-unknown-linux-gnu` fallback).

## Technical Context

**Language/Version**: GitHub Actions YAML, POSIX `sh` (`install.sh`), Rust stable (2021 edition)  
**Primary Dependencies**: GitHub Actions (`actions/checkout`, `Swatinem/rust-cache`, `actions/upload-artifact`, `actions/download-artifact`, `actions/attest-build-provenance`, `gh` CLI), `rustup` `musl` targets  
**Storage**: GitHub Release assets (`yalda-calendar-<TAG>-<TARGET>.tar.gz`, `SHA256SUMS`, `install.sh`) and GitHub artifact attestations  
**Testing**: `shellcheck`, `tests/installer/run_tests.sh`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and live `smoke-test` job  
**Target Platform**: Linux `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`  
**Project Type**: CI/CD release pipeline + installer target alignment  
**Performance Goals**: Parallel `x86_64` and `aarch64` matrix builds with Cargo caching  
**Constraints**: Zero `.deb`/system-package/root steps; minimal per-job permissions; 100% SHA-pinned third-party actions; zero secrets in logs  
**Scale/Scope**: Updates `.github/workflows/release.yml`, `install.sh`, `tests/installer/suite.sh`, and `README.md` (if attestation/target details need alignment)

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **Principle I (Language and Platform)**: PASS — Ships static single-binary Linux executables (`yalda-calendar`, `ycal`) with zero runtime dependencies.
- **Principle X (Documentation & Repository Hygiene)**: PASS — `README.md` updated with verification/attestation command if needed; `.gitignore` verified; completion reporting enforced.
- **Principle XI (Respect for the User in Everything We Ship)**: PASS — Zero `.deb`/root steps, verifiable `SHA256SUMS` + provenance attestations, and `install.sh` alignment.
- **Development Workflow & Quality Gates**: PASS — Enforces `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `shellcheck`, and installer tests before publishing.

*Post-Design Re-Check*: All Phase 1 artifacts (`research.md`, `data-model.md`, `contracts/workflow-contract.md`, `quickstart.md`) pass all gates.

## Project Structure

### Documentation (this feature)

```text
specs/010-verified-release-pipeline/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/
│   └── workflow-contract.md
└── tasks.md             # Phase 2 output (/speckit-tasks)
```

### Source Code (repository root)

```text
.github/workflows/release.yml   # Updated 4-job verified release pipeline
install.sh                      # Updated to prefer *-unknown-linux-musl (fallback *-unknown-linux-gnu)
tests/installer/suite.sh        # Updated to cover musl target selection
README.md                       # Updated with attestation verification command
```

**Structure Decision**: Update the existing `.github/workflows/release.yml` and `install.sh` directly rather than duplicating workflow files.

## Complexity Tracking

No constitution violations; no complexity exceptions required.
